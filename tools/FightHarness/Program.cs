using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Security;
using System.Text;
using log4net;
using log4net.Appender;
using log4net.Config;
using log4net.Core;

namespace FightHarness
{
    /// <summary>
    /// FightHarness --seed N --steps MAX --out trace.jsonl [--players 2|3|4]
    /// FightHarness --seeds K --steps MAX --outdir DIR [--players 2|3|4]   (seeds 1..K, one child process each)
    /// Database: env DDT_DB_HOST (127.0.0.1), DDT_DB_PORT (3306), DDT_DB_USER (ddtank), DDT_DB_PASSWORD.
    /// </summary>
    public static class Program
    {
        public static int Main(string[] args)
        {
            // First statement: before any battle type (ThreadSafeRandom, managers) is initialised.
            Harness.InstallHooks();
            return MainImpl(args);
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static int MainImpl(string[] args)
        {
            int seed = -1, seeds = -1, steps = 60000, players = -1;
            string outPath = null, outDir = null;
            for (int i = 0; i < args.Length; i++)
            {
                string a = args[i];
                string Next() => i + 1 < args.Length ? args[++i] : throw new ArgumentException("missing value for " + a);
                switch (a)
                {
                    case "--seed": seed = int.Parse(Next(), CultureInfo.InvariantCulture); break;
                    case "--seeds": seeds = int.Parse(Next(), CultureInfo.InvariantCulture); break;
                    case "--steps": steps = int.Parse(Next(), CultureInfo.InvariantCulture); break;
                    case "--players": players = int.Parse(Next(), CultureInfo.InvariantCulture); break;
                    case "--out": outPath = Path.GetFullPath(Next()); break;
                    case "--outdir": outDir = Path.GetFullPath(Next()); break;
                    default:
                        Console.Error.WriteLine("unknown argument " + a);
                        return Usage();
                }
            }
            if (players != -1 && (players < 2 || players > 4))
            {
                return Usage();
            }
            if (seeds > 0 && outDir != null)
            {
                return RunBatch(seeds, steps, players, outDir);
            }
            if (seed < 0 || outPath == null)
            {
                return Usage();
            }
            return RunOne(seed, steps, players < 0 ? DefaultPlayers(seed) : players, outPath);
        }

        /// <summary>Without --players: 2 + seed % 3, so a batch covers 1v1, 2v1 (AutoBot) and 2v2.</summary>
        private static int DefaultPlayers(int seed) => 2 + seed % 3;

        private static int Usage()
        {
            Console.Error.WriteLine("usage: FightHarness --seed N --steps MAX --out trace.jsonl [--players 2|3|4]");
            Console.Error.WriteLine("       FightHarness --seeds K --steps MAX --outdir DIR [--players 2|3|4]");
            return 2;
        }

        private static int RunBatch(int seeds, int steps, int players, string outDir)
        {
            Directory.CreateDirectory(outDir);
            string self = Assembly.GetEntryAssembly().Location;
            int failed = 0;
            for (int s = 1; s <= seeds; s++)
            {
                // A fresh process per seed: Fighting.Server keeps static state (game/room id counters, managers).
                string outPath = Path.Combine(outDir, "seed" + s.ToString(CultureInfo.InvariantCulture) + ".jsonl");
                ProcessStartInfo psi = new ProcessStartInfo("dotnet") { UseShellExecute = false };
                psi.ArgumentList.Add(self);
                psi.ArgumentList.Add("--seed");
                psi.ArgumentList.Add(s.ToString(CultureInfo.InvariantCulture));
                psi.ArgumentList.Add("--steps");
                psi.ArgumentList.Add(steps.ToString(CultureInfo.InvariantCulture));
                psi.ArgumentList.Add("--out");
                psi.ArgumentList.Add(outPath);
                if (players > 0)
                {
                    psi.ArgumentList.Add("--players");
                    psi.ArgumentList.Add(players.ToString(CultureInfo.InvariantCulture));
                }
                using Process p = Process.Start(psi);
                p.WaitForExit();
                if (p.ExitCode != 0)
                {
                    failed++;
                    Console.Error.WriteLine("seed {0}: exit code {1}", s, p.ExitCode);
                }
            }
            return failed == 0 ? 0 : 1;
        }

        private static int RunOne(int seed, int steps, int players, string outPath)
        {
            string baseDir = AppContext.BaseDirectory;
            WriteLocalAppSettings(baseDir);
            // map/, bomb/ and Languages/ are opened relative to the working directory, as in Fighting.Service.
            Environment.CurrentDirectory = baseDir;
            ConfigureLogging();
            Harness h = new Harness(seed, steps, players);
            h.InitManagers();
            h.Seed();
            h.Run(outPath);
            return 0;
        }

        private static void WriteLocalAppSettings(string dir)
        {
            string host = Environment.GetEnvironmentVariable("DDT_DB_HOST") ?? "127.0.0.1";
            string port = Environment.GetEnvironmentVariable("DDT_DB_PORT") ?? "3306";
            string user = Environment.GetEnvironmentVariable("DDT_DB_USER") ?? "ddtank";
            string password = Environment.GetEnvironmentVariable("DDT_DB_PASSWORD")
                ?? throw new InvalidOperationException("set DDT_DB_PASSWORD (and DDT_DB_HOST / DDT_DB_PORT)");
            string Cs(string db) => $"Server={host};Port={port};Database={db};User ID={user};Password=\"{password}\";Pooling=true;ConvertZeroDateTime=true";
            StringBuilder sb = new StringBuilder();
            sb.Append("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<appSettings>\n");
            void Add(string k, string v) => sb.Append("\t<add key=\"").Append(k).Append("\" value=\"").Append(SecurityElement.Escape(v)).Append("\" />\n");
            Add("conString", Cs("Project_Player34"));
            Add("crosszoneString", Cs("Project_Game34"));
            Add("membershipDb", Cs("Db_Membership"));
            sb.Append("</appSettings>\n");
            string path = Path.Combine(dir, "appSettings.local.config");
            string content = sb.ToString();
            if (!File.Exists(path) || File.ReadAllText(path) != content)
            {
                File.WriteAllText(path, content);
            }
        }

        private static void ConfigureLogging()
        {
            TraceAppender appender = new TraceAppender { Threshold = Level.Warn };
            appender.ActivateOptions();
            BasicConfigurator.Configure(LogManager.GetRepository(Assembly.GetEntryAssembly()), appender);
        }

        /// <summary>WARN and above: into the trace as informational "log" records, and to stderr.</summary>
        private sealed class TraceAppender : AppenderSkeleton
        {
            protected override void Append(LoggingEvent e)
            {
                Harness.Current?.OnLog(e.Level.Name, e.LoggerName, e.RenderedMessage, e.ExceptionObject);
            }
        }
    }
}
