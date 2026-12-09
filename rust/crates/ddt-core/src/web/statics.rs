//! Static files as ASP.NET Core's StaticFileMiddleware serves them with Tank.Web's
//! CaseInsensitiveFileProvider (Tank.Web/CaseInsensitiveFileProvider.cs): case-insensitive lookup
//! (the sites came from IIS), content types, Last-Modified / ETag and conditional GET.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

const BLOCKED: &[&str] = &["bin", "obj", "properties", "packages", ".vs", "app_data", "service references"];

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

/// A static file answer (status 200 with the body, or 304).
#[derive(Debug, Clone)]
pub struct FileReply {
    pub status: u16,
    pub content_type: Option<String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// A static file with Last-Modified / ETag and conditional GET (StaticFileMiddleware).
pub async fn serve_file(file: &Path, unknown_ok: bool, if_none_match: Option<&str>, if_modified_since: Option<&str>) -> Option<FileReply> {
    let ct = match content_type(file) {
        Some(ct) => ct,
        None if unknown_ok => "application/octet-stream".to_string(),
        None => return None,
    };
    let meta = tokio::fs::metadata(file).await.ok()?;
    let modified = meta.modified().ok();
    let last_modified = modified.map(http_date).unwrap_or_default();
    let secs = modified.and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let etag = format!("\"{:x}\"", secs ^ meta.len());
    let inm = if_none_match;
    let ims = if_modified_since;
    let not_modified = match inm {
        Some(v) => v.split(',').any(|t| t.trim() == etag || t.trim() == "*"),
        None => ims.map(|v| v == last_modified).unwrap_or(false),
    };
    let mut r = if not_modified {
        FileReply { status: 304, content_type: None, headers: Vec::new(), body: Vec::new() }
    } else {
        FileReply { status: 200, content_type: Some(ct), headers: Vec::new(), body: tokio::fs::read(file).await.ok()? }
    };
    r.headers.push(("Last-Modified".into(), last_modified));
    r.headers.push(("ETag".into(), etag));
    r.headers.push(("Accept-Ranges".into(), "bytes".into()));
    Some(r)
}

/// HTTP date for Last-Modified.
pub fn http_date(t: SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Utc> = t.into();
    dt.format("%a, %d %b %Y %H:%M:%S GMT").to_string()
}
