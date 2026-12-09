//! Static files: case-insensitive lookup (the site came from IIS), content types, cache headers,
//! and the content hashes of the Flash client files (<ASSET_HASHES> in config.xml, ?h=).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::Mutex;

pub use ddt_core::web::statics::resolve;
use sha2::{Digest, Sha256};

pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";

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

