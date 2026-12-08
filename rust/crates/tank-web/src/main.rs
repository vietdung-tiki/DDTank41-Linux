#![allow(dead_code)]
//! Tank.Web in Rust: the login site, the HTTP API the Flash client calls (/Request/*.ashx), the
//! client files and resources, and the WebSocket bridge to the game server.
//!
//! Usage: tank-web <appSettings file>...   (later files override earlier ones; relative
//! Web.* paths are resolved against the directory of the first file)

mod app;
mod center;
mod ctx;
mod handlers;
mod legacy;
mod pages;
mod registry;
mod resource_proxy;
mod server;
mod session;
mod socket;
mod statics;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use ddt_core::{AppSettings, Db};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();

    let files: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        anyhow::bail!("usage: tank-web <appSettings file>...");
    }
    let settings = AppSettings::load(&files)?;
    let base = files[0].parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let base = std::fs::canonicalize(&base).unwrap_or(base);
    let web = app::WebSettings::load(&settings, &base);
    tracing::info!("Request root: {}", web.request_root.display());
    tracing::info!("Site root:    {}", web.site_root.display());
    tracing::info!("Flash root:   {}", web.flash_root.display());
    tracing::info!(
        "Resources:    {}{}",
        web.resource_root.display(),
        if web.resource_root.is_dir() { "" } else { " (folder missing)" }
    );

    // LanguageMgr.Setup(requestRoot + "/"): LanguagePath is relative to the Tank.Request folder.
    let lang_path = web.request_root.join(settings.get("LanguagePath", "bin/Languages/Language-vn.txt"));
    let timeout = settings.get_i64("LoginSessionTimeOut", 30);
    let mut registry = registry::Registry::default();
    pages::register(&mut registry);
    handlers::register(&mut registry);

    let app = Arc::new(app::App {
        db: Db::new(&settings)?,
        lang: legacy::Language::load(&lang_path),
        assets: statics::AssetHashes::new(&web.flash_root),
        request_hashes: statics::AssetHashes::new(&web.request_root),
        players: legacy::LoginTable::new(timeout),
        loading: legacy::LoginTable::new(timeout),
        sessions: Arc::new(session::SessionStore::default()),
        registry,
        http: reqwest::Client::builder().build()?,
        web,
        settings,
    });
    tracing::info!("Mapped {} handlers", app.registry.paths().len());

    {
        let app = app.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(60));
            loop {
                tick.tick().await;
                app.players.sweep();
                app.loading.sweep();
                app.sessions.sweep();
            }
        });
    }
    handlers::start_background(app.clone());

    let router = server::router(app.clone());
    let mut tasks = Vec::new();
    for url in &app.web.urls {
        let hostport = url.trim_start_matches("http://").trim_end_matches('/');
        let hostport = hostport.replace("0.0.0.0", "0.0.0.0").replace('*', "0.0.0.0").replace('+', "0.0.0.0");
        let listener = tokio::net::TcpListener::bind(&hostport).await.with_context(|| format!("bind {hostport}"))?;
        let router = router.clone();
        tasks.push(tokio::spawn(async move {
            axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>()).await
        }));
    }
    tracing::info!("Tank.Web listening on {} (public URL {})", app.web.urls.join(";"), app.web.public_base_url);
    tracing::info!("Login page: {}/index.htm", app.web.public_base_url);

    tokio::select! {
        _ = futures_util::future::select_all(tasks) => {},
        _ = tokio::signal::ctrl_c() => {},
        _ = async {
            #[cfg(unix)]
            {
                let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
                term.recv().await;
            }
        } => {},
    }
    Ok(())
}
