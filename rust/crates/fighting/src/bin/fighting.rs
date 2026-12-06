//! Fighting.Service in Rust (C#: Fighting.Service/Program.cs + Action/ConsoleStart.cs +
//! Fighting.Server/FightServer.cs).
//!
//! usage: fighting [Fighting.Service.dll.config [appSettings.local.config ...]]
//! (default: those two files in the current directory). The working directory becomes the first
//! file's folder, where map/, bomb/ and Languages/ are, as next to the .NET service's exe.

use std::io::BufRead;
use std::path::PathBuf;
use std::sync::mpsc;

use ddt_core::AppSettings;
use fighting::fight_server::{init_component, init_managers, run_type_initializers};
use fighting::fight_server_config::FightServerConfig;
use fighting::net::{self, CoreEvent};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();

    let mut files: Vec<PathBuf> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).map(PathBuf::from).collect();
    if files.is_empty() {
        files = vec![PathBuf::from("Fighting.Service.dll.config"), PathBuf::from("appSettings.local.config")];
    }
    let files: Vec<PathBuf> = files.iter().map(|f| std::fs::canonicalize(f).unwrap_or_else(|_| f.clone())).collect();
    // ConsoleStart: new FightServerConfig().Load(); on failure print the message and return
    let settings = match AppSettings::load(&files) {
        Ok(s) => s,
        Err(e) => {
            println!("{e:#}");
            return;
        }
    };
    let config = match FightServerConfig::load(&settings) {
        Ok(c) => c,
        Err(e) => {
            println!("{e:#}");
            return;
        }
    };
    if let Some(dir) = files[0].parent() {
        if let Err(e) = std::env::set_current_dir(dir) {
            tracing::error!("cd {}: {e}", dir.display());
        }
    }
    if let Err(e) = start(settings, config) {
        tracing::error!("Failed to start the server: {e:#}");
    }
}

/// C#: FightServer.cs:128 `Start()`, then the console loop until `exit` or Ctrl-C.
fn start(settings: AppSettings, config: FightServerConfig) -> anyhow::Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread().enable_all().thread_name("fight-net").build()?;
    let ip = config.ip.clone().unwrap_or_default();
    let listener = rt.block_on(tokio::net::TcpListener::bind(format!("{}:{}", ip.trim(), config.port)));
    if let Err(e) = &listener {
        tracing::error!("InitSocket: {e}");
    }
    init_component(listener.is_ok(), &format!("InitSocket Port:{}", config.port))?;
    let listener = listener?;
    // RecompileScripts: scripts are compiled into the binary
    init_component(true, "Recompile Scripts")?;

    let (tx, rx) = mpsc::channel::<CoreEvent>();
    let (ready_tx, ready_rx) = mpsc::channel::<anyhow::Result<()>>();
    let core = std::thread::Builder::new().name("fight-core".into()).spawn(move || {
        // the core thread owns the battle state: managers are loaded on it (thread-locals)
        let r = (|| -> anyhow::Result<()> {
            fighting::db::install(&settings)?;
            init_managers()?;
            run_type_initializers();
            Ok(())
        })();
        let ok = r.is_ok();
        let _ = ready_tx.send(r);
        if ok {
            net::core_loop(rx);
        }
    })?;
    ready_rx.recv()??;

    rt.spawn(net::listen(listener, tx.clone()));
    init_component(true, "base.Start()")?;
    tracing::info!("GameServer is now open for connections!");

    // console loop (ConsoleStart.cs:45-127): exit, list -client|-room|-game
    let stop_tx = tx.clone();
    rt.spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        let _ = stop_tx.send(CoreEvent::Stop);
    });
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let cmd = line.trim().to_string();
        if cmd == "exit" {
            let _ = tx.send(CoreEvent::Stop);
            break;
        }
        if cmd.starts_with("list") {
            let _ = tx.send(CoreEvent::Console(cmd));
        }
    }
    // stdin closed (a service without a console): run until Ctrl-C stops the core
    let _ = core.join();
    tracing::info!("Server Stopped!");
    Ok(())
}
