//! Host settings (the "Admin.*" appSettings of GameAdmin.Web, GameAdmin.Web/App.config) and the
//! shared application state.

use std::path::{Path, PathBuf};

use ddt_core::lang::Language;
use ddt_core::{AppSettings, Db};

use crate::bussiness::ItemMgr;

pub struct App {
    pub settings: AppSettings,
    pub db: Db,
    pub http: reqwest::Client,
    /// LanguageMgr (LanguagePath, appended to the program folder).
    pub lang: Language,
    /// ItemMgr's templates.
    pub items: ItemMgr,
    /// Admin.Root: the original GameAdmin site (pages, scripts, images).
    pub root: PathBuf,
    /// Admin.Urls, ';'-separated.
    pub urls: String,
    /// Admin.Password: empty refuses every login.
    pub password: String,
}

impl App {
    /// ConfigurationManager.AppSettings[key] (None when missing).
    pub fn setting(&self, key: &str) -> Option<&str> {
        self.settings.raw(key)
    }

    /// AdminMethods.cs:33 Setting: int.TryParse(AppSettings[key]) or the fallback.
    pub fn setting_int(&self, key: &str, fallback: i32) -> i32 {
        self.setting(key).and_then(crate::json::parse_net_int).unwrap_or(fallback)
    }

    /// AppSettings["Resource"]: the item icons' base URL (null concatenates as "").
    pub fn resource(&self) -> &str {
        self.setting("Resource").unwrap_or("")
    }
}

/// Program.cs:247 ResolvePath: Path.GetFullPath, relative to the program folder.
pub fn resolve_path(base: &Path, path: &str) -> PathBuf {
    let p = Path::new(path);
    let full = if p.is_absolute() { p.to_path_buf() } else { base.join(p) };
    let mut out = PathBuf::new();
    for c in full.components() {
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
