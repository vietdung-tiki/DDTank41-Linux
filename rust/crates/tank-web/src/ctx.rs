//! What a legacy handler sees of a request (HttpContext) and what it answers (HttpResponse).

use std::sync::Arc;

use bytes::Bytes;
use http::{HeaderMap, Method, StatusCode};

use crate::app::App;
use crate::session::Session;

pub struct Ctx {
    pub app: Arc<App>,
    pub method: Method,
    /// Request path as sent, e.g. /Request/Login.ashx.
    pub path: String,
    /// Query string without "?" (empty when none).
    pub raw_query: String,
    pub query: Vec<(String, String)>,
    pub form: Vec<(String, String)>,
    pub cookies: Vec<(String, String)>,
    pub headers: HeaderMap,
    /// Client address (Request.UserHostAddress).
    pub remote_ip: String,
    pub body: Bytes,
    pub session: Session,
}

fn find<'a>(list: &'a [(String, String)], name: &str) -> Option<&'a str> {
    list.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
}

impl Ctx {
    /// `context.Request["name"]`: query string, then form, then cookies (null when missing).
    pub fn req(&self, name: &str) -> Option<&str> {
        find(&self.query, name).or_else(|| find(&self.form, name)).or_else(|| find(&self.cookies, name))
    }

    /// `context.Request.QueryString["name"]`.
    pub fn query(&self, name: &str) -> Option<&str> {
        find(&self.query, name)
    }

    /// `context.Request.Form["name"]`.
    pub fn form(&self, name: &str) -> Option<&str> {
        find(&self.form, name)
    }

    /// `int.Parse(context.Request[name])`: an error (HTTP 500, as the throwing C# code gave)
    /// when missing or not a number.
    pub fn req_i32(&self, name: &str) -> anyhow::Result<i32> {
        let v = self.req(name).ok_or_else(|| anyhow::anyhow!("missing parameter {name}"))?;
        parse_net_int(v).ok_or_else(|| anyhow::anyhow!("parameter {name} is not an int: {v:?}"))
    }

    /// `int.TryParse(context.Request[name], out x)` with a fallback.
    pub fn req_i32_or(&self, name: &str, default: i32) -> i32 {
        self.req(name).and_then(parse_net_int).unwrap_or(default)
    }

    /// `bool.Parse(context.Request[name])`.
    pub fn req_bool(&self, name: &str) -> anyhow::Result<bool> {
        let v = self.req(name).ok_or_else(|| anyhow::anyhow!("missing parameter {name}"))?;
        parse_net_bool(v).ok_or_else(|| anyhow::anyhow!("parameter {name} is not a bool: {v:?}"))
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// Request.Url.Host.
    pub fn host(&self) -> String {
        self.header("host").map(|h| h.split(':').next().unwrap_or(h).to_string()).unwrap_or_default()
    }

    /// `csFunction.ValidAdminIP(context.Request.UserHostAddress)`.
    pub fn admin_ip_ok(&self) -> bool {
        crate::legacy::valid_admin_ip(&self.app, &self.remote_ip)
    }
}

/// int.Parse: optional surrounding whitespace and sign.
pub fn parse_net_int(v: &str) -> Option<i32> {
    v.trim().parse::<i32>().ok()
}

pub fn parse_net_bool(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// A handler's answer.
#[derive(Debug, Clone)]
pub struct Resp {
    pub status: StatusCode,
    pub content_type: Option<String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Resp {
    /// `context.Response.Write(text)` with the default Content-Type the legacy host sends (text/html).
    pub fn text(s: impl Into<String>) -> Self {
        Resp { status: StatusCode::OK, content_type: Some("text/html".into()), headers: Vec::new(), body: s.into().into_bytes() }
    }

    /// Text with an explicit Content-Type (`context.Response.ContentType = ...`).
    pub fn typed(content_type: &str, s: impl Into<String>) -> Self {
        Resp { status: StatusCode::OK, content_type: Some(content_type.into()), headers: Vec::new(), body: s.into().into_bytes() }
    }

    pub fn bytes(content_type: &str, body: Vec<u8>) -> Self {
        Resp { status: StatusCode::OK, content_type: Some(content_type.into()), headers: Vec::new(), body }
    }

    /// `context.Response.Redirect(url, false)`.
    pub fn redirect(url: &str) -> Self {
        Resp {
            status: StatusCode::FOUND,
            content_type: Some("text/html".into()),
            headers: vec![("Location".into(), url.into())],
            body: Vec::new(),
        }
    }

    pub fn status(code: u16) -> Self {
        Resp {
            status: StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            content_type: Some("text/html".into()),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

pub type HandlerResult = anyhow::Result<Resp>;
