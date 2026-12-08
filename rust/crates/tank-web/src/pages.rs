//! The host's own pages: /flash/config.xml, and the WebForms pages of the login flow
//! (Tank.Web/LegacyPages: CreateLogin.aspx, LoginGame.aspx, playgame.aspx).

use crate::app::App;
use crate::ctx::{Ctx, HandlerResult, Resp};
use crate::legacy::{self, html_encode, url_decode, url_encode};
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/CreateLogin.aspx", crate::h!(create_login_page));
    r.add("/LoginGame.aspx", crate::h!(login_game_page));
    r.add("/playgame.aspx", crate::h!(play_game_page));
}

/// config.xml hardcodes http://127.0.0.1/ for every site and the official CDN for SITE: point
/// them at this host, and append the content hashes of the /flash files.
pub async fn config_xml(app: &App) -> Resp {
    let path = app.web.flash_root.join("config.xml");
    let mut xml = match tokio::fs::read(&path).await {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(_) => return Resp::status(404),
    };
    // File.ReadAllTextAsync drops a UTF-8 BOM.
    if let Some(s) = xml.strip_prefix('\u{feff}') {
        xml = s.to_string();
    }
    let base = &app.web.public_base_url;
    xml = xml.replace("http://127.0.0.1/", &format!("{base}/"));
    let re = regex::Regex::new("<SITE value=\"[^\"]*\"").unwrap();
    xml = re.replace_all(&xml, format!("<SITE value=\"{base}/resource/\"").as_str()).into_owned();
    if let Some(end) = xml.find("</config>") {
        // the templates loaded at login too (?h= on /Request/*.xml), so the Android app keeps them
        let hashes = app.assets.config_element() + &app.request_hashes.top_xml_element("REQUEST_HASHES");
        xml.insert_str(end, &hashes);
    }
    Resp::typed("text/xml; charset=utf-8", xml).header("Cache-Control", "no-cache")
}

/// BaseInterface.UnEncryptLogin: "name|password|time|md5(name+password+time+key)".
pub fn unencrypt_login(app: &App, content: &str, result: &mut i32, site: &str) -> Vec<String> {
    let mut key = String::new();
    if !site.is_empty() {
        key = app.setting(&format!("LoginKey_{site}")).unwrap_or("").to_string();
    }
    if key.is_empty() {
        key = app.setting("LoginKey").unwrap_or("").to_string();
    }
    if key.is_empty() {
        *result = 4;
        return Vec::new();
    }
    let parts: Vec<String> = content.split('|').map(str::to_string).collect();
    if parts.len() > 3 {
        if ddt_core::md5_hex(&format!("{}{}{}{}", parts[0], parts[1], parts[2], key)) == parts[3].to_lowercase() {
            return parts;
        }
        *result = 5;
    } else {
        *result = 2;
    }
    Vec::new()
}

/// CreateLogin.aspx: registers the one-time game password of an account. 0 on success.
pub fn create_login(app: &App, content: &str, site: &str) -> i32 {
    let mut result = 1;
    let site = site.to_lowercase();
    let parts = unencrypt_login(app, content, &mut result, &site);
    if parts.len() > 3 {
        let name = parts[0].trim().to_lowercase();
        let password = parts[1].trim().to_lowercase();
        if !name.is_empty() && !password.is_empty() {
            let name = legacy::name_by_site(app, &name, &site);
            app.players.add(&name, &password);
            result = 0;
        } else {
            result = -91010;
        }
    }
    result
}

async fn create_login_page(ctx: &mut Ctx) -> HandlerResult {
    let content = url_decode(ctx.req("content").unwrap_or(""));
    let site = ctx.req("site").map(url_decode).unwrap_or_default();
    Ok(Resp::text(create_login(&ctx.app, &content, &site).to_string()))
}

/// LoginGame.aspx: after checkuser.ashx stored the account in the session, creates a one-time
/// game key, registers it (CreateLogin) and writes the playgame.aspx URL.
async fn login_game_page(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let login_on = app.setting("LoginOnUrl").unwrap_or("").to_string();
    let username = ctx.session.get("username");
    let password = ctx.session.get("password");
    let (username, password) = match (username, password) {
        (Some(u), Some(p)) if !u.is_empty() && app.loading.login(&u, &p) => (u, p),
        _ => return Ok(Resp::redirect(&login_on)),
    };
    let _ = password;
    let name = username;
    let password = uuid::Uuid::new_v4().to_string();
    let time = legacy::convert_date_time_int(legacy::now()).to_string();
    let key = app.setting("LoginKey").unwrap_or("").to_string();
    let v = ddt_core::md5_hex(&format!("{name}{password}{time}{key}"));
    let content = format!("{name}|{password}|{time}|{v}");
    // The C# page fetched LoginUrl (this site's /Request/CreateLogin.aspx) over HTTP; same thing.
    let login_url = app.setting("LoginUrl").unwrap_or("");
    let result = if login_url.to_ascii_lowercase().contains("/request/createlogin.aspx") {
        create_login(&app, &content, "").to_string()
    } else {
        legacy::request_content(&app, &format!("{login_url}?content={}", url_encode(&content))).await?
    };
    if result == "0" {
        let flash_url = app.setting("FlashUrl").unwrap_or("");
        Ok(Resp::text(format!("{flash_url}?user={}&key={}", url_encode(&name), url_encode(&password.to_uppercase()))))
    } else {
        Ok(Resp::text(result))
    }
}

/// Volume slider for the whole game (Ruffle ignores the client's own music volume).
const RUFFLE_VOLUME_CONTROL: &str = concat!(
    "<label style=\"margin-right:14px;white-space:nowrap\">Sound <input id=\"ddtVolume\" type=\"range\" min=\"0\" max=\"100\" style=\"vertical-align:middle\"> <span id=\"ddtVolumeText\"></span></label>",
    "<script>(function () {",
    "var input = document.getElementById('ddtVolume'), text = document.getElementById('ddtVolumeText'), value = 100;",
    "try { var saved = localStorage.getItem('ddtVolume'); if (saved !== null) value = +saved; } catch (e) {}",
    "function apply() { text.textContent = value + '%'; document.querySelectorAll('ruffle-object, ruffle-embed, ruffle-player').forEach(function (p) { try { p.volume = value / 100; } catch (e) {} }); }",
    "input.value = value; input.addEventListener('input', function () { value = +input.value; try { localStorage.setItem('ddtVolume', value); } catch (e) {} apply(); });",
    "apply(); setInterval(apply, 2000);",
    "})();</script>"
);

/// playgame.aspx: renders the original markup, plus Ruffle and the standalone-player URL.
async fn play_game_page(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let login_on = app.setting("LoginOnUrl").unwrap_or("").to_string();
    let username = ctx.session.get("username");
    let session_password = ctx.session.get("password");
    let user = ctx.req("user").map(url_decode);
    let key = ctx.req("key").map(url_decode);
    let ok = match (&username, &session_password) {
        (Some(u), Some(p)) if !u.is_empty() => app.loading.login(user.as_deref().unwrap_or(""), p),
        _ => false,
    };
    if !ok {
        if let Some(u) = username.filter(|u| !u.is_empty()) {
            app.loading.remove(&u);
        }
        return Ok(Resp::redirect(&login_on));
    }
    let (user, key) = match (user, key) {
        (Some(u), Some(k)) if !u.is_empty() && !k.is_empty() => (u, k),
        _ => return Ok(Resp::redirect(&login_on)),
    };
    let editby = ctx.req("editby").map(url_decode).unwrap_or_default();
    let content = format!("user={}&key={}", url_encode(&user), url_encode(&key));
    let auto_param = format!("editby={}", url_encode(&editby));
    let flash = app.setting("FlashSite").unwrap_or("").to_string();
    let config = app.setting("FlashConfig").unwrap_or("").to_string();
    let swf_url = format!("{flash}Loading.swf?{content}&config={config}");
    let template = tokio::fs::read(app.web.site_root.join("playgame.aspx")).await?;
    let template = String::from_utf8_lossy(&template).trim_start_matches('\u{feff}').to_string();
    let directive = regex::Regex::new(r"<%@[^%]*%>\s*").unwrap();
    let template = directive.replace_all(&template, "").into_owned();
    let mut html = template
        .replace("<%=Flash %>", &html_encode(&flash))
        .replace("<%=Content %>", &html_encode(&content))
        .replace("<%=Config %>", &html_encode(&config))
        .replace("<%=AutoParam %>", &html_encode(&auto_param))
        .replace(" runat=\"server\"", "");
    let mut extra = format!(
        "<div style=\"position:fixed;left:0;right:0;bottom:0;padding:6px 10px;background:#000c;color:#ddd;font:12px sans-serif;word-break:break-all\">{}Standalone Flash Player: <code style=\"user-select:all\">{}</code>{}</div>",
        if app.web.ruffle { RUFFLE_VOLUME_CONTROL } else { "" },
        html_encode(&swf_url),
        if app.web.ruffle { " &middot; running in Ruffle (Flash emulator)" } else { "" }
    );
    if app.web.ruffle {
        extra = format!(
            "<script>window.RufflePlayer = window.RufflePlayer || {{}}; window.RufflePlayer.config = {{ allowScriptAccess: true, autoplay: \"on\", unmuteOverlay: \"hidden\", logLevel: \"info\", deviceFontRenderer: \"canvas\", socketProxy: {} }};</script><script src=\"{}\"></script>{extra}",
            crate::socket::ruffle_config(&app),
            html_encode(&app.web.ruffle_url)
        );
    }
    html = html.replace("</body>", &format!("{extra}</body>"));
    Ok(Resp::text(html))
}
