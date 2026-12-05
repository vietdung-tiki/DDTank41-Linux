//! Center.Service in Rust: the hub the game servers (Road) connect to over TCP, plus the
//! ICenterService SOAP endpoint the web (Tank.Request/Tank.Web) and Road call.
//!
//! usage: center <Center.Service.dll.config> [appSettings.local.config ...]
//! Relative paths (LanguagePath, SystemNoticePath, macrodrop/) are taken from the first file's folder.

mod client;
mod server;
mod soap;
mod timers;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;
use std::time::Duration;

use ddt_core::lang::Language;
use ddt_core::{AppSettings, Db};
use parking_lot::Mutex;

use server::{Center, State, EDITION};

fn component(ok: bool, name: &str) -> anyhow::Result<()> {
    tracing::info!("{name}: {ok}");
    if !ok {
        anyhow::bail!("Failed to start the server: {name}");
    }
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();

    let files: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        anyhow::bail!("usage: center <appSettings file>...");
    }
    let settings = AppSettings::load(&files)?;
    let base = files[0].parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let base = std::fs::canonicalize(&base).unwrap_or(base);
    let lang = Language::load(&base.join(settings.get("LanguagePath", "Languages/Language-vn.txt")));

    let center = Arc::new(Center {
        db: Db::new(&settings)?,
        settings: Mutex::new(settings),
        files,
        base,
        lang,
        state: Mutex::new(State::default()),
        clients: Mutex::new(Vec::new()),
        next_client: AtomicU64::new(1),
        aas: AtomicBool::new(false),
        daily_award: AtomicBool::new(false),
        cess: Mutex::new(0.1),
    });
    center.load_config();

    // CenterServer.Start, in its order.
    let edition = center.refresh_game_properties().await;
    component(edition == EDITION, &format!("Check Server Edition:{EDITION}"))?;

    let ip = center.setting("IP", "127.0.0.1");
    let port = center.setting_i64("Port", 9202);
    let listener = tokio::net::TcpListener::bind(format!("{ip}:{port}")).await;
    component(listener.is_ok(), &format!("InitSocket Port:{port}"))?;

    let host = center.setting("CenterServiceHost", "127.0.0.1");
    let host = if host.trim().is_empty() { "127.0.0.1".to_string() } else { host };
    let http_port = center.setting_i64("CenterServiceHttpPort", 2008);
    let http = tokio::net::TcpListener::bind(format!("{host}:{http_port}")).await;
    if let Err(e) = &http {
        tracing::error!("Center service http://{host}:{http_port}/CenterService/: {e}");
    }
    component(http.is_ok(), "Center Service")?;
    tracing::info!("Center service: http://{host}:{http_port}/CenterService/");

    component(center.start_server_list().await, "Load serverlist")?;
    component(center.init_macro_drop(), "Init MacroDropMgr")?;
    component(center.start_world(), "WorldMgr Init")?;
    timers::start(center.clone());
    component(true, "Init Global Timers")?;

    {
        let c = center.clone();
        tokio::spawn(async move {
            let period = Duration::from_secs(300);
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
            loop {
                t.tick().await;
                c.macro_drop_tick();
            }
        });
    }

    tokio::spawn(client::listen(center.clone(), listener?));
    {
        let app = soap::router(center.clone());
        let http = http?;
        tokio::spawn(async move {
            if let Err(e) = axum::serve(http, app).await {
                tracing::error!("Center service: {e}");
            }
        });
    }
    tracing::info!("GameServer is now open for connections!");

    shutdown_signal().await;
    tracing::info!("Server Stopping...");
    timers::save(&center).await;
    tracing::info!("Server Stopped!");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = ctrl_c => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = ctrl_c.await;
    }
}
