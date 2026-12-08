//! Static files: case-insensitive lookup (the site came from IIS), content types, cache headers,
//! and the content hashes of the Flash client files (<ASSET_HASHES> in config.xml, ?h=).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::Mutex;
use sha2::{Digest, Sha256};

const BLOCKED: &[&str] = &["bin", "obj", "properties", "packages", ".vs", "app_data", "service references"];

pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// Finds `rel` (URL path below the mount, already percent-decoded) under `root`, ignoring case.
pub fn resolve(root: &Path, rel: &str) -> Option<PathBuf> {
    let segments: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    if segments.is_empty() {
        return None;
    }
    for s in &segments {
        if *s == "." || *s == ".." || s.contains('\\') || BLOCKED.iter().any(|b| b.eq_ignore_ascii_case(s)) {
            return None;
        }
    }
    let exact = segments.iter().fold(root.to_path_buf(), |p, s| p.join(s));
    if exact.is_file() {
        return Some(exact);
    }
    let mut cur = root.to_path_buf();
    for (i, s) in segments.iter().enumerate() {
        let last = i == segments.len() - 1;
        let mut found = None;
        for e in std::fs::read_dir(&cur).ok()?.flatten() {
            let ft = match e.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            let ok_type = if last { ft.is_file() || (ft.is_symlink() && e.path().is_file()) } else { ft.is_dir() || (ft.is_symlink() && e.path().is_dir()) };
            if ok_type && e.file_name().to_string_lossy().eq_ignore_ascii_case(s) {
                found = Some(e.path());
                break;
            }
        }
        cur = found?;
    }
    Some(cur)
}

/// Content type as ASP.NET Core's FileExtensionContentTypeProvider (plus the host's overrides);
/// None for unknown extensions (not served, except under /resource).
pub fn content_type(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    let t = match ext.as_str() {
        "swf" => "application/x-shockwave-flash",
        "xml" => "text/xml",
        "map" => "application/octet-stream",
        "htm" | "html" => "text/html",
        "js" => "text/javascript",
        "css" => "text/css",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "txt" => "text/plain",
        "json" => "application/json",
        "mp3" => "audio/mpeg",
        "svg" => "image/svg+xml",
        "woff" => "application/font-woff",
        "woff2" => "font/woff2",
        "ttf" => "application/x-font-ttf",
        "zip" => "application/x-zip-compressed",
        "wav" => "audio/wav",
        "flv" => "video/x-flv",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "wasm" => "application/wasm",
        _ => return mime_guess::from_ext(&ext).first_raw().map(str::to_string),
    };
    Some(t.to_string())
}

/// SHA-256 prefixes of the files under the Flash root, cached per (size, mtime).
pub struct AssetHashes {
    root: PathBuf,
    cache: Mutex<HashMap<PathBuf, (u64, SystemTime, String)>>,
}

impl AssetHashes {
    pub fn new(root: &Path) -> Self {
        AssetHashes { root: root.to_path_buf(), cache: Mutex::new(HashMap::new()) }
    }

    /// First 6 bytes of the SHA-256, lower-case hex (12 digits).
    pub fn get(&self, path: &Path) -> Option<String> {
        let meta = std::fs::metadata(path).ok()?;
        let mtime = meta.modified().ok()?;
        if let Some((len, t, h)) = self.cache.lock().get(path) {
            if *len == meta.len() && *t == mtime {
                return Some(h.clone());
            }
        }
        let data = std::fs::read(path).ok()?;
        let h = hex::encode(&Sha256::digest(&data)[..6]);
        self.cache.lock().insert(path.to_path_buf(), (meta.len(), mtime, h.clone()));
        Some(h)
    }

    /// <ASSET_HASHES> for config.xml: every file except config.xml and *.bak, paths lower-cased.
    pub fn config_element(&self) -> String {
        let mut files = Vec::new();
        walk(&self.root, &mut files);
        self.element("ASSET_HASHES", files)
    }

    /// <REQUEST_HASHES> for config.xml: the *.xml directly under the root (C#: ConfigElement("REQUEST_HASHES",
    /// "*.xml", TopDirectoryOnly); the pattern is case-sensitive on Linux).
    pub fn top_xml_element(&self, name: &str) -> String {
        let mut files = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.root) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() && p.file_name().map_or(false, |n| n.to_string_lossy().ends_with(".xml")) {
                    files.push(p);
                }
            }
        }
        self.element(name, files)
    }

    /// C# AssetHashes.ConfigElement(name, ...): files that differ only by case give one lower-cased path and are
    /// left out (the listed hash could be the other file's); the rest in enumeration order.
    fn element(&self, name: &str, files: Vec<PathBuf>) -> String {
        let mut order: Vec<String> = Vec::new();
        let mut hashes: HashMap<String, Option<String>> = HashMap::new();
        for path in files {
            let rel = match path.strip_prefix(&self.root) {
                Ok(r) => r.to_string_lossy().replace('\\', "/").to_lowercase(),
                Err(_) => continue,
            };
            if rel == "config.xml" || rel.ends_with(".bak") {
                continue;
            }
            match hashes.get_mut(&rel) {
                Some(h) => *h = None,
                None => {
                    // Get(path) of an unreadable file is null in C# too: the entry is then skipped
                    hashes.insert(rel.clone(), self.get(&path));
                    order.push(rel);
                }
            }
        }
        let mut xml = format!("<{}>\n", name);
        for rel in order {
            if let Some(Some(h)) = hashes.get(&rel) {
                xml.push_str(&format!("<A p=\"{}\" h=\"{}\"/>\n", security_escape(&rel), h));
            }
        }
        xml.push_str(&format!("</{}>\n", name));
        xml
    }
}

/// Directory.EnumerateFiles(AllDirectories) order: a directory's files in readdir order, its
/// subdirectories queued and visited after it (breadth first).
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut queue = std::collections::VecDeque::from([dir.to_path_buf()]);
    while let Some(d) = queue.pop_front() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    queue.push_back(p);
                } else {
                    out.push(p);
                }
            }
        }
    }
}

/// SecurityElement.Escape.
fn security_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// HTTP date for Last-Modified.
pub fn http_date(t: SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Utc> = t.into();
    dt.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}
