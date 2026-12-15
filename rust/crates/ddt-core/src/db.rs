//! The game's stored procedures on MariaDB, called the way SqlDataProvider's Sql_DbObject calls
//! them: the C# code names parameters "@Name"; the translated procedures name them p_Name, and a
//! T-SQL RETURN value is an extra OUT parameter p_ReturnValue.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use chrono::{NaiveDate, NaiveDateTime};
use mysql_async::prelude::*;
use mysql_async::{Opts, OptsBuilder, Pool, Row, Value};
use parking_lot::Mutex;

/// The three databases, by the appSettings key holding their connection string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DbName {
    /// conString: Project_Player34 (players, items, guilds...).
    Player,
    /// crosszoneString: Project_Game34 (cross-server data, notices).
    Game,
    /// membershipDb: Db_Membership (accounts, passwords).
    Membership,
}

impl DbName {
    pub fn setting_key(self) -> &'static str {
        match self {
            DbName::Player => "conString",
            DbName::Game => "crosszoneString",
            DbName::Membership => "membershipDb",
        }
    }
}

/// A procedure argument (what the C# code put in a SqlParameter's Value).
#[derive(Debug, Clone)]
pub enum P {
    Null,
    Int(i64),
    Bool(bool),
    F64(f64),
    Str(String),
    Dt(NaiveDateTime),
    Bytes(Vec<u8>),
}

macro_rules! p_from_int {
    ($($t:ty),*) => {$( impl From<$t> for P { fn from(v: $t) -> P { P::Int(v as i64) } } )*};
}
p_from_int!(i8, i16, i32, i64, u8, u16, u32);
impl From<bool> for P {
    fn from(v: bool) -> P {
        P::Bool(v)
    }
}
impl From<f64> for P {
    fn from(v: f64) -> P {
        P::F64(v)
    }
}
impl From<f32> for P {
    fn from(v: f32) -> P {
        P::F64(v as f64)
    }
}
impl From<&str> for P {
    fn from(v: &str) -> P {
        P::Str(v.to_string())
    }
}
impl From<String> for P {
    fn from(v: String) -> P {
        P::Str(v)
    }
}
impl From<&String> for P {
    fn from(v: &String) -> P {
        P::Str(v.clone())
    }
}
impl From<NaiveDateTime> for P {
    fn from(v: NaiveDateTime) -> P {
        P::Dt(v)
    }
}
impl<T: Into<P>> From<Option<T>> for P {
    fn from(v: Option<T>) -> P {
        v.map(Into::into).unwrap_or(P::Null)
    }
}

#[derive(Debug, Clone)]
struct RoutineParam {
    name: String,
    mode: Mode,
    ty: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    In,
    Out,
    InOut,
}

/// Result sets of a call and its output parameters.
#[derive(Debug, Default)]
pub struct ProcResult {
    pub sets: Vec<Vec<R>>,
    /// Output parameters by their C# name without "@" (lower-cased), e.g. "result"; the T-SQL
    /// RETURN value is under "returnvalue".
    pub outs: HashMap<String, Value>,
}

impl ProcResult {
    /// First result set (empty when the procedure returned none).
    pub fn rows(&self) -> &[R] {
        self.sets.first().map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn into_rows(mut self) -> Vec<R> {
        if self.sets.is_empty() {
            Vec::new()
        } else {
            self.sets.swap_remove(0)
        }
    }

    pub fn out_i64(&self, name: &str) -> Option<i64> {
        self.outs.get(&name.trim_start_matches('@').to_ascii_lowercase()).and_then(value_i64)
    }

    pub fn out_i32(&self, name: &str) -> Option<i32> {
        self.out_i64(name).map(|v| v as i32)
    }

    pub fn out_str(&self, name: &str) -> Option<String> {
        self.outs.get(&name.trim_start_matches('@').to_ascii_lowercase()).and_then(value_string)
    }

    /// The T-SQL RETURN value (SqlParameter with Direction = ReturnValue).
    pub fn ret(&self) -> Option<i32> {
        self.out_i32("ReturnValue")
    }
}

pub struct Db {
    pools: HashMap<DbName, Pool>,
    signatures: Mutex<HashMap<String, Arc<Vec<RoutineParam>>>>,
}

/// Parses an ADO.NET connection string ("Server=...;Port=...;Database=...;User ID=...;Password=\"...\"").
pub fn parse_connection_string(cs: &str) -> Result<Opts> {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut rest = cs;
    while !rest.is_empty() {
        let (key, after) = match rest.split_once('=') {
            Some(x) => x,
            None => break,
        };
        let after = after.trim_start();
        let (value, next) = if let Some(q) = after.strip_prefix('"') {
            let end = q.find('"').ok_or_else(|| anyhow!("unterminated quote in connection string"))?;
            (q[..end].to_string(), q[end + 1..].trim_start_matches(';'))
        } else {
            match after.split_once(';') {
                Some((v, n)) => (v.to_string(), n),
                None => (after.to_string(), ""),
            }
        };
        map.insert(key.trim().to_ascii_lowercase(), value);
        rest = next;
    }
    let get = |k: &[&str]| k.iter().find_map(|k| map.get(*k).cloned());
    let builder = OptsBuilder::default()
        .ip_or_hostname(get(&["server", "host", "data source"]).unwrap_or_else(|| "127.0.0.1".into()))
        .tcp_port(get(&["port"]).and_then(|p| p.parse().ok()).unwrap_or(3306))
        .db_name(get(&["database", "initial catalog"]))
        .user(get(&["user id", "uid", "user", "username"]))
        .pass(get(&["password", "pwd"]))
        .prefer_socket(false);
    Ok(builder.into())
}

impl Db {
    /// Connects lazily: the pools open connections on first use.
    pub fn new(settings: &crate::AppSettings) -> Result<Self> {
        let mut pools = HashMap::new();
        for name in [DbName::Player, DbName::Game, DbName::Membership] {
            if let Some(cs) = settings.raw(name.setting_key()) {
                let opts = parse_connection_string(cs).with_context(|| name.setting_key())?;
                pools.insert(name, Pool::new(opts));
            }
        }
        Ok(Db { pools, signatures: Mutex::new(HashMap::new()) })
    }

    pub fn pool(&self, db: DbName) -> Result<&Pool> {
        self.pools.get(&db).ok_or_else(|| anyhow!("no connection string for {}", db.setting_key()))
    }

    async fn signature(&self, conn: &mut mysql_async::Conn, db: DbName, proc_: &str) -> Result<Arc<Vec<RoutineParam>>> {
        let key = format!("{db:?}.{}", proc_.to_ascii_lowercase());
        if let Some(s) = self.signatures.lock().get(&key) {
            return Ok(s.clone());
        }
        let rows: Vec<(String, String, String)> = conn
            .exec(
                "SELECT PARAMETER_NAME, PARAMETER_MODE, DTD_IDENTIFIER FROM information_schema.PARAMETERS \
                 WHERE SPECIFIC_SCHEMA = DATABASE() AND SPECIFIC_NAME = ? AND ROUTINE_TYPE = 'PROCEDURE' ORDER BY ORDINAL_POSITION",
                (proc_,),
            )
            .await?;
        let sig: Vec<RoutineParam> = rows
            .into_iter()
            .map(|(name, mode, ty)| RoutineParam {
                name,
                mode: match mode.as_str() {
                    "OUT" => Mode::Out,
                    "INOUT" => Mode::InOut,
                    _ => Mode::In,
                },
                ty: ty.to_ascii_lowercase(),
            })
            .collect();
        let sig = Arc::new(sig);
        self.signatures.lock().insert(key, sig.clone());
        Ok(sig)
    }

    /// Runs a stored procedure. `params` are (C# parameter name, value); "@" is optional.
    /// Parameters the procedure has but the caller does not pass get NULL, as in Sql_DbObject.
    pub async fn call(&self, db: DbName, procedure: &str, params: &[(&str, P)]) -> Result<ProcResult> {
        let procedure = procedure_name(procedure);
        let mut conn = self.pool(db)?.get_conn().await?;
        let sig = self.signature(&mut conn, db, &procedure).await?;
        let mut args: Vec<Value> = Vec::new();
        let mut placeholders: Vec<String> = Vec::new();
        let mut outs: Vec<(String, String)> = Vec::new(); // (c# name lower, session var)
        let mut pre: Vec<(String, Value)> = Vec::new();
        for (i, rp) in sig.iter().enumerate() {
            let csharp = rp.name.strip_prefix("p_").unwrap_or(&rp.name).to_ascii_lowercase();
            let given = params
                .iter()
                .find(|(n, _)| n.trim_start_matches('@').eq_ignore_ascii_case(&csharp))
                .map(|(_, v)| v.clone());
            match rp.mode {
                Mode::In => {
                    placeholders.push("?".into());
                    args.push(to_db(given.unwrap_or(P::Null), &rp.ty));
                }
                Mode::Out | Mode::InOut => {
                    let var = format!("@__o{i}");
                    if rp.mode == Mode::InOut {
                        pre.push((var.clone(), to_db(given.unwrap_or(P::Null), &rp.ty)));
                    } else {
                        pre.push((var.clone(), Value::NULL));
                    }
                    placeholders.push(var.clone());
                    outs.push((csharp, var));
                }
            }
        }
        for (var, v) in pre {
            conn.exec_drop(format!("SET {var} = ?"), vec![v]).await?;
        }
        let sql = format!("CALL `{}`({})", procedure, placeholders.join(", "));
        let mut result = ProcResult::default();
        {
            let mut qr = conn.exec_iter(sql, args).await.with_context(|| format!("procedure {procedure}"))?;
            while !qr.is_empty() {
                let cols = qr.columns().map(|c| c.iter().map(|c| c.name_str().to_ascii_lowercase()).collect::<Vec<_>>());
                let rows: Vec<Row> = qr.collect().await?;
                if let Some(cols) = cols {
                    if !cols.is_empty() {
                        let idx = Arc::new(Columns::new(cols));
                        result.sets.push(rows.into_iter().map(|r| R { row: r, cols: idx.clone() }).collect());
                    }
                }
            }
        }
        if !outs.is_empty() {
            let select = format!("SELECT {}", outs.iter().map(|(_, v)| v.as_str()).collect::<Vec<_>>().join(", "));
            let row: Option<Row> = conn.query_first(select).await?;
            if let Some(row) = row {
                let values = row.unwrap();
                for ((name, _), v) in outs.into_iter().zip(values) {
                    result.outs.insert(name, v);
                }
            }
        }
        Ok(result)
    }

    /// Plain SQL with positional `?` parameters, returning the first result set.
    pub async fn query(&self, db: DbName, sql: &str, params: Vec<P>) -> Result<Vec<R>> {
        let mut conn = self.pool(db)?.get_conn().await?;
        let args: Vec<Value> = params.into_iter().map(|p| to_db(p, "")).collect();
        let mut qr = conn.exec_iter(sql, args).await?;
        let cols = qr.columns().map(|c| c.iter().map(|c| c.name_str().to_ascii_lowercase()).collect::<Vec<_>>());
        let rows: Vec<Row> = qr.collect().await?;
        let idx = Arc::new(Columns::new(cols.unwrap_or_default()));
        Ok(rows.into_iter().map(|r| R { row: r, cols: idx.clone() }).collect())
    }

    /// Plain SQL statement; returns the affected row count.
    pub async fn execute(&self, db: DbName, sql: &str, params: Vec<P>) -> Result<u64> {
        let mut conn = self.pool(db)?.get_conn().await?;
        let args: Vec<Value> = params.into_iter().map(|p| to_db(p, "")).collect();
        conn.exec_drop(sql, args).await?;
        Ok(conn.affected_rows())
    }
}

/// "[SP_X]", "dbo.SP_X" or "[dbo].[SP_X]" -> "SP_X".
fn procedure_name(name: &str) -> String {
    let n = name.trim().replace(['[', ']'], "");
    match n.rfind('.') {
        Some(d) => n[d + 1..].to_string(),
        None => n,
    }
}

fn is_date_type(ty: &str) -> bool {
    ty.starts_with("datetime") || ty.starts_with("date") || ty.starts_with("timestamp")
}

fn is_number_type(ty: &str) -> bool {
    ["int", "tinyint", "smallint", "bigint", "decimal", "double", "float", "mediumint"].iter().any(|p| ty.starts_with(p))
}

/// Parses dates the way the C# code writes them as text: invariant "MM/dd/yyyy HH:mm:ss",
/// ISO forms, and "M/d/yyyy h:mm:ss tt".
pub fn parse_net_date(text: &str) -> Option<NaiveDateTime> {
    let t = text.trim();
    for f in [
        "%m/%d/%Y %H:%M:%S",
        "%m/%d/%Y %I:%M:%S %p",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y/%m/%d %H:%M:%S",
        "%m/%d/%Y %H:%M",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(d) = NaiveDateTime::parse_from_str(t, f) {
            return Some(d);
        }
    }
    for f in ["%m/%d/%Y", "%Y-%m-%d", "%Y/%m/%d"] {
        if let Ok(d) = NaiveDate::parse_from_str(t, f) {
            return d.and_hms_opt(0, 0, 0);
        }
    }
    None
}

/// SQL Server's implicit conversions that MariaDB rejects, as Sql_DbObject.ToDb does.
fn to_db(p: P, ty: &str) -> Value {
    match p {
        P::Null => Value::NULL,
        P::Int(v) => Value::Int(v),
        P::Bool(v) => Value::Int(v as i64),
        P::F64(v) => Value::Double(v),
        P::Bytes(b) => Value::Bytes(b),
        P::Dt(d) => dt_value(&d),
        P::Str(s) => {
            if is_date_type(ty) && !s.trim().is_empty() {
                if let Some(d) = parse_net_date(&s) {
                    return dt_value(&d);
                }
            }
            if s.trim().is_empty() {
                if is_date_type(ty) {
                    return dt_value(&crate::netfmt::dt_1900());
                }
                if is_number_type(ty) {
                    return Value::Int(0);
                }
            }
            Value::Bytes(s.into_bytes())
        }
    }
}

fn dt_value(d: &NaiveDateTime) -> Value {
    use chrono::{Datelike, Timelike};
    Value::Date(
        d.year() as u16,
        d.month() as u8,
        d.day() as u8,
        d.hour() as u8,
        d.minute() as u8,
        d.second() as u8,
        d.nanosecond() / 1000,
    )
}

pub fn value_i64(v: &Value) -> Option<i64> {
    match v {
        Value::NULL => None,
        Value::Int(i) => Some(*i),
        Value::UInt(u) => Some(*u as i64),
        Value::Float(f) => Some(*f as i64),
        Value::Double(f) => Some(*f as i64),
        Value::Bytes(b) => {
            if b.len() == 1 && !b[0].is_ascii_digit() && b[0] != b'-' {
                // BIT(1)
                return Some(b[0] as i64);
            }
            let s = std::str::from_utf8(b).ok()?.trim();
            s.parse::<i64>().ok().or_else(|| s.parse::<f64>().ok().map(|f| f as i64))
        }
        _ => None,
    }
}

pub fn value_f64(v: &Value) -> Option<f64> {
    match v {
        Value::NULL => None,
        Value::Int(i) => Some(*i as f64),
        Value::UInt(u) => Some(*u as f64),
        Value::Float(f) => Some(*f as f64),
        Value::Double(f) => Some(*f),
        Value::Bytes(b) => std::str::from_utf8(b).ok()?.trim().parse().ok(),
        _ => None,
    }
}

pub fn value_string(v: &Value) -> Option<String> {
    match v {
        Value::NULL => None,
        Value::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
        Value::Int(i) => Some(i.to_string()),
        Value::UInt(u) => Some(u.to_string()),
        Value::Float(f) => Some(crate::netfmt::f32_str(*f)),
        Value::Double(f) => Some(crate::netfmt::f64_str(*f)),
        Value::Date(..) => value_dt(v).map(|d| crate::netfmt::dt_str(&d)),
        Value::Time(..) => Some(v.as_sql(true).trim_matches('\'').to_string()),
    }
}

pub fn value_dt(v: &Value) -> Option<NaiveDateTime> {
    match v {
        Value::Date(y, mo, d, h, mi, s, us) => {
            NaiveDate::from_ymd_opt(*y as i32, *mo as u32, *d as u32)?.and_hms_micro_opt(*h as u32, *mi as u32, *s as u32, *us)
        }
        Value::Bytes(b) => parse_net_date(std::str::from_utf8(b).ok()?),
        _ => None,
    }
}

#[derive(Debug)]
pub struct Columns {
    names: Vec<String>,
    index: HashMap<String, usize>,
}

impl Columns {
    fn new(names: Vec<String>) -> Self {
        let mut index = HashMap::new();
        for (i, n) in names.iter().enumerate() {
            index.entry(n.clone()).or_insert(i);
        }
        Columns { names, index }
    }
}

/// A result row read by column name (case-insensitive), like `reader["Name"]`.
/// Missing columns and NULLs read as the type's default, matching how the C# readers behave
/// for the columns they actually use (they would throw instead; a missing column is a bug to
/// fix in the handler, so it is logged).
#[derive(Debug, Clone)]
pub struct R {
    row: Row,
    cols: Arc<Columns>,
}

impl R {
    pub fn value(&self, name: &str) -> Option<&Value> {
        let i = *self.cols.index.get(&name.to_ascii_lowercase()).or_else(|| {
            tracing::warn!("column {name} not in result ({:?})", self.cols.names);
            None
        })?;
        self.row.as_ref(i)
    }

    pub fn has(&self, name: &str) -> bool {
        self.cols.index.contains_key(&name.to_ascii_lowercase())
    }

    pub fn is_null(&self, name: &str) -> bool {
        matches!(self.value(name), None | Some(Value::NULL))
    }

    pub fn i64(&self, name: &str) -> i64 {
        self.value(name).and_then(value_i64).unwrap_or(0)
    }

    pub fn i32(&self, name: &str) -> i32 {
        self.i64(name) as i32
    }

    pub fn bool(&self, name: &str) -> bool {
        self.i64(name) != 0
    }

    pub fn f64(&self, name: &str) -> f64 {
        self.value(name).and_then(value_f64).unwrap_or(0.0)
    }

    pub fn f32(&self, name: &str) -> f32 {
        self.f64(name) as f32
    }

    /// `reader["X"].ToString()` for text; NULL reads as "".
    pub fn str(&self, name: &str) -> String {
        self.value(name).and_then(value_string).unwrap_or_default()
    }

    pub fn opt_str(&self, name: &str) -> Option<String> {
        self.value(name).and_then(value_string)
    }

    /// A datetime column; NULL reads as DateTime.MinValue (0001-01-01).
    pub fn dt(&self, name: &str) -> NaiveDateTime {
        self.value(name).and_then(value_dt).unwrap_or_else(crate::netfmt::dt_min)
    }

    pub fn opt_dt(&self, name: &str) -> Option<NaiveDateTime> {
        self.value(name).and_then(value_dt)
    }

    /// A binary column's bytes; NULL (or a non-binary value) reads as empty.
    pub fn bytes(&self, name: &str) -> Vec<u8> {
        match self.value(name) {
            Some(Value::Bytes(b)) => b.clone(),
            _ => Vec::new(),
        }
    }

    /// A DECIMAL column as text, which is how decimal.ToString() prints it (scale kept).
    pub fn decimal_str(&self, name: &str) -> String {
        self.str(name)
    }

    pub fn columns(&self) -> &[String] {
        &self.cols.names
    }

    /// Replaces a column's value (the in-memory object a C# setter would change). An unknown
    /// column is logged and ignored.
    pub fn set(&mut self, name: &str, v: impl Into<P>) {
        match self.cols.index.get(&name.to_ascii_lowercase()) {
            Some(&i) => self.row.place(i, to_db(v.into(), "")),
            None => tracing::warn!("set: column {name} not in result ({:?})", self.cols.names),
        }
    }

    /// A column as a procedure parameter (the value as read, NULL kept).
    pub fn p(&self, name: &str) -> P {
        match self.value(name) {
            None | Some(Value::NULL) => P::Null,
            Some(Value::Int(i)) => P::Int(*i),
            Some(Value::UInt(u)) => P::Int(*u as i64),
            Some(Value::Float(f)) => P::F64(*f as f64),
            Some(Value::Double(f)) => P::F64(*f),
            Some(Value::Bytes(b)) => P::Bytes(b.clone()),
            Some(v @ Value::Date(..)) => value_dt(v).map(P::Dt).unwrap_or(P::Null),
            Some(Value::Time(..)) => P::Null,
        }
    }
}
