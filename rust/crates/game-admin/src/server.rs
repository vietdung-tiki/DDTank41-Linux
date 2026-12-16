//! The HTTP side of GameAdmin.Web/Program.cs: the cookie login, the pages (rendered from the
//! original .aspx markup), the page methods (POST mainRequest.ashx/<Method>) and the static
//! Images / Scripts / Styles folders.
//!
//! ASP.NET routes and static-file paths ignore case; so does the matching here. The login cookie
//! "GameAdmin" (HttpOnly, SameSite=Strict, 12 hours, renewed after half of it like ASP.NET's sliding
//! expiration) is signed with a key derived from Admin.Password instead of ASP.NET Data Protection.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, Method, Request, Response, StatusCode};
use sha2::{Digest, Sha256};

use crate::app::App;
use crate::methods::{self, Outcome};
use crate::webforms::{Labels, WebFormsLite};

const COOKIE: &str = "GameAdmin";
/// Program.cs:73 ExpireTimeSpan.
const EXPIRE_SECS: u64 = 12 * 3600;

pub fn router(app: Arc<App>) -> axum::Router {
    axum::Router::new().fallback(handle).with_state(app)
}

/// An answer before it becomes an HTTP response.
struct Reply {
    status: u16,
    content_type: Option<String>,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn status(status: u16) -> Reply {
        Reply { status, content_type: None, headers: Vec::new(), body: Vec::new() }
    }
    /// Results.Content(text, contentType).
    fn content(status: u16, content_type: &str, text: String) -> Reply {
        Reply { status, content_type: Some(content_type.into()), headers: Vec::new(), body: text.into_bytes() }
    }
    fn html(text: String) -> Reply {
        Reply::content(200, "text/html; charset=utf-8", text)
    }
    /// Results.Redirect(url): 302.
    fn redirect(url: &str) -> Reply {
        Reply::status(302).header("Location", url)
    }
    fn header(mut self, name: &str, value: &str) -> Reply {
        self.headers.push((name.into(), value.into()));
        self
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// HMAC-SHA256.
fn hmac(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let inner = Sha256::new().chain_update(k.map(|b| b ^ 0x36)).chain_update(msg).finalize();
    Sha256::new().chain_update(k.map(|b| b ^ 0x5c)).chain_update(inner).finalize().into()
}

fn fixed_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// The cookie signing key: changing Admin.Password signs everyone out.
fn cookie_key(app: &App) -> [u8; 32] {
    Sha256::new().chain_update(b"GameAdmin.Web auth cookie\0").chain_update(app.password.as_bytes()).finalize().into()
}

/// A ticket "issued.expires.mac".
fn issue_ticket(app: &App) -> String {
    let issued = now_secs();
    let payload = format!("{issued}.{}", issued + EXPIRE_SECS);
    format!("{payload}.{}", hex(&hmac(&cookie_key(app), payload.as_bytes())))
}

/// Ok(issued) for a valid, unexpired ticket.
fn check_ticket(app: &App, ticket: &str) -> Option<u64> {
    if app.password.is_empty() {
        return None;
    }
    let (payload, mac) = ticket.rsplit_once('.')?;
    let (issued, expires) = payload.split_once('.')?;
    let (issued, expires): (u64, u64) = (issued.parse().ok()?, expires.parse().ok()?);
    if !fixed_time_eq(hex(&hmac(&cookie_key(app), payload.as_bytes())).as_bytes(), mac.as_bytes()) || now_secs() >= expires {
        return None;
    }
    Some(issued)
}

/// The Set-Cookie of SignInAsync (a session cookie holding the ticket).
fn sign_in_cookie(app: &App) -> String {
    format!("{COOKIE}={}; path=/; samesite=strict; httponly", issue_ticket(app))
}

fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for v in headers.get_all("cookie") {
        for part in v.to_str().unwrap_or("").split(';') {
            if let Some((k, val)) = part.trim().split_once('=') {
                if k.trim() == name {
                    return Some(val.trim().to_string());
                }
            }
        }
    }
    None
}

/// The cookie authentication: None when not signed in; Some(renewed Set-Cookie) when signed in
/// (the cookie is reissued once more than half of its lifetime has passed).
fn authenticate(app: &App, headers: &HeaderMap) -> Option<Option<String>> {
    let issued = check_ticket(app, &cookie(headers, COOKIE)?)?;
    Some(if now_secs() - issued > EXPIRE_SECS / 2 { Some(sign_in_cookie(app)) } else { None })
}

/// Uri.EscapeDataString.
fn escape_data_string(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Program.cs:236 IsLocalUrl.
fn is_local_url(url: Option<&str>) -> bool {
    matches!(url, Some(u) if u.starts_with('/') && !u.starts_with("//") && !u.starts_with("/\\"))
}

/// Program.cs:241 LoginPage.
fn login_page(return_url: Option<&str>, failed: bool) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Tank Manager - Login</title>\
         <link href=\"/Styles/Site.css\" rel=\"stylesheet\" type=\"text/css\" /></head><body>\
         <div class=\"page\" style=\"padding:20px\"><h2>Tank Manager</h2>{}\
         <form method=\"post\" action=\"/login\"><input type=\"hidden\" name=\"ReturnUrl\" value=\"{}\" />\
         <label>Mật khẩu: <input type=\"password\" name=\"password\" autofocus /></label> <input type=\"submit\" value=\"Đăng nhập\" />\
         </form></div></body></html>",
        if failed { "<p style=\"color:#FF0000\">Sai mật khẩu.</p>" } else { "" },
        ddt_core::html::html_encode(return_url.unwrap_or(""))
    )
}

/// Program.cs:224 CheckPassword: SHA-256 of both, compared in fixed time; an empty Admin.Password
/// refuses every login.
fn check_password(given: Option<&str>, expected: &str) -> bool {
    let Some(given) = given else { return false };
    if expected.is_empty() {
        return false;
    }
    fixed_time_eq(&Sha256::digest(given.as_bytes()), &Sha256::digest(expected.as_bytes()))
}

/// IQueryCollection / IFormCollection[name] as a string: the values joined with ",", None when missing.
fn collection_value(pairs: &[(String, String)], name: &str) -> Option<String> {
    let values: Vec<&str> = pairs.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect();
    if values.is_empty() {
        None
    } else {
        Some(values.join(","))
    }
}

fn parse_pairs(s: &str) -> Vec<(String, String)> {
    form_urlencoded::parse(s.as_bytes()).into_owned().collect()
}

/// The pages: (route, page file). Program.cs:111-122 MapPage.
const PAGES: &[(&str, &str)] = &[
    ("/", "Default.aspx"),
    ("/Default.aspx", "Default.aspx"),
    ("/Admin/sendMail5Item.aspx", "Admin/sendMail5Item.aspx"),
    ("/Admin/serverConfig.aspx", "Admin/serverConfig.aspx"),
    ("/Admin/notice.aspx", "Admin/notice.aspx"),
    ("/Admin/users.aspx", "Admin/users.aspx"),
    ("/Admin/shop.aspx", "Admin/shop.aspx"),
    ("/Admin/items.aspx", "Admin/items.aspx"),
    ("/Admin/popup.aspx", "Admin/popup.aspx"),
    ("/Admin/popupInfo.aspx", "Admin/popupInfo.aspx"),
    ("/Admin/customItem.aspx", "Admin/customItem.aspx"),
];

/// The page method routes (Program.cs:123-124): "{prefix}{method}".
const METHOD_PREFIXES: &[&str] = &["/Admin/mainRequest.ashx/", "/mainRequest.ashx/"];

/// Static folders under Admin.Root (Program.cs:126).
const STATIC_FOLDERS: &[&str] = &["Images", "Scripts", "Styles"];

async fn handle(State(app): State<Arc<App>>, ConnectInfo(peer): ConnectInfo<SocketAddr>, req: Request<Body>) -> Response<Body> {
    let head = req.method() == Method::HEAD;
    let reply = route(&app, peer, req).await;
    let mut b = Response::builder().status(StatusCode::from_u16(reply.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
    if let Some(ct) = &reply.content_type {
        b = b.header("Content-Type", ct);
    }
    for (k, v) in &reply.headers {
        b = b.header(k.as_str(), v.as_str());
    }
    b.body(if head { Body::empty() } else { Body::from(reply.body) }).unwrap_or_else(|_| Response::new(Body::empty()))
}

async fn route(app: &App, peer: SocketAddr, req: Request<Body>) -> Reply {
    let method = req.method().clone();
    let raw_path = req.uri().path().to_string();
    let raw_query = req.uri().query().unwrap_or("").to_string();
    let path = percent_encoding::percent_decode_str(&raw_path).decode_utf8_lossy().into_owned();
    // Routing tolerates one trailing slash.
    let route_path = if path.len() > 1 { path.strip_suffix('/').unwrap_or(&path) } else { &path };
    let is_get = method == Method::GET || method == Method::HEAD;

    // UseStaticFiles: only GET/HEAD, only known content types; a missing file falls through.
    let if_none_match = req.headers().get("if-none-match").and_then(|v| v.to_str().ok()).map(str::to_string);
    let if_modified_since = req.headers().get("if-modified-since").and_then(|v| v.to_str().ok()).map(str::to_string);
    if is_get {
        for folder in STATIC_FOLDERS {
            let prefix = format!("/{folder}");
            if path.len() > prefix.len() && path[..prefix.len()].eq_ignore_ascii_case(&prefix) && path.as_bytes()[prefix.len()] == b'/' {
                if let Some(file) = ddt_core::web::statics::resolve(&app.root.join(folder), &path[prefix.len()..]) {
                    if let Some(f) = ddt_core::web::statics::serve_file(&file, false, if_none_match.as_deref(), if_modified_since.as_deref()).await {
                        return Reply { status: f.status, content_type: f.content_type, headers: f.headers, body: f.body };
                    }
                }
            }
        }
    }

    let query = parse_pairs(&raw_query);
    let headers = req.headers().clone();

    if route_path.eq_ignore_ascii_case("/login") {
        if method == Method::GET {
            return Reply::html(login_page(collection_value(&query, "ReturnUrl").as_deref(), false));
        }
        if method == Method::POST {
            return login(app, peer, req).await;
        }
        return Reply::status(405).header("Allow", "GET, POST");
    }
    if route_path.eq_ignore_ascii_case("/logout") {
        if method != Method::GET {
            return Reply::status(405).header("Allow", "GET");
        }
        // SignOutAsync: the cookie is deleted.
        return Reply::redirect("/login")
            .header("Set-Cookie", &format!("{COOKIE}=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/; samesite=strict; httponly"))
            .header("Cache-Control", "no-cache,no-store")
            .header("Pragma", "no-cache")
            .header("Expires", "-1");
    }
    for prefix in METHOD_PREFIXES {
        if route_path.len() > prefix.len() && route_path[..prefix.len()].eq_ignore_ascii_case(prefix) && !route_path[prefix.len()..].contains('/') {
            if method != Method::POST {
                return Reply::status(405).header("Allow", "POST");
            }
            // The page methods are called by jQuery: 401 instead of the login page.
            let Some(renew) = authenticate(app, &headers) else { return Reply::status(401) };
            let name = route_path[prefix.len()..].to_string();
            let body = match axum::body::to_bytes(req.into_body(), 16 * 1024 * 1024).await {
                Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                Err(_) => return Reply::status(400),
            };
            let reply = match methods::call(app, &name, &body).await {
                Outcome::Ok(v) => Reply::content(200, "application/json; charset=utf-8", crate::json::serialize(&crate::json::obj(vec![("d", v)]))),
                Outcome::Error(status, message) => {
                    Reply::content(status, "application/json; charset=utf-8", crate::json::serialize(&crate::json::obj(vec![("Message", message.into())])))
                }
            };
            return with_renewal(reply, renew);
        }
    }
    if let Some((_, page)) = PAGES.iter().find(|(r, _)| r.eq_ignore_ascii_case(route_path)) {
        if method != Method::GET {
            return Reply::status(405).header("Allow", "GET");
        }
        let Some(renew) = authenticate(app, &headers) else {
            // OnRedirectToLogin: the login page, with the requested URL to come back to.
            let current = if raw_query.is_empty() { raw_path.clone() } else { format!("{raw_path}?{raw_query}") };
            let host = headers.get("host").and_then(|h| h.to_str().ok()).unwrap_or("localhost");
            return Reply::redirect(&format!("http://{host}/login?ReturnUrl={}", escape_data_string(&current)));
        };
        return with_renewal(render_page(app, page, &query).await, renew);
    }
    Reply::status(404)
}

fn with_renewal(reply: Reply, renew: Option<String>) -> Reply {
    match renew {
        Some(c) => reply.header("Set-Cookie", &c),
        None => reply,
    }
}

/// Program.cs:94 POST /login.
async fn login(app: &App, peer: SocketAddr, req: Request<Body>) -> Reply {
    let is_form = req
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|c| c.to_ascii_lowercase().starts_with("application/x-www-form-urlencoded"))
        .unwrap_or(false);
    if !is_form {
        // ReadFormAsync throws on another content type: 500.
        return Reply::status(500);
    }
    let body = match axum::body::to_bytes(req.into_body(), 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => return Reply::status(400),
    };
    let form = parse_pairs(&String::from_utf8_lossy(&body));
    let return_url = collection_value(&form, "ReturnUrl");
    if !check_password(collection_value(&form, "password").as_deref(), &app.password) {
        tracing::warn!("Failed login from {}", peer.ip());
        tokio::time::sleep(Duration::from_secs(1)).await;
        return Reply::html(login_page(return_url.as_deref(), true));
    }
    let target = if is_local_url(return_url.as_deref()) { return_url.unwrap() } else { "/Admin/sendMail5Item.aspx".into() };
    Reply::redirect(&target)
        .header("Set-Cookie", &sign_in_cookie(app))
        .header("Cache-Control", "no-cache,no-store")
        .header("Pragma", "no-cache")
        .header("Expires", "-1")
}

/// Program.cs:142 MapPage: the code-behind's output before the rendered page.
async fn render_page(app: &App, page: &str, query: &[(String, String)]) -> Reply {
    let mut labels = Labels::default();
    let ids = collection_value(query, "IDs");
    let keys = collection_value(query, "keys");
    let written = match page {
        "Admin/sendMail5Item.aspx" => {
            crate::pages::send_mail5_item(app, &mut labels);
            String::new()
        }
        "Admin/popup.aspx" => crate::pages::popup(app, ids.as_deref(), keys.as_deref(), &mut labels).await,
        "Admin/popupInfo.aspx" => crate::pages::popup_info(app, ids.as_deref(), keys.as_deref(), &mut labels).await,
        "Admin/customItem.aspx" => crate::pages::custom_item(app, ids.as_deref(), keys.as_deref(), &mut labels).await,
        _ => String::new(),
    };
    match WebFormsLite::new(&app.root).render(page, &labels) {
        Ok(html) => Reply::html(written + &html),
        Err(e) => {
            tracing::error!("{page}: {e}");
            Reply::status(500)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(escape_data_string("/Admin/popup.aspx?IDs=1&keys=a b"), "%2FAdmin%2Fpopup.aspx%3FIDs%3D1%26keys%3Da%20b");
        assert!(is_local_url(Some("/Admin/users.aspx")));
        assert!(!is_local_url(Some("//evil")));
        assert!(!is_local_url(Some("/\\evil")));
        assert!(!is_local_url(Some("http://x/")));
        assert!(check_password(Some("pw"), "pw"));
        assert!(!check_password(Some("pw"), ""));
        assert!(!check_password(None, "pw"));
        // RFC 4231 test case 2
        assert_eq!(hex(&hmac(b"Jefe", b"what do ya want for nothing?")), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }
}
