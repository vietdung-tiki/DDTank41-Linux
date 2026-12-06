//! fight-replay: replays FightHarness traces against the Rust Fighting core and compares every
//! outgoing packet (docs/rust/fight-harness.md, "Rust replay").
//!
//! usage: fight-replay <trace.jsonl | dir> [--db <settings>]... [--workdir <dir>] [--all-diffs N]
//!                     [--context N] [--verbose]
//!
//! A directory runs every `*.jsonl` in it, each in a fresh child process (the core keeps static
//! state, like the C# harness's `--seeds`), and prints a summary table.

use std::path::{Path, PathBuf};
use std::process::Command;

use fighting::replay::{run, Options};

fn default_workdir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/FightHarness/bin/Release/net8.0")
}

fn usage() -> ! {
    eprintln!("usage: fight-replay <trace.jsonl | dir> [--db <settings>]... [--workdir <dir>] [--all-diffs N] [--context N] [--verbose]");
    std::process::exit(2);
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut target: Option<PathBuf> = None;
    let mut db: Vec<PathBuf> = Vec::new();
    let mut workdir = default_workdir();
    let mut all_diffs = 1usize;
    let mut context = 6usize;
    let mut verbose = false;
    let mut summary_json = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--db" => db.push(PathBuf::from(args.next().unwrap_or_else(|| usage()))),
            "--workdir" => workdir = PathBuf::from(args.next().unwrap_or_else(|| usage())),
            "--all-diffs" => all_diffs = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--context" => context = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--verbose" | "-v" => verbose = true,
            "--summary-json" => summary_json = true,
            "-h" | "--help" => usage(),
            _ if target.is_none() && !a.starts_with("--") => target = Some(PathBuf::from(a)),
            _ => usage(),
        }
    }
    let target = target.unwrap_or_else(|| usage());
    if db.is_empty() {
        if let Ok(v) = std::env::var("DDT_FIGHT_SETTINGS") {
            db.push(PathBuf::from(v));
        }
    }
    let workdir = std::fs::canonicalize(&workdir).unwrap_or(workdir);
    let abs = |p: &PathBuf| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
    let db: Vec<PathBuf> = db.iter().map(abs).collect();

    if target.is_dir() {
        batch(&target, &db, &workdir, all_diffs);
        return;
    }

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| if verbose { "info".into() } else { "off".into() }))
        .with_writer(std::io::stderr)
        .with_target(false)
        .init();

    // appSettings: the harness's App.config (Fighting.Service's keys), then the DB settings files
    let mut settings = Vec::new();
    let app_config = workdir.join("FightHarness.dll.config");
    if app_config.is_file() {
        settings.push(app_config);
    }
    settings.extend(db);
    let opts = Options { trace: abs(&target), settings, workdir, all_diffs, context, verbose };
    match run(&opts) {
        Ok(oc) => {
            if summary_json {
                let v = serde_json::json!({
                    "pass": oc.pass,
                    "summary": oc.summary,
                    "compared": oc.compared,
                    "expected": oc.expected,
                    "first_divergence": oc.divergences.first().cloned().unwrap_or_default(),
                    "panics": oc.panics.len(),
                    "first_panic": oc.panics.first().cloned().unwrap_or_default(),
                });
                println!("{v}");
            } else {
                println!("{}: {}", target.display(), oc.summary);
                for (i, d) in oc.divergences.iter().enumerate() {
                    println!("divergence {}: {d}", i + 1);
                }
                if !oc.panics.is_empty() {
                    println!("{} panics (C# exceptions) during the run; first ones:", oc.panics.len());
                    for p in oc.panics.iter().take(10) {
                        println!("  {p}");
                    }
                }
            }
            std::process::exit(if oc.pass { 0 } else { 1 });
        }
        Err(e) => {
            if summary_json {
                println!("{}", serde_json::json!({"pass": false, "summary": format!("ERROR: {e:#}"), "compared": 0, "expected": 0, "first_divergence": "", "panics": 0, "first_panic": ""}));
            } else {
                eprintln!("{}: ERROR: {e:#}", target.display());
            }
            std::process::exit(3);
        }
    }
}

/// Natural order: seed2 before seed10.
fn natural_key(p: &Path) -> (String, u64) {
    let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
    let digits: String = name.chars().filter(|c| c.is_ascii_digit()).collect();
    let prefix: String = name.chars().filter(|c| !c.is_ascii_digit()).collect();
    (prefix, digits.parse().unwrap_or(0))
}

fn batch(dir: &Path, db: &[PathBuf], workdir: &Path, all_diffs: usize) {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map(|x| x == "jsonl").unwrap_or(false)).collect())
        .unwrap_or_default();
    files.sort_by_key(|p| natural_key(p));
    let exe = std::env::current_exe().expect("current_exe");
    let mut pass = 0;
    println!("| trace | result | first divergence | panics |");
    println!("|---|---|---|---|");
    for f in files.iter() {
        let mut cmd = Command::new(&exe);
        cmd.arg(f).arg("--summary-json").arg("--workdir").arg(workdir).arg("--all-diffs").arg(all_diffs.to_string());
        for d in db {
            cmd.arg("--db").arg(d);
        }
        let out = cmd.output();
        let name = f.file_name().and_then(|s| s.to_str()).unwrap_or("?").to_string();
        let v: serde_json::Value = match &out {
            Ok(o) => String::from_utf8_lossy(&o.stdout).lines().last().and_then(|l| serde_json::from_str(l).ok()).unwrap_or_else(|| {
                serde_json::json!({"pass": false, "summary": format!("crashed: {}", String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("").replace('|', "/")), "first_divergence": "", "panics": 0})
            }),
            Err(e) => serde_json::json!({"pass": false, "summary": format!("spawn failed: {e}"), "first_divergence": "", "panics": 0}),
        };
        if v["pass"].as_bool().unwrap_or(false) {
            pass += 1;
        }
        let first = v["first_divergence"].as_str().unwrap_or("").lines().take(2).collect::<Vec<_>>().join(" / ").replace('|', "/");
        println!("| {name} | {} | {} | {} |", v["summary"].as_str().unwrap_or(""), first, v["panics"]);
    }
    println!("\n{pass}/{} traces pass", files.len());
}
