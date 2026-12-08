//! Host settings (the "Web.*" appSettings of Tank.Web) and the shared application state.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ddt_core::{AppSettings, Db};

use crate::legacy::{Language, LoginTable};
use crate::registry::Registry;
use crate::session::SessionStore;
use crate::statics::AssetHashes;

pub struct WebSettings {
    pub urls: Vec<String>,
    pub public_base_url: String,
    pub request_root: PathBuf,
    pub site_root: PathBuf,
    pub flash_root: PathBuf,
    pub resource_root: PathBuf,
    pub resource_upstream: String,
    pub resource_cache_root: Option<PathBuf>,
    pub ruffle: bool,
    pub ruffle_url: String,
    pub socket_host: String,
    pub socket_target: String,
    pub socket_ports: Vec<u16>,
}

impl WebSettings {
    pub fn load(s: &AppSettings, base: &Path) -> Self {
        let resolve = |p: &str| -> PathBuf {
            let p = Path::new(p);
            let full = if p.is_absolute() { p.to_path_buf() } else { base.join(p) };
            normalize(&full)
        };
        let cache = match s.raw("Web.ResourceCacheRoot") {
            Some(v) if v.trim().is_empty() => None,
            Some(v) => Some(resolve(v.trim())),
            None => Some(resolve("../../../../resource-cache")),
        };
        WebSettings {
            urls: s.get("Web.Urls", "http://127.0.0.1:8080").split(';').filter(|u| !u.is_empty()).map(str::to_string).collect(),
            public_base_url: s.get("Web.PublicBaseUrl", "http://127.0.0.1:8080").trim_end_matches('/').to_string(),
            request_root: resolve(&s.get("Web.RequestRoot", "../../../../Tank.Request")),
            site_root: resolve(&s.get("Web.SiteRoot", "../../../../Tank.Flash")),
            flash_root: resolve(&s.get("Web.FlashRoot", "../../../../Source Flash/FlashSV1")),
            resource_root: resolve(&s.get("Web.ResourceRoot", "../../../../resource")),
            resource_upstream: s.get("Web.ResourceUpstream", ""),
            resource_cache_root: cache,
            ruffle: !s.get("Web.Ruffle", "true").eq_ignore_ascii_case("false"),
            ruffle_url: s.get("Web.RuffleUrl", "https://unpkg.com/@ruffle-rs/ruffle@0.7.1/ruffle.js"),
            socket_host: s.get("Web.SocketHost", "127.0.0.1"),
            socket_target: s.get("Web.SocketTarget", "127.0.0.1"),
            socket_ports: s.get("Web.SocketPorts", "9500").split(',').filter_map(|p| p.trim().parse().ok()).collect(),
        }
    }
}

/// Path.GetFullPath without touching the disk.
fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub struct App {
    pub settings: AppSettings,
    pub web: WebSettings,
    pub db: Db,
    pub sessions: Arc<SessionStore>,
    pub registry: Registry,
    pub assets: AssetHashes,
    /// hashes of the Tank.Request templates: <REQUEST_HASHES> in config.xml
    pub request_hashes: AssetHashes,
    pub lang: Language,
    /// Tank.Request PlayerManager: one-time game passwords registered by CreateLogin.aspx.
    pub players: LoginTable,
    /// Tank.Flash LoadingManager: accounts that passed checkuser.ashx.
    pub loading: LoginTable,
    pub http: reqwest::Client,
}

impl App {
    /// StaticsMgr.CurrentPath: the Tank.Request folder, where the XML builders write.
    pub fn request_path(&self) -> &Path {
        &self.web.request_root
    }

    pub fn setting(&self, key: &str) -> Option<&str> {
        self.settings.raw(key)
    }
}
