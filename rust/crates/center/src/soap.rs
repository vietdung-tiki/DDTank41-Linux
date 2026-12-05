//! CenterService (ICenterService) over SOAP 1.1 / HTTP, as CoreWCF's BasicHttpBinding serves it at
//! http://host:CenterServiceHttpPort/CenterService/. Responses are byte-identical to CoreWCF's.
//! (The net.tcp endpoint is gone: the C# clients use this one, see CenterServiceClient.)

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::server::Center;

const NS: &str = "http://tempuri.org/";
const ACTION_PREFIX: &str = "http://tempuri.org/ICenterService/";

pub fn router(center: Arc<Center>) -> Router {
    Router::new().route("/CenterService/", post(handle).get(bad_request)).route("/CenterService", post(handle).get(bad_request)).with_state(center)
}

async fn bad_request() -> StatusCode {
    StatusCode::BAD_REQUEST
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn xml_response(status: StatusCode, body: String) -> Response {
    (status, [("Content-Type", "text/xml; charset=utf-8")], body).into_response()
}

fn envelope(inner: &str) -> String {
    format!("<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body>{inner}</s:Body></s:Envelope>")
}

fn reply(op: &str, result: &str, extra: &str) -> Response {
    xml_response(StatusCode::OK, envelope(&format!("<{op}Response xmlns=\"{NS}\"><{op}Result>{result}</{op}Result>{extra}</{op}Response>")))
}

fn action_not_supported(action: &str) -> Response {
    xml_response(
        StatusCode::INTERNAL_SERVER_ERROR,
        envelope(&format!(
            "<s:Fault><faultcode xmlns:a=\"http://schemas.microsoft.com/ws/2005/05/addressing/none\">a:ActionNotSupported</faultcode><faultstring>The message with Action '{}' cannot be processed at the receiver, due to a ContractFilter mismatch at the EndpointDispatcher. This may be because of either a contract mismatch (mismatched Actions between sender and receiver) or a binding/security mismatch between the sender and the receiver.  Check that sender and receiver have the same contract and the same binding (including security requirements, e.g. Message, Transport, None).</faultstring></s:Fault>",
            esc(action)
        )),
    )
}

/// The operation element's children: local name -> text (None for xsi:nil or a missing element).
fn parse_args(body: &str, op: &str) -> Option<HashMap<String, Option<String>>> {
    let mut r = Reader::from_str(body);
    let mut args = HashMap::new();
    let mut in_op = false;
    let mut depth = 0;
    let mut cur: Option<(String, bool)> = None;
    let mut text = String::new();
    let mut found = false;
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if in_op {
                    depth += 1;
                    if depth == 1 {
                        let nil = e.attributes().flatten().any(|a| a.key.local_name().as_ref() == b"nil" && a.value.as_ref() == b"true");
                        cur = Some((name, nil));
                        text.clear();
                    }
                } else if name == op {
                    in_op = true;
                    found = true;
                }
            }
            Ok(Event::Empty(e)) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if in_op && depth == 0 {
                    let nil = e.attributes().flatten().any(|a| a.key.local_name().as_ref() == b"nil" && a.value.as_ref() == b"true");
                    args.insert(name, if nil { None } else { Some(String::new()) });
                } else if !in_op && name == op {
                    found = true;
                }
            }
            Ok(Event::Text(t)) => {
                if cur.is_some() && depth == 1 {
                    text.push_str(&t.unescape().ok()?);
                }
            }
            Ok(Event::CData(t)) => {
                if cur.is_some() && depth == 1 {
                    text.push_str(&String::from_utf8_lossy(&t));
                }
            }
            Ok(Event::End(_)) => {
                if in_op {
                    if depth == 0 {
                        in_op = false;
                    } else {
                        if depth == 1 {
                            if let Some((name, nil)) = cur.take() {
                                args.insert(name, if nil { None } else { Some(std::mem::take(&mut text)) });
                            }
                        }
                        depth -= 1;
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return None,
            _ => {}
        }
    }
    found.then_some(args)
}

struct Args(HashMap<String, Option<String>>);

impl Args {
    fn str(&self, k: &str) -> Option<&str> {
        self.0.get(k).and_then(|v| v.as_deref())
    }
    /// DataContractSerializer: a missing int is 0; a bad one is a fault (treated the same here).
    fn int(&self, k: &str) -> i32 {
        self.str(k).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
    }
    fn bool(&self, k: &str) -> bool {
        matches!(self.str(k).map(str::trim), Some("true") | Some("1"))
    }
}

fn b(v: bool) -> &'static str {
    if v {
        "true"
    } else {
        "false"
    }
}

async fn handle(State(center): State<Arc<Center>>, headers: HeaderMap, body: Bytes) -> Response {
    let action = headers.get("SOAPAction").and_then(|v| v.to_str().ok()).unwrap_or("").trim().trim_matches('"').to_string();
    let Ok(body) = std::str::from_utf8(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let Some(op) = action.strip_prefix(ACTION_PREFIX).map(str::to_string) else {
        if body.trim_start().starts_with('<') {
            return action_not_supported(&action);
        }
        return StatusCode::BAD_REQUEST.into_response();
    };
    if !body.trim_start().starts_with('<') {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let Some(args) = parse_args(body, &op) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let a = Args(args);
    let c = &center;
    match op.as_str() {
        "AASGetState" => reply(&op, if c.aas.load(Ordering::Relaxed) { "1" } else { "0" }, ""),
        "AASUpdateState" => reply(&op, b(c.send_aas(a.bool("state"))), ""),
        "ActivePlayer" => {
            let active = a.bool("isActive");
            if active {
                c.state.lock().reg_count += 1;
            }
            reply(&op, b(active), "")
        }
        "CreatePlayer" => {
            c.create_player(a.int("id"), a.str("name").unwrap_or(""), a.str("password").unwrap_or(""), a.bool("isFirst"));
            reply(&op, "true", "")
        }
        "ChargeMoney" => reply(&op, b(c.charge_money(a.int("userID"), a.str("chargeID"))), ""),
        "ExperienceRateUpdate" => reply(&op, &c.rate_update(a.int("serverId")).to_string(), ""),
        "GetConfigState" => {
            let v = match a.int("type") {
                1 => c.aas.load(Ordering::Relaxed) as i32,
                2 => c.daily_award.load(Ordering::Relaxed) as i32,
                _ => 2,
            };
            reply(&op, &v.to_string(), "")
        }
        "GetServerList" => {
            let servers = c.state.lock().servers.clone();
            let attrs = "xmlns:a=\"http://schemas.datacontract.org/2004/07/Center.Server\" xmlns:i=\"http://www.w3.org/2001/XMLSchema-instance\"";
            let inner = if servers.is_empty() {
                format!("<GetServerListResult {attrs}/>")
            } else {
                let mut s = format!("<GetServerListResult {attrs}>");
                for v in servers {
                    s.push_str(&format!(
                        "<a:ServerData><a:Id>{}</a:Id><a:Ip>{}</a:Ip><a:LowestLevel>{}</a:LowestLevel><a:MustLevel>{}</a:MustLevel><a:Name>{}</a:Name><a:Online>{}</a:Online><a:Port>{}</a:Port><a:State>{}</a:State></a:ServerData>",
                        v.id, esc(&v.ip), v.lowest_level, v.must_level, esc(&v.name), v.online, v.port, v.state
                    ));
                }
                s.push_str("</GetServerListResult>");
                s
            };
            xml_response(StatusCode::OK, envelope(&format!("<GetServerListResponse xmlns=\"{NS}\">{inner}</GetServerListResponse>")))
        }
        "KitoffUser" => reply(&op, b(c.kitoff_user(a.int("playerID"), a.str("msg"))), ""),
        "MailNotice" => reply(&op, b(c.mail_notice(a.int("playerID"))), ""),
        "NoticeServerUpdate" => reply(&op, &c.notice_server_update(a.int("serverId"), a.int("type")).to_string(), ""),
        "Reload" => {
            let ok = match a.str("type") {
                Some(t) => c.send_reload(t).await,
                None => false,
            };
            reply(&op, b(ok), "")
        }
        "ReLoadServerList" => reply(&op, b(c.reload_server_list().await), ""),
        "SystemNotice" => {
            c.send_system_notice(a.str("msg").unwrap_or(""));
            reply(&op, "true", "")
        }
        "UpdateConfigState" => reply(&op, b(c.send_config_state_type(a.int("type"), a.bool("state"))), ""),
        "ValidateLoginAndGetID" => {
            let (ok, id, first) = match c.validate_login(a.str("name"), a.str("password")) {
                Some((id, first)) => (true, id, first),
                None => (false, a.int("userID"), a.bool("isFirst")),
            };
            reply(&op, b(ok), &format!("<userID>{id}</userID><isFirst>{}</isFirst>", b(first)))
        }
        _ => action_not_supported(&action),
    }
}
