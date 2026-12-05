//! Fetches /resource/ files that are not available locally from Web.ResourceUpstream, and saves
//! them under Web.ResourceCacheRoot (ResourceProxy.cs). Upstream 404s are remembered for 10 minutes.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::app::App;
use crate::ctx::Resp;
use crate::statics::IMMUTABLE;

const MISS_TTL: Duration = Duration::from_secs(600);
const PASSED: &[&str] = &["Content-Type", "Last-Modified", "ETag"];

fn misses() -> &'static Mutex<HashMap<String, Instant>> {
    static M: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(HashMap::new()))
}

pub async fn fetch(app: &App, rest: &str, query: Option<&str>, is_get: bool) -> Option<Resp> {
    if rest.is_empty() || rest.contains("..") || rest.contains('\\') {
        return None;
    }
    let relative = rest.trim_start_matches('/').to_string();
    let upstream = if app.web.resource_upstream.ends_with('/') { app.web.resource_upstream.clone() } else { format!("{}/", app.web.resource_upstream) };
    let q = query.map(|q| format!("?{q}")).unwrap_or_default();
    let key = relative.to_lowercase();
    if let Some(t) = misses().lock().get(&key) {
        if t.elapsed() < MISS_TTL {
            return Some(Resp::status(404));
        }
    }
    let send = |rel: String| {
        let url = format!("{upstream}{rel}{q}");
        let req = if is_get { app.http.get(&url) } else { app.http.head(&url) };
        async move { req.timeout(Duration::from_secs(60)).send().await }
    };
    let mut resp = match send(relative.clone()).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("Upstream fetch failed for {relative}: {e}");
            return Some(Resp::status(502));
        }
    };
    let lower = relative.to_lowercase();
    if resp.status().as_u16() == 404 && lower != relative {
        if let Ok(r) = send(lower).await {
            resp = r;
        }
    }
    let code = resp.status().as_u16();
    if !resp.status().is_success() {
        if code == 404 {
            misses().lock().insert(key, Instant::now());
        }
        tracing::warn!("Upstream {code} for {relative}");
        return Some(Resp::status(code));
    }
    let mut headers: Vec<(String, String)> = Vec::new();
    for name in PASSED {
        if let Some(v) = resp.headers().get(*name).and_then(|v| v.to_str().ok()) {
            headers.push((name.to_string(), v.to_string()));
        }
    }
    let expected = resp.content_length();
    let body = if is_get {
        match resp.bytes().await {
            Ok(b) => b.to_vec(),
            Err(e) => {
                tracing::warn!("Upstream fetch failed for {relative}: {e}");
                return Some(Resp::status(502));
            }
        }
    } else {
        Vec::new()
    };
    if is_get && code == 200 {
        if let Some(root) = &app.web.resource_cache_root {
            if expected.map(|e| e as usize == body.len()).unwrap_or(true) {
                let file = root.join(&relative);
                if file.starts_with(root) {
                    if let Some(dir) = file.parent() {
                        let _ = std::fs::create_dir_all(dir);
                    }
                    let tmp = file.with_extension(format!("{}.part", uuid::Uuid::new_v4().simple()));
                    if std::fs::write(&tmp, &body).is_ok() && std::fs::rename(&tmp, &file).is_ok() {
                        tracing::info!("Cached {relative} ({} bytes)", body.len());
                    } else {
                        let _ = std::fs::remove_file(&tmp);
                    }
                }
            }
        }
    }
    let ct = headers.iter().find(|(n, _)| n == "Content-Type").map(|(_, v)| v.clone()).unwrap_or_else(|| "application/octet-stream".into());
    let mut r = Resp::bytes(&ct, body);
    r.headers.extend(headers.into_iter().filter(|(n, _)| n != "Content-Type"));
    r.headers.push(("Cache-Control".into(), IMMUTABLE.into()));
    Some(r)
}
