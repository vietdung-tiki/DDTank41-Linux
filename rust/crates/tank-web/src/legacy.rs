//! Shared helpers of the legacy C# code (Tank.Request csFunction / StaticFunction, Bussiness
//! LanguageMgr / BaseInterface, PlayerManager / LoadingManager).

use std::collections::HashMap;
use std::path::Path;
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDateTime};
use ddt_core::El;
use parking_lot::Mutex;

use crate::app::App;

/// csFunction.ValidAdminIP: allowed when AdminIP is empty or lists the address ("a|b|c").
pub fn valid_admin_ip(app: &App, ip: &str) -> bool {
    match app.setting("AdminIP") {
        None => true,
        Some(ips) if ips.is_empty() => true,
        Some(ips) => ips.split('|').any(|x| x == ip),
    }
}

/// csFunction.CreateCompressXml: writes `<file>.xml` into the Tank.Request folder, zlib-compressed
/// or as UTF-8 text (no BOM), and returns "Build:<file>.xml,Success!" (or ",Fail!").
pub fn create_compress_xml(app: &App, result: &El, file: &str, compress: bool) -> String {
    create_compress_xml_in(app.request_path(), result, file, compress)
}

pub fn create_compress_xml_in(dir: &Path, result: &El, file: &str, compress: bool) -> String {
    let file = format!("{file}.xml");
    let text = result.to_xml();
    let data = if compress { ddt_core::zlib::compress(text.as_bytes()) } else { text.into_bytes() };
    match std::fs::write(dir.join(&file), data) {
        Ok(()) => format!("Build:{file},Success!"),
        Err(e) => {
            tracing::error!("CreateCompressXml {file} is fail! {e}");
            format!("Build:{file},Fail!")
        }
    }
}

/// csFunction.ConvertSql: the original's SQL-injection filter, applied to user text before it is
/// passed to procedures (kept so the same input gives the same result).
pub fn convert_sql(input: &str) -> String {
    let mut s = input.trim().to_lowercase();
    s = s.replace('\'', "''");
    s = s.replace(";--", "");
    s = s.replace('=', "");
    s = s.replace(" or", "");
    s = s.replace(" or ", "");
    s = s.replace(" and", "");
    s = s.replace("and ", "");
    if !sql_char(&s) {
        s = String::new();
    }
    s
}

const SQL_WORDS: &[&str] = &[
    ";", "and", "1=1", "exec", "insert", "select", "delete", "update", "like", "count", "chr", "mid", "master", "or", "truncate",
    "char", "declare", "join",
];

pub fn sql_char(v: &str) -> bool {
    if v.trim().is_empty() {
        return true;
    }
    !SQL_WORDS.iter().any(|a| v.contains(&format!("{a} ")) || v.contains(&format!(" {a}")))
}

/// Bussiness.LanguageMgr: "id:text" lines of the language file (LanguagePath under Tank.Request).
#[derive(Default)]
pub struct Language {
    sentences: HashMap<String, String>,
}

impl Language {
    pub fn load(path: &Path) -> Self {
        let mut sentences = HashMap::new();
        match std::fs::read_to_string(path) {
            Ok(text) => {
                for line in text.trim_start_matches('\u{feff}').lines() {
                    let line = line.trim_end_matches('\r');
                    if line.starts_with('#') {
                        continue;
                    }
                    if let Some(i) = line.find(':') {
                        sentences.insert(line[..i].to_string(), line[i + 1..].replace('\t', ""));
                    }
                }
            }
            Err(e) => tracing::error!("Language file : {} not found ! {e}", path.display()),
        }
        Language { sentences }
    }

    /// LanguageMgr.GetTranslation(id, args): string.Format with {0}, {1}...; the id itself when unknown.
    pub fn t(&self, id: &str, args: &[&dyn std::fmt::Display]) -> String {
        match self.sentences.get(id) {
            Some(s) => net_format(s, args),
            None => id.to_string(),
        }
    }
}

/// string.Format for "{0}" / "{1}" placeholders ("{{" and "}}" escape braces). Format specifiers
/// ("{0:D2}") are not supported and leave the placeholder's value unformatted.
pub fn net_format(fmt: &str, args: &[&dyn std::fmt::Display]) -> String {
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let mut spec = String::new();
                for d in chars.by_ref() {
                    if d == '}' {
                        break;
                    }
                    spec.push(d);
                }
                let index = spec.split([':', ',']).next().unwrap_or("").trim();
                match index.parse::<usize>().ok().and_then(|i| args.get(i)) {
                    Some(a) => out.push_str(&a.to_string()),
                    None => {
                        // .NET throws FormatException; LanguageMgr then logs and keeps the raw text.
                        return fmt.to_string();
                    }
                }
            }
            _ => out.push(c),
        }
    }
    out
}

struct LoginEntry {
    pass: String,
    date: Instant,
    count: i32,
    is_admin: bool,
}

/// PlayerManager / LoadingManager: name -> (password, time), entries expire after
/// LoginSessionTimeOut minutes.
pub struct LoginTable {
    timeout: Duration,
    players: Mutex<HashMap<String, LoginEntry>>,
}

impl LoginTable {
    pub fn new(timeout_minutes: i64) -> Self {
        LoginTable { timeout: Duration::from_secs(timeout_minutes.max(0) as u64 * 60), players: Mutex::new(HashMap::new()) }
    }

    fn expired(&self, e: &LoginEntry) -> bool {
        e.date.elapsed() > self.timeout
    }

    pub fn add(&self, name: &str, pass: &str) {
        self.add_admin(name, pass, false);
    }

    pub fn add_admin(&self, name: &str, pass: &str, is_admin: bool) {
        let mut p = self.players.lock();
        let e = p.entry(name.to_string()).or_insert(LoginEntry { pass: String::new(), date: Instant::now(), count: 0, is_admin });
        e.pass = pass.to_string();
        e.date = Instant::now();
        e.count = 0;
        e.is_admin = is_admin;
    }

    pub fn login(&self, name: &str, pass: &str) -> bool {
        let p = self.players.lock();
        matches!(p.get(name), Some(e) if e.pass == pass && !self.expired(e))
    }

    pub fn update(&self, name: &str, pass: &str) -> bool {
        let mut p = self.players.lock();
        match p.get_mut(name) {
            Some(e) => {
                e.pass = pass.to_string();
                e.count += 1;
                true
            }
            None => false,
        }
    }

    pub fn remove(&self, name: &str) -> bool {
        self.players.lock().remove(name).is_some()
    }

    pub fn is_first(&self, name: &str) -> bool {
        self.players.lock().get(name).map(|e| e.count == 0).unwrap_or(false)
    }

    pub fn is_admin(&self, name: &str) -> bool {
        self.players.lock().get(name).map(|e| e.is_admin).unwrap_or(false)
    }

    pub fn sweep(&self) {
        let timeout = self.timeout;
        self.players.lock().retain(|_, e| e.date.elapsed() <= timeout);
    }
}

/// BaseInterface.GetNameBySite.
pub fn name_by_site(app: &App, user: &str, site: &str) -> String {
    if !site.is_empty() && app.setting(&format!("LoginKey_{site}")).map(|k| !k.is_empty()).unwrap_or(false) {
        format!("{site}_{user}")
    } else {
        user.to_string()
    }
}

/// BaseInterface.ConvertDateTimeInt: seconds since 1970-01-01 local time.
pub fn convert_date_time_int(t: NaiveDateTime) -> i64 {
    let epoch = chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    // .NET's TimeZone.ToLocalTime treats 1970-01-01 (Unspecified) as UTC and shifts it to local.
    let offset = Local::now().offset().local_minus_utc() as i64;
    (t - epoch).num_seconds() - offset
}

pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// HttpUtility.UrlEncode: UTF-8, space as '+', unreserved set of .NET ( - _ . ! * ( ) and alnum).
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'*' | b'(' | b')' => out.push(*b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02x}", b)),
        }
    }
    out
}

/// HttpUtility.UrlDecode.
pub fn url_decode(s: &str) -> String {
    let s = s.replace('+', " ");
    percent_encoding::percent_decode_str(&s).decode_utf8_lossy().into_owned()
}

/// WebUtility.HtmlEncode.
pub fn html_encode(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// BaseInterface.RequestContent: GET a URL and return (up to 2560 bytes of) the body as text.
pub async fn request_content(app: &App, url: &str) -> anyhow::Result<String> {
    let body = app.http.get(url).header("Content-Type", "text/plain").send().await?.bytes().await?;
    let n = body.len().min(2560);
    Ok(String::from_utf8_lossy(&body[..n]).into_owned())
}
