using System;
using System.Collections.Generic;
using System.Configuration;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Security.Cryptography;
using System.Text;
using Bussiness;
using Bussiness.Managers;
using Fighting.Server;
using Fighting.Server.Games;
using Fighting.Server.Rooms;
using Game.Base.Events;
using Game.Base.Packets;
using Game.Logic;
using Game.Server.Managers;
using log4net;
using SqlDataProvider.Determinism;

namespace FightHarness
{
    /// <summary>
    /// Runs the real Fighting.Server single-threaded under a virtual clock. See docs/rust/fight-harness.md: the
    /// order of everything in this class is the spec the Rust harness mirrors.
    /// </summary>
    public sealed class Harness
    {
        public const int FormatVersion = 1;

        /// <summary>Virtual TickHelper value at step 0 (ms).</summary>
        public const long T0 = 1_000_000;

        /// <summary>One step = one room-thread iteration.</summary>
        public const int StepMs = 20;

        /// <summary>The game thread runs every 2nd step (GameMgr.THREAD_INTERVAL = 40 ms).</summary>
        public const int GameTickEvery = 2;

        /// <summary>Virtual DateTime.Now at step 0 (local, unspecified kind); advances with the tick.</summary>
        public static readonly DateTime Epoch0 = new DateTime(2026, 1, 5, 10, 0, 0, DateTimeKind.Unspecified);

        /// <summary>Fixed RSA key used instead of ServerClient.OnConnect's random one (test key, not a secret).</summary>
        public const string RsaKeyXml =
            "<RSAKeyValue><Modulus>mTFYcTy5N0mjHJa9jv/C17uit7P60HZGBq98sdKuYPkUi76hK4hnXQtH+aDk97qFNXPIx1g21glChJGAqs5G+83tJwa4llule2TMuxALIX4No155rDhOfQonGRDKqFl8l6M3m+D08ou1bRSzgbudWCPi1WHhZ6C6b8SyzpB6/8U=</Modulus>"
            + "<Exponent>AQAB</Exponent><P>x6juypwojk7Gk27tMmnkrEYdmoKzsh9ROsfU8W2X02BZHZEMBzEMU97D+qnRJckuYOFSa9KGN5w+SAKzKTlTwQ==</P>"
            + "<Q>xGu2FMdmazFxilQPQLwEiXvxiVFLew2d7MkAR3a0S86iW8nPbTAGr1FhazKsWFnEFsnzE2N0uYT+utTUXb+dBQ==</Q>"
            + "<DP>mAMls7sLIbYWeF/HVk/LW+KSXXZPrDkt1kwY86vWIYhEsT8i4kLUuPJtUeaDJ3qxxe8nmpIRwDtEK/1qPOO5wQ==</DP>"
            + "<DQ>fse7Pgw6ekPuskdxlOoGz6rVizmSy7lNTvGqIXZoB2o3d6F6JlLSbcTMaYHKpjhCjicJo2EVjU1fkb4f2Ob99Q==</DQ>"
            + "<InverseQ>k7VJwMcMgmYIA8p1CHmpAD1d6rsMsg6uas39FSuorFHJDQJbsqv5qNpV2eIn5pHA+4uykCM1OPMDTb+QJa4WgA==</InverseQ>"
            + "<D>hZ2+sHXwbsKxnFv2VmXKQnSMhoJa/7xJc8dYkZlbM4XNX94ToW7GCSevzZGCZHixe1/T/dt5aNKGzC5E9bYZvmn0OAGqblgyfC3X2APtAlw8X7uPihEtYR4DRoVnjYXk75Kr0sJhcBUZet6K+E3PFiNSCxP/xTqb+uOPKLSoVgE=</D></RSAKeyValue>";

        private static readonly ILog log = LogManager.GetLogger(typeof(Harness));

        private readonly int m_seed;
        private readonly int m_maxSteps;
        private readonly int m_players;

        private long m_now = T0;
        private int m_step;
        private readonly List<string> m_records = new List<string>();
        private readonly List<(int conn, byte[] bytes)> m_stepOutputs = new List<(int, byte[])>();
        private readonly SortedDictionary<int, List<(int conn, byte[] bytes)>> m_pending = new SortedDictionary<int, List<(int, byte[])>>();
        private FakeServerClient[] m_conns;
        private RoadBot m_bot;
        private int m_errorCount;
        private int m_inCount;
        private int m_outCount;

        // ProxyRoomMgr / GameMgr loop bodies (private static, called exactly as their threads call them).
        private static readonly Type RoomMgrType = typeof(ProxyRoomMgr);
        private static readonly Type GameMgrType = typeof(GameMgr);
        private static readonly Action RoomExecuteActions = Static<Action>(RoomMgrType, "ExecuteActions");
        private static readonly Action<long> RoomPickUpRooms = Static<Action<long>>(RoomMgrType, "PickUpRooms");
        private static readonly Action<long> RoomClearRooms = Static<Action<long>>(RoomMgrType, "ClearRooms");
        private static readonly Action RoomClearAutoBotRooms = Static<Action>(RoomMgrType, "ClearAutoBotRooms");
        private static readonly FieldInfo RoomNextPickTick = StaticField(RoomMgrType, "m_nextPickTick");
        private static readonly FieldInfo RoomNextClearTick = StaticField(RoomMgrType, "m_nextClearTick");
        private static readonly Action<long> GameUpdateGames = Static<Action<long>>(GameMgrType, "smethod_1");
        private static readonly Action<long> GameSweepStopped = Static<Action<long>>(GameMgrType, "smethod_2");
        private static readonly FieldInfo GameNextSweepTick = StaticField(GameMgrType, "long_0");

        public static Harness Current { get; private set; }

        public int Step => m_step;

        public Harness(int seed, int maxSteps, int players)
        {
            m_seed = seed;
            m_maxSteps = maxSteps;
            m_players = players;
            Current = this;
        }

        private static T Static<T>(Type t, string name) where T : Delegate
        {
            MethodInfo m = t.GetMethod(name, BindingFlags.Static | BindingFlags.NonPublic | BindingFlags.Public)
                ?? throw new MissingMethodException(t.FullName, name);
            return (T)Delegate.CreateDelegate(typeof(T), m);
        }

        private static FieldInfo StaticField(Type t, string name)
        {
            return t.GetField(name, BindingFlags.Static | BindingFlags.NonPublic | BindingFlags.Public)
                ?? throw new MissingFieldException(t.FullName, name);
        }

        /// <summary>
        /// Installs the virtual clock and a pre-seed shared Random. Must run before any battle type is touched, so
        /// that every Det.NewRandom() call (manager ThreadSafeRandoms included) returns a proxy.
        /// </summary>
        public static void InstallHooks()
        {
            Det.SharedRandom = new Random(0);
            Det.TickSource = () => Current != null ? Current.m_now : T0;
            Det.NowSource = () => Epoch0.AddMilliseconds((Current != null ? Current.m_now : T0) - T0);
        }

        /// <summary>FightServer.Start, minus the listening socket, script compilation and the two threads.</summary>
        public void InitManagers()
        {
            Check(StartScriptComponents(), "Script components");
            Check(ProxyRoomMgr.Setup(), "RoomMgr.Setup");
            Check(GameMgr.Setup(0, 4), "GameMgr.Setup");
            Check(MapMgr.Init(), "MapMgr Init");
            Check(ItemMgr.Init(), "ItemMgr Init");
            Check(PropItemMgr.Init(), "PropItemMgr Init");
            Check(BallMgr.Init(), "BallMgr Init");
            Check(BallConfigMgr.Init(), "BallConfigMgr Init");
            Check(DropMgr.Init(), "DropMgr Init");
            Check(NPCInfoMgr.Init(), "NPCInfoMgr Init");
            Check(WindMgr.Init(), "WindMgr Init");
            Check(LanguageMgr.Setup(""), "LanguageMgr Init");
            GameEventMgr.Notify(ScriptEvent.Loaded);
            // Static initializers that would otherwise run inside the first battle: PVPGame's draw two numbers
            // (LeagueMoney_*) and read appSettings; run them now so they consume the pre-seed stream, not the seed.
            RuntimeHelpers.RunClassConstructor(typeof(PVPGame).TypeHandle);
            RuntimeHelpers.RunClassConstructor(typeof(BaseGame).TypeHandle);
            RuntimeHelpers.RunClassConstructor(typeof(BattleGame).TypeHandle);
            RuntimeHelpers.RunClassConstructor(typeof(ProxyRoomMgr).TypeHandle);
            RuntimeHelpers.RunClassConstructor(typeof(GameMgr).TypeHandle);
            RuntimeHelpers.RunClassConstructor(typeof(ThreadSafeRandom).TypeHandle);
        }

        private static void Check(bool ok, string text)
        {
            if (!ok)
            {
                throw new InvalidOperationException(text + ": False");
            }
        }

        private static bool StartScriptComponents()
        {
            ScriptMgr.InsertAssembly(typeof(FightServer).Assembly);
            ScriptMgr.InsertAssembly(typeof(BaseGame).Assembly);
            foreach (Assembly asm in ScriptMgr.Scripts)
            {
                GameEventMgr.RegisterGlobalEvents(asm, typeof(GameServerStartedEventAttribute), GameServerEvent.Started);
                GameEventMgr.RegisterGlobalEvents(asm, typeof(GameServerStoppedEventAttribute), GameServerEvent.Stopped);
                GameEventMgr.RegisterGlobalEvents(asm, typeof(ScriptLoadedEventAttribute), ScriptEvent.Loaded);
                GameEventMgr.RegisterGlobalEvents(asm, typeof(ScriptUnloadedEventAttribute), ScriptEvent.Unloaded);
            }
            return true;
        }

        /// <summary>The seeding point: managers loaded, type initializers done, clock at T0, before step 0.</summary>
        public void Seed()
        {
            m_now = T0;
            Det.SharedRandom = new Random(m_seed);
        }

        public void Run(string outPath)
        {
            m_conns = new[] { new FakeServerClient(0, this), new FakeServerClient(1, this) };
            m_bot = new RoadBot(this, m_seed, m_players);
            string endReason = "max_steps";
            for (m_step = 0; m_step <= m_maxSteps; m_step++)
            {
                m_now = T0 + (long)m_step * StepMs;
                m_stepOutputs.Clear();
                if (m_step == 0)
                {
                    // Both threads start: their next-run tick counters are "now".
                    RoomNextPickTick.SetValue(null, m_now);
                    RoomNextClearTick.SetValue(null, m_now);
                    GameNextSweepTick.SetValue(null, m_now);
                    // Road connects its FightServerConnector (conn 0) and its RingStation connector (conn 1).
                    foreach (FakeServerClient c in m_conns)
                    {
                        Record("{\"step\":0,\"dir\":\"connect\",\"conn\":" + c.Conn + "}");
                        c.FakeConnect(NewRsa());
                    }
                }
                if (m_pending.TryGetValue(m_step, out List<(int conn, byte[] bytes)> inputs))
                {
                    m_pending.Remove(m_step);
                    foreach ((int conn, byte[] bytes) in inputs)
                    {
                        RecordPacket("in", conn, bytes);
                        m_inCount++;
                        m_conns[conn].Receive(bytes);
                    }
                }
                RoomTick(m_now);
                if (m_step % GameTickEvery == 0)
                {
                    GameTick(m_now);
                }
                m_bot.OnStepEnd(m_step, m_stepOutputs);
                if (m_bot.EndStep >= 0 && m_step >= m_bot.EndStep)
                {
                    endReason = m_bot.EndReason;
                    break;
                }
            }
            int lastStep = Math.Min(m_step, m_maxSteps);
            string end = "{\"type\":\"end\",\"step\":" + lastStep + ",\"reason\":" + Json.Str(endReason) + ",\"in\":" + m_inCount
                + ",\"out\":" + m_outCount + ",\"errors\":" + m_errorCount + ",\"game_over\":" + Json.Bool(m_bot.GameOverSeen)
                + ",\"game_stopped\":" + Json.Bool(m_bot.GameStoppedSeen) + "}";
            using (StreamWriter w = new StreamWriter(outPath, false, new UTF8Encoding(false)))
            {
                w.NewLine = "\n";
                w.WriteLine(HeaderJson(lastStep, endReason));
                foreach (string r in m_records)
                {
                    w.WriteLine(r);
                }
                w.WriteLine(end);
            }
            Console.Error.WriteLine("seed {0} players {1}: {2} at step {3}, map {4}, {5} in / {6} out, {7} errors, game over: {8}",
                m_seed, m_players, endReason, lastStep, m_bot.MapId, m_inCount, m_outCount, m_errorCount, m_bot.GameOverSeen);
        }

        private static RSACryptoServiceProvider NewRsa()
        {
            RSACryptoServiceProvider rsa = new RSACryptoServiceProvider();
            rsa.FromXmlString(RsaKeyXml);
            return rsa;
        }

        /// <summary>ProxyRoomMgr.RoomThread, one iteration (THREAD_INTERVAL = 20 ms).</summary>
        private void RoomTick(long start)
        {
            try
            {
                RoomExecuteActions();
                long nextPick = (long)RoomNextPickTick.GetValue(null);
                if (nextPick <= start)
                {
                    RoomNextPickTick.SetValue(null, nextPick + ProxyRoomMgr.PICK_UP_INTERVAL);
                    RoomPickUpRooms(start);
                }
                long nextClear = (long)RoomNextClearTick.GetValue(null);
                if (nextClear <= start)
                {
                    RoomNextClearTick.SetValue(null, nextClear + ProxyRoomMgr.CLEAR_ROOM_INTERVAL);
                    RoomClearRooms(start);
                    RoomClearAutoBotRooms();
                }
            }
            catch (Exception ex)
            {
                log.Error("Room Mgr Thread Error:", ex);
            }
        }

        /// <summary>GameMgr's game thread, one iteration (THREAD_INTERVAL = 40 ms).</summary>
        private void GameTick(long tick)
        {
            try
            {
                GameUpdateGames(tick);
                GameSweepStopped(tick);
            }
            catch (Exception ex)
            {
                log.Error("Room Mgr Thread Error:", ex);
            }
        }

        /// <summary>Called by the fake socket for every packet Fighting sends.</summary>
        public void CaptureOut(int conn, byte[] bytes)
        {
            m_outCount++;
            RecordPacket("out", conn, bytes);
            m_stepOutputs.Add((conn, bytes));
        }

        /// <summary>Queues Road -> Fighting bytes for a later step (in scheduling order within a step).</summary>
        public void Schedule(int step, int conn, byte[] bytes)
        {
            if (step <= m_step)
            {
                throw new InvalidOperationException("inputs must be scheduled for a later step");
            }
            if (!m_pending.TryGetValue(step, out List<(int, byte[])> list))
            {
                list = new List<(int, byte[])>();
                m_pending.Add(step, list);
            }
            list.Add((conn, bytes));
        }

        public void OnLog(string level, string logger, string message, Exception ex)
        {
            if (level == "ERROR" || level == "FATAL")
            {
                m_errorCount++;
            }
            StringBuilder sb = new StringBuilder();
            sb.Append("{\"step\":").Append(m_step).Append(",\"dir\":\"log\",\"level\":").Append(Json.Str(level))
                .Append(",\"logger\":").Append(Json.Str(logger)).Append(",\"msg\":").Append(Json.Str(message));
            if (ex != null)
            {
                sb.Append(",\"exception\":").Append(Json.Str(ex.GetType().FullName + ": " + ex.Message));
            }
            sb.Append('}');
            Record(sb.ToString());
            Console.Error.WriteLine("[step {0}] {1} {2}: {3}{4}", m_step, level, logger, message, ex != null ? Environment.NewLine + ex : "");
        }

        private void Record(string json)
        {
            m_records.Add(json);
        }

        private void RecordPacket(string dir, int conn, byte[] bytes)
        {
            PacketView v = PacketView.Parse(bytes);
            StringBuilder sb = new StringBuilder(bytes.Length * 2 + 128);
            sb.Append("{\"step\":").Append(m_step).Append(",\"dir\":\"").Append(dir).Append("\",\"conn\":").Append(conn)
                .Append(",\"code\":").Append(v.Code);
            if (v.Inner != null)
            {
                sb.Append(",\"inner\":").Append(v.Inner.Code);
                if (v.Inner.Sub >= 0)
                {
                    sb.Append(",\"sub\":").Append(v.Inner.Sub);
                }
            }
            if (dir == "out" && v.IsWindPicture)
            {
                sb.Append(",\"skip_bytes\":true");
            }
            sb.Append(",\"hex\":\"").Append(Convert.ToHexString(bytes).ToLowerInvariant()).Append("\"}");
            Record(sb.ToString());
        }

        private string HeaderJson(int lastStep, string endReason)
        {
            StringBuilder sb = new StringBuilder();
            sb.Append("{\"type\":\"header\",\"format\":").Append(FormatVersion)
                .Append(",\"seed\":").Append(m_seed)
                .Append(",\"players\":").Append(m_players)
                .Append(",\"max_steps\":").Append(m_maxSteps)
                .Append(",\"end_step\":").Append(lastStep)
                .Append(",\"end_reason\":").Append(Json.Str(endReason))
                .Append(",\"step_ms\":").Append(StepMs)
                .Append(",\"game_tick_every\":").Append(GameTickEvery)
                .Append(",\"t0_tick\":").Append(T0)
                .Append(",\"epoch0\":").Append(Json.Str(Epoch0.ToString("yyyy-MM-ddTHH:mm:ss.fff", CultureInfo.InvariantCulture)))
                .Append(",\"random\":\"System.Random(seed) Net5CompatSeedImpl, shared, seeded after manager init\"")
                .Append(",\"map_id\":").Append(m_bot.MapId)
                .Append(",\"game_id\":").Append(m_bot.GameId)
                .Append(",\"connections\":[{\"conn\":0,\"role\":\"road\"},{\"conn\":1,\"role\":\"ringstation\"}]")
                .Append(",\"login_key\":").Append(Json.Str(RoadBot.LoginKey))
                .Append(",\"rsa_key_xml\":").Append(Json.Str(RsaKeyXml))
                .Append(",\"app_settings\":{");
            string[] keys = { "AutoBotWaitSeconds", "DoubleEvent", "GP_RATE", "LeagueMoney_Lose", "LeagueMoney_Win", "LanguagePath" };
            for (int i = 0; i < keys.Length; i++)
            {
                if (i > 0)
                {
                    sb.Append(',');
                }
                sb.Append(Json.Str(keys[i])).Append(':').Append(Json.Str(ConfigurationManager.AppSettings[keys[i]]));
            }
            sb.Append("},\"bot\":").Append(m_bot.DescribeJson()).Append('}');
            return sb.ToString();
        }
    }

    internal static class Json
    {
        public static string Bool(bool b) => b ? "true" : "false";

        public static string Str(string s)
        {
            if (s == null)
            {
                return "null";
            }
            StringBuilder sb = new StringBuilder(s.Length + 2);
            sb.Append('"');
            foreach (char c in s)
            {
                switch (c)
                {
                    case '"': sb.Append("\\\""); break;
                    case '\\': sb.Append("\\\\"); break;
                    case '\n': sb.Append("\\n"); break;
                    case '\r': sb.Append("\\r"); break;
                    case '\t': sb.Append("\\t"); break;
                    default:
                        if (c < 0x20)
                        {
                            sb.Append("\\u").Append(((int)c).ToString("x4", CultureInfo.InvariantCulture));
                        }
                        else
                        {
                            sb.Append(c);
                        }
                        break;
                }
            }
            sb.Append('"');
            return sb.ToString();
        }
    }

    /// <summary>Header fields of a raw packet, and of the packet nested in it for codes 2/32/67.</summary>
    public sealed class PacketView
    {
        public short Code;
        public int ClientId;
        public int P1;
        public int P2;
        public int Sub = -1;
        public GSPacketIn Packet;
        public PacketView Inner;

        public bool IsWindPicture => Inner != null && Inner.Code == 91 && Inner.Sub == 241;

        public static PacketView Parse(byte[] bytes)
        {
            GSPacketIn p = new GSPacketIn((byte[])bytes.Clone(), bytes.Length);
            p.ReadHeader();
            PacketView v = new PacketView { Code = p.Code, ClientId = p.ClientID, P1 = p.Parameter1, P2 = p.Parameter2, Packet = p };
            if ((v.Code == 2 || v.Code == 32 || v.Code == 67) && bytes.Length >= 40)
            {
                GSPacketIn inner = new GSPacketIn((byte[])bytes.Clone(), bytes.Length);
                inner.ReadHeader();
                GSPacketIn ip = inner.ReadPacket();
                v.Inner = new PacketView { Code = ip.Code, ClientId = ip.ClientID, P1 = ip.Parameter1, P2 = ip.Parameter2, Packet = ip };
                if (ip.Code == 91 && ip.Length > 20)
                {
                    v.Inner.Sub = ip.Buffer[20];
                }
            }
            p.Offset = 20;
            return v;
        }
    }
}
