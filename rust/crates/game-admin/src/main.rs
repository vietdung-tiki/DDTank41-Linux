//! GameAdmin.Web in Rust: the GameAdmin site (send mail with items, Xu, Vàng and Lễ kim to
//! characters; game options; server notices; the character list). The original pages in
//! Admin.Root are rendered as they are; the code-behind and the mainRequest.ashx page methods are
//! ported from GameAdmin.Web/*.cs.
//!
//! Usage: game-admin <appSettings file>...   (later files override earlier ones; relative paths
//! resolve against the directory of the first file, the .NET program folder)

mod app;
mod bussiness;
mod item_html;
mod items_page;
mod json;
mod methods;
mod pages;
mod server;
mod users;
mod webforms;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context;
use ddt_core::{AppSettings, Db};

/// GameAdmin.Web/Program.cs:36 Main.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();

    let files: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        anyhow::bail!("usage: game-admin <appSettings file>...");
    }
    let settings = AppSettings::load(&files)?;
    // AppContext.BaseDirectory: the folder of the .NET program, where its settings files are.
    let base = files[0].parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let base = if base.as_os_str().is_empty() { std::env::current_dir()? } else { std::fs::canonicalize(&base).unwrap_or(base) };

    let root = app::resolve_path(&base, settings.raw("Admin.Root").unwrap_or("../../../../GameAdmin"));
    let urls = settings.raw("Admin.Urls").unwrap_or("http://127.0.0.1:8081").to_string();
    let password = settings.raw("Admin.Password").unwrap_or("").to_string();
    tracing::info!("Site root: {}", root.display());
    if password.is_empty() {
        tracing::error!("Admin.Password is not set (appSettings.local.config, see deploy/configure-local.sh): every login is refused");
    }

    // LanguageMgr.Setup(AppContext.BaseDirectory): the program folder + LanguagePath.
    let lang = ddt_core::lang::Language::load(&base.join(settings.raw("LanguagePath").unwrap_or("")));
    if lang.is_empty() {
        tracing::error!("LanguageMgr setup failed (check LanguagePath)");
    }

    let app = Arc::new(app::App {
        db: Db::new(&settings)?,
        http: reqwest::Client::builder().build()?,
        lang,
        items: bussiness::ItemMgr::default(),
        root,
        urls,
        password,
        settings,
    });

    // Item templates are needed to send items; load them now instead of on the first mail.
    {
        let app = app.clone();
        tokio::spawn(async move {
            let ok = app.items.init(&app).await && !app.items.get_all_templates().is_empty();
            if ok {
                tracing::info!("Item templates loaded");
            } else {
                tracing::info!("Loading item templates failed");
            }
        });
    }

    let router = server::router(app.clone());
    let mut tasks = Vec::new();
    for url in app.urls.split(';').filter(|u| !u.is_empty()) {
        let hostport = url.trim_start_matches("http://").trim_end_matches('/');
        let hostport = hostport.replace(['*', '+'], "0.0.0.0").replace("localhost", "127.0.0.1");
        let listener = tokio::net::TcpListener::bind(&hostport).await.with_context(|| format!("bind {hostport}"))?;
        let router = router.clone();
        tasks.push(tokio::spawn(async move { axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>()).await }));
    }
    tracing::info!("GameAdmin listening on {}", app.urls);

    tokio::select! {
        _ = futures_select_all(tasks) => {},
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

/// Resolves when the first listener stops.
async fn futures_select_all(tasks: Vec<tokio::task::JoinHandle<std::io::Result<()>>>) {
    let mut set = tokio::task::JoinSet::new();
    for t in tasks {
        set.spawn(t);
    }
    set.join_next().await;
}
