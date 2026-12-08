//! Request pipeline, in the order Tank.Web's Program.cs set it up: request log, content ETag,
//! WebSocket proxy, handlers, static files, resource proxy, crossdomain.xml.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::body::Body;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{ConnectInfo, FromRequestParts, Path as AxPath, State};
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode};
use http_body_util::BodyExt;
use sha2::{Digest, Sha256};

use crate::app::App;
use crate::ctx::{Ctx, Resp};
use crate::session;
use crate::statics;

const PERMISSIVE_POLICY: &str = "<?xml version=\"1.0\"?><cross-domain-policy><allow-access-from domain=\"*\" /></cross-domain-policy>";
const ETAG_SKIPPED: &[&str] = &["/flash", "/resource", "/socket"];

pub fn router(app: Arc<App>) -> axum::Router {
    axum::Router::new()
        .route("/socket/{port}", axum::routing::any(socket))
        .fallback(dispatch)
        .with_state(app)
}

fn starts_with_ci(path: &str, prefix: &str) -> bool {
    path.len() >= prefix.len() && path[..prefix.len()].eq_ignore_ascii_case(prefix) && (path.len() == prefix.len() || path.as_bytes()[prefix.len()] == b'/')
}

async fn socket(
    State(app): State<Arc<App>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    AxPath(port): AxPath<String>,
    req: Request<Body>,
) -> Response<Body> {
    let port: u16 = match port.parse() {
        Ok(p) if app.web.socket_ports.contains(&p) => p,
        _ => return status(StatusCode::BAD_REQUEST),
    };
    let (mut parts, _) = req.into_parts();
    let ws = match WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
        Ok(ws) => ws,
        Err(_) => return status(StatusCode::BAD_REQUEST),
    };
    let tcp = match tokio::net::TcpStream::connect((app.web.socket_target.as_str(), port)).await {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("Socket proxy: cannot reach {}:{port}: {e}", app.web.socket_target);
            return status(StatusCode::BAD_GATEWAY);
        }
    };
    let peer = peer.ip().to_string();
    ws.on_upgrade(move |ws| crate::socket::bridge(app, ws, tcp, peer, port))
}

fn status(code: StatusCode) -> Response<Body> {
    let mut r = Response::new(Body::empty());
    *r.status_mut() = code;
    r
}

async fn dispatch(State(app): State<Arc<App>>, ConnectInfo(peer): ConnectInfo<SocketAddr>, req: Request<Body>) -> Response<Body> {
    let started = Instant::now();
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();
    let if_none_match = req.headers().get("if-none-match").and_then(|v| v.to_str().ok()).map(str::to_string);
    let etag_applies = method == Method::GET && !ETAG_SKIPPED.iter().any(|p| starts_with_ci(&path, p));

    let resp = handle(app.clone(), peer, req).await;
    let resp = if etag_applies { content_etag(resp, if_none_match.as_deref()) } else { resp };

    let code = resp.status.as_u16();
    let q = if !query.is_empty() && query.len() + 1 < 120 { format!("?{query}") } else { String::new() };
    let line = format!("{code} {method} {path}{q} {}ms", started.elapsed().as_millis());
    if code >= 400 {
        tracing::warn!(target: "requests", "{line}");
    } else {
        tracing::info!(target: "requests", "{line}");
    }
    into_response(resp, method == Method::HEAD)
}

/// ETag from a hash of the body for the client's data requests; an unchanged answer becomes a 304.
fn content_etag(mut resp: Resp, if_none_match: Option<&str>) -> Resp {
    if resp.status == StatusCode::OK && !resp.body.is_empty() && !resp.headers.iter().any(|(n, _)| n.eq_ignore_ascii_case("set-cookie")) {
        let etag = format!("\"{}\"", hex::encode(&Sha256::digest(&resp.body)[..12]));
        resp.headers.retain(|(n, _)| {
            !(n.eq_ignore_ascii_case("etag") || n.eq_ignore_ascii_case("cache-control") || n.eq_ignore_ascii_case("last-modified") || n.eq_ignore_ascii_case("expires"))
        });
        resp.headers.push(("ETag".into(), etag.clone()));
        resp.headers.push(("Cache-Control".into(), "private, no-cache".into()));
        if let Some(inm) = if_none_match {
            if inm.split(',').any(|t| t.trim() == etag || t.trim() == format!("W/{etag}")) {
                resp.status = StatusCode::NOT_MODIFIED;
                resp.body.clear();
                resp.content_type = None;
            }
        }
    }
    resp
}

fn into_response(mut resp: Resp, head: bool) -> Response<Body> {
    // ASP.NET Core's session middleware marks every response private unless it says otherwise
    // (not the bare 500 of a handler that threw).
    let bare_error = resp.status == StatusCode::INTERNAL_SERVER_ERROR && resp.content_type.is_none() && resp.body.is_empty();
    if !bare_error && !resp.headers.iter().any(|(n, _)| n.eq_ignore_ascii_case("cache-control")) {
        resp.headers.push(("Cache-Control".into(), "private".into()));
    }
    let mut b = Response::builder().status(resp.status);
    if let Some(ct) = &resp.content_type {
        b = b.header("Content-Type", ct);
    }
    for (n, v) in &resp.headers {
        if let Ok(v) = HeaderValue::from_str(v) {
            b = b.header(n.as_str(), v);
        }
    }
    let len = resp.body.len();
    let body = if head { Body::empty() } else { Body::from(resp.body) };
    let mut r = b.body(body).unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR));
    if resp.status != StatusCode::NOT_MODIFIED {
        r.headers_mut().insert("Content-Length", HeaderValue::from(len));
    }
    r
}

fn parse_pairs(s: &str) -> Vec<(String, String)> {
    form_urlencoded::parse(s.as_bytes()).map(|(k, v)| (k.into_owned(), v.into_owned())).collect()
}

fn parse_cookies(headers: &HeaderMap) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for v in headers.get_all("cookie") {
        if let Ok(s) = v.to_str() {
            for part in s.split(';') {
                if let Some((k, v)) = part.split_once('=') {
                    out.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
        }
    }
    out
}

async fn handle(app: Arc<App>, peer: SocketAddr, req: Request<Body>) -> Resp {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let decoded_path = percent_encoding::percent_decode_str(&path).decode_utf8_lossy().into_owned();

    if path == "/" && (method == Method::GET || method == Method::HEAD) {
        return Resp::redirect("/index.htm");
    }
    if decoded_path.eq_ignore_ascii_case("/flash/config.xml") && (method == Method::GET || method == Method::HEAD) {
        return crate::pages::config_xml(&app).await;
    }

    if let Some(handler) = app.registry.get(&decoded_path) {
        let (parts, body) = req.into_parts();
        let body = match body.collect().await {
            Ok(b) => b.to_bytes(),
            Err(_) => return Resp::status(400),
        };
        let raw_query = parts.uri.query().unwrap_or("").to_string();
        let is_form = parts
            .headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|c| c.to_ascii_lowercase().starts_with("application/x-www-form-urlencoded"))
            .unwrap_or(false);
        let form = if is_form { parse_pairs(&String::from_utf8_lossy(&body)) } else { Vec::new() };
        let cookies = parse_cookies(&parts.headers);
        let session_id = cookies.iter().find(|(k, _)| k == session::COOKIE).map(|(_, v)| v.clone());
        let ctx = Ctx {
            app: app.clone(),
            method: parts.method.clone(),
            path: decoded_path.clone(),
            query: parse_pairs(&raw_query),
            raw_query,
            form,
            cookies,
            headers: parts.headers,
            remote_ip: peer.ip().to_canonical().to_string(),
            body,
            session: app.sessions.open(session_id.as_deref()),
        };
        let (ctx, result) = handler(ctx).await;
        let mut resp = match result {
            Ok(r) => r,
            Err(e) => {
                tracing::error!("Unhandled exception in {decoded_path}: {e:#}");
                // Kestrel's answer to a handler that throws: status only, no headers.
                let mut r = Resp::status(500);
                r.content_type = None;
                r
            }
        };
        if let Some(cookie) = ctx.session.new_cookie() {
            // ASP.NET Core's session middleware makes the response that sets the cookie uncacheable.
            resp.headers.retain(|(n, _)| !["cache-control", "expires", "pragma"].iter().any(|h| n.eq_ignore_ascii_case(h)));
            resp.headers.push(("Cache-Control".into(), "no-cache,no-store".into()));
            resp.headers.push(("Expires".into(), "-1".into()));
            resp.headers.push(("Pragma".into(), "no-cache".into()));
            resp.headers.push(("Set-Cookie".into(), cookie));
        }
        return resp;
    }

    // An .ashx/.aspx without a handler (its class was not compiled) is a 404, never its source.
    let lower = decoded_path.to_ascii_lowercase();
    if lower.ends_with(".ashx") || lower.ends_with(".aspx") || lower.ends_with(".cs") {
        return Resp::status(404);
    }

    if method == Method::GET || method == Method::HEAD {
        let rel_of = |prefix: &str| -> Option<String> {
            if starts_with_ci(&decoded_path, prefix) {
                Some(decoded_path[prefix.len()..].to_string())
            } else {
                None
            }
        };
        let query_h = req.uri().query().map(parse_pairs).and_then(|q| q.into_iter().find(|(k, _)| k == "h").map(|(_, v)| v));
        // /flash: revalidate, unless ?h= is the file's current hash.
        if let Some(rel) = rel_of("/flash") {
            if let Some(file) = statics::resolve(&app.web.flash_root, &rel) {
                if let Some(r) = serve_file(&file, false, req.headers()).await {
                    let h = query_h.as_deref().map(|h| if h.len() > 12 { &h[..12] } else { h }).unwrap_or("");
                    let current = !h.is_empty() && app.assets.get(&file).as_deref() == Some(h);
                    return r.header("Cache-Control", if current { statics::IMMUTABLE } else { "no-cache" });
                }
            }
        }
        if let Some(rel) = rel_of("/resource") {
            let roots = std::iter::once(app.web.resource_root.clone()).chain(if app.web.resource_upstream.is_empty() {
                None
            } else {
                app.web.resource_cache_root.clone()
            });
            for root in roots {
                if let Some(file) = statics::resolve(&root, &rel) {
                    if let Some(r) = serve_file(&file, true, req.headers()).await {
                        return r.header("Cache-Control", statics::IMMUTABLE);
                    }
                }
            }
        }
        // /Request: like /flash (the server rewrites the templates, e.g. daily rankings), revalidated unless ?h= is current.
        if let Some(rel) = rel_of("/Request") {
            if let Some(file) = statics::resolve(&app.web.request_root, &rel) {
                if let Some(r) = serve_file(&file, false, req.headers()).await {
                    let h = query_h.as_deref().map(|h| if h.len() > 12 { &h[..12] } else { h }).unwrap_or("");
                    let current = !h.is_empty() && app.assets.get(&file).as_deref() == Some(h);
                    return r.header("Cache-Control", if current { statics::IMMUTABLE } else { "no-cache" });
                }
            }
        }
        if let Some(file) = statics::resolve(&app.web.site_root, &decoded_path) {
            if let Some(r) = serve_file(&file, false, req.headers()).await {
                return r.header("Cache-Control", "no-cache");
            }
        }
        if starts_with_ci(&decoded_path, "/resource") && !app.web.resource_upstream.is_empty() {
            if let Some(r) = crate::resource_proxy::fetch(&app, &decoded_path["/resource".len()..], req.uri().query(), method == Method::GET).await {
                return r;
            }
        }
    }
    if decoded_path.to_ascii_lowercase().ends_with("/crossdomain.xml") {
        return Resp::typed("text/xml", PERMISSIVE_POLICY);
    }
    Resp::status(404)
}

/// A static file with Last-Modified / ETag and conditional GET (StaticFileMiddleware).
async fn serve_file(file: &std::path::Path, unknown_ok: bool, headers: &HeaderMap) -> Option<Resp> {
    let ct = match statics::content_type(file) {
        Some(ct) => ct,
        None if unknown_ok => "application/octet-stream".to_string(),
        None => return None,
    };
    let meta = tokio::fs::metadata(file).await.ok()?;
    let modified = meta.modified().ok();
    let last_modified = modified.map(statics::http_date).unwrap_or_default();
    let secs = modified.and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let etag = format!("\"{:x}\"", secs ^ meta.len());
    let inm = headers.get("if-none-match").and_then(|v| v.to_str().ok());
    let ims = headers.get("if-modified-since").and_then(|v| v.to_str().ok());
    let not_modified = match inm {
        Some(v) => v.split(',').any(|t| t.trim() == etag || t.trim() == "*"),
        None => ims.map(|v| v == last_modified).unwrap_or(false),
    };
    let mut r = if not_modified {
        let mut r = Resp::status(304);
        r.content_type = None;
        r
    } else {
        Resp::bytes(&ct, tokio::fs::read(file).await.ok()?)
    };
    r.headers.push(("Last-Modified".into(), last_modified));
    r.headers.push(("ETag".into(), etag));
    r.headers.push(("Accept-Ranges".into(), "bytes".into()));
    Some(r)
}
