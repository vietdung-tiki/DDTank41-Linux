//! Client for Center.Service's ICenterService (CenterServiceClient in the C# code). The C# code uses
//! the net.tcp endpoint; Center also exposes the same contract as SOAP 1.1 over HTTP
//! (BasicHttpBinding, http://host:CenterServiceHttpPort/CenterService/), which is what this calls.
//! The address comes from "CenterServiceHttpAddress", or is derived from CenterServiceAddress
//! (net.tcp://host:TCP/) and CenterServiceHttpPort / TCP port + 1.

use anyhow::{anyhow, Result};
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::AppSettings;

const NS: &str = "http://tempuri.org/";

pub fn endpoint(settings: &AppSettings) -> String {
    if let Some(a) = settings.raw("CenterServiceHttpAddress").filter(|a| !a.is_empty()) {
        return a.to_string();
    }
    let tcp = settings.get("CenterServiceAddress", "net.tcp://127.0.0.1:2009/");
    if tcp.starts_with("http://") || tcp.starts_with("https://") {
        return tcp;
    }
    let rest = tcp.trim_start_matches("net.tcp://");
    let hostport = rest.split('/').next().unwrap_or("127.0.0.1:2009");
    let (host, port) = hostport.rsplit_once(':').unwrap_or((hostport, "2009"));
    let http_port = settings
        .raw("CenterServiceHttpPort")
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or_else(|| port.parse::<u16>().map(|p| p + 1).unwrap_or(2008));
    format!("http://{host}:{http_port}/CenterService/")
}

/// A SOAP argument.
pub enum Arg<'a> {
    Int(&'a str, i64),
    Bool(&'a str, bool),
    Str(&'a str, &'a str),
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Calls an operation and returns the response body's XML.
pub async fn call(http: &reqwest::Client, settings: &AppSettings, op: &str, args: &[Arg<'_>]) -> Result<String> {
    let mut body = String::new();
    for a in args {
        match a {
            Arg::Int(n, v) => body.push_str(&format!("<{n}>{v}</{n}>")),
            Arg::Bool(n, v) => body.push_str(&format!("<{n}>{v}</{n}>")),
            Arg::Str(n, v) => body.push_str(&format!("<{n}>{}</{n}>", esc(v))),
        }
    }
    let envelope = format!(
        "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body><{op} xmlns=\"{NS}\">{body}</{op}></s:Body></s:Envelope>"
    );
    let resp = http
        .post(endpoint(settings))
        .header("Content-Type", "text/xml; charset=utf-8")
        .header("SOAPAction", format!("\"{NS}ICenterService/{op}\""))
        .body(envelope)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await?;
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(anyhow!("center {op}: HTTP {status}: {}", text.chars().take(300).collect::<String>()));
    }
    Ok(text)
}

/// Text of every element with this local name, in document order.
pub fn texts(xml: &str, local: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut r = Reader::from_str(xml);
    let mut inside = false;
    let mut cur = String::new();
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref() == local.as_bytes() => {
                inside = true;
                cur.clear();
            }
            Ok(Event::Text(t)) if inside => cur.push_str(&t.unescape().unwrap_or_default()),
            Ok(Event::End(e)) if inside && e.local_name().as_ref() == local.as_bytes() => {
                inside = false;
                out.push(std::mem::take(&mut cur));
            }
            Ok(Event::Empty(e)) if e.local_name().as_ref() == local.as_bytes() => out.push(String::new()),
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

fn result_text(xml: &str, op: &str) -> Option<String> {
    texts(xml, &format!("{op}Result")).into_iter().next()
}

pub async fn call_bool(http: &reqwest::Client, settings: &AppSettings, op: &str, args: &[Arg<'_>]) -> Result<bool> {
    let xml = call(http, settings, op, args).await?;
    Ok(result_text(&xml, op).map(|t| t == "true").unwrap_or(false))
}

pub async fn call_int(http: &reqwest::Client, settings: &AppSettings, op: &str, args: &[Arg<'_>]) -> Result<i32> {
    let xml = call(http, settings, op, args).await?;
    Ok(result_text(&xml, op).and_then(|t| t.parse().ok()).unwrap_or(0))
}

#[derive(Debug, Clone, Default)]
pub struct ServerData {
    pub id: i32,
    pub ip: String,
    pub lowest_level: i32,
    pub must_level: i32,
    pub name: String,
    pub online: i32,
    pub port: i32,
    pub state: i32,
}

/// ICenterService.GetServerList.
pub async fn get_server_list(http: &reqwest::Client, settings: &AppSettings) -> Result<Vec<ServerData>> {
    let xml = call(http, settings, "GetServerList", &[]).await?;
    let mut out = Vec::new();
    let mut r = Reader::from_str(&xml);
    let mut cur: Option<ServerData> = None;
    let mut field = String::new();
    loop {
        match r.read_event()? {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if name == "ServerData" {
                    cur = Some(ServerData::default());
                } else {
                    field = name;
                }
            }
            Event::Text(t) => {
                if let Some(s) = cur.as_mut() {
                    let v = t.unescape().unwrap_or_default().into_owned();
                    let n = || v.parse::<i32>().unwrap_or(0);
                    match field.as_str() {
                        "Id" => s.id = n(),
                        "Ip" => s.ip = v.clone(),
                        "LowestLevel" => s.lowest_level = n(),
                        "MustLevel" => s.must_level = n(),
                        "Name" => s.name = v.clone(),
                        "Online" => s.online = n(),
                        "Port" => s.port = n(),
                        "State" => s.state = n(),
                        _ => {}
                    }
                }
            }
            Event::End(e) => {
                if e.local_name().as_ref() == b"ServerData" {
                    if let Some(s) = cur.take() {
                        out.push(s);
                    }
                }
                field.clear();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out)
}

/// ICenterService.ValidateLoginAndGetID(name, password, zoneId, ref userID, ref isFirst).
pub async fn validate_login_and_get_id(http: &reqwest::Client, settings: &AppSettings, name: &str, password: &str, zone_id: i32) -> Result<Option<(i32, bool)>> {
    let xml = call(
        http,
        settings,
        "ValidateLoginAndGetID",
        &[Arg::Str("name", name), Arg::Str("password", password), Arg::Int("zoneId", zone_id as i64), Arg::Int("userID", 0), Arg::Bool("isFirst", false)],
    )
    .await?;
    let ok = result_text(&xml, "ValidateLoginAndGetID").map(|t| t == "true").unwrap_or(false);
    if !ok {
        return Ok(None);
    }
    let id = texts(&xml, "userID").into_iter().next().and_then(|t| t.parse().ok()).unwrap_or(0);
    let first = texts(&xml, "isFirst").into_iter().next().map(|t| t == "true").unwrap_or(false);
    Ok(Some((id, first)))
}

/// ICenterService.CreatePlayer(id, name, password, isFirst).
pub async fn create_player(http: &reqwest::Client, settings: &AppSettings, id: i32, name: &str, password: &str, is_first: bool) -> Result<bool> {
    call_bool(
        http,
        settings,
        "CreatePlayer",
        &[Arg::Int("id", id as i64), Arg::Str("name", name), Arg::Str("password", password), Arg::Bool("isFirst", is_first)],
    )
    .await
}

/// ICenterService.ActivePlayer(isActive).
pub async fn active_player(http: &reqwest::Client, settings: &AppSettings, is_active: bool) -> Result<bool> {
    call_bool(http, settings, "ActivePlayer", &[Arg::Bool("isActive", is_active)]).await
}

/// ICenterService.Reload(type) (Bussiness/CenterService/CenterServiceClient.cs:121): `type` is an
/// eReloadType name, e.g. "gameproperties".
pub async fn reload(http: &reqwest::Client, settings: &AppSettings, type_: &str) -> Result<bool> {
    call_bool(http, settings, "Reload", &[Arg::Str("type", type_)]).await
}

/// ICenterService.MailNotice(playerID).
pub async fn mail_notice(http: &reqwest::Client, settings: &AppSettings, player_id: i32) -> Result<bool> {
    call_bool(http, settings, "MailNotice", &[Arg::Int("playerID", player_id as i64)]).await
}
