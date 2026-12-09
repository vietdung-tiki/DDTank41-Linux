//! The JSON of the ASP.NET AJAX page methods as GameAdmin.Web/Program.cs handles it with
//! Newtonsoft.Json: `JObject.Parse` of the request body (the pages build it by hand, with unquoted
//! names and single-quoted strings, which Newtonsoft accepts), `JToken.ToObject` for the
//! arguments, and `JsonConvert.SerializeObject` for the answer.

use std::fmt::Write;

/// A JSON value (JToken). Objects keep their member order, as JObject and anonymous types do.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl From<bool> for Json {
    fn from(v: bool) -> Json {
        Json::Bool(v)
    }
}
impl From<i32> for Json {
    fn from(v: i32) -> Json {
        Json::Int(v as i64)
    }
}
impl From<String> for Json {
    fn from(v: String) -> Json {
        Json::Str(v)
    }
}
impl From<&str> for Json {
    fn from(v: &str) -> Json {
        Json::Str(v.to_string())
    }
}

/// An anonymous object: `new { A = 1, B = "x" }`.
pub fn obj(members: Vec<(&str, Json)>) -> Json {
    Json::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

impl Json {
    /// JObject.GetValue(name, StringComparison.OrdinalIgnoreCase): the exact name first, else the
    /// first member whose name matches ignoring case.
    pub fn get_ignore_case(&self, name: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m
                .iter()
                .find(|(k, _)| k == name)
                .or_else(|| m.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)))
                .map(|(_, v)| v),
            _ => None,
        }
    }

    /// JToken.ToString(): a string's text, numbers and booleans as .NET prints them, null as "",
    /// objects and arrays as JSON.
    pub fn token_string(&self) -> String {
        match self {
            Json::Null => String::new(),
            Json::Bool(b) => ddt_core::netfmt::bool_str(*b).to_string(),
            Json::Int(i) => i.to_string(),
            Json::Float(f) => ddt_core::netfmt::f64_str(*f),
            Json::Str(s) => s.clone(),
            Json::Arr(_) | Json::Obj(_) => serialize(self),
        }
    }

    /// `token.ToObject<int>()`: Convert.ToInt32 of the value (rounding a double to even, parsing a
    /// string); None where it throws (null, overflow, not a number).
    pub fn to_int(&self) -> Option<i32> {
        match self {
            Json::Int(i) => i32::try_from(*i).ok(),
            Json::Float(f) => {
                let r = f.round_ties_even();
                if r.is_finite() && r >= i32::MIN as f64 && r <= i32::MAX as f64 {
                    Some(r as i32)
                } else {
                    None
                }
            }
            Json::Bool(b) => Some(*b as i32),
            Json::Str(s) => parse_net_int(s),
            _ => None,
        }
    }

    /// `token.ToObject<bool>()`: Convert.ToBoolean (bool.Parse for strings, non-zero for numbers).
    pub fn to_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            Json::Int(i) => Some(*i != 0),
            Json::Float(f) => Some(*f != 0.0),
            Json::Str(s) => parse_net_bool(s),
            _ => None,
        }
    }

    /// `token.ToObject<string>()`: null stays null; objects and arrays cannot convert (Err).
    pub fn to_net_string(&self) -> Result<Option<String>, ()> {
        match self {
            Json::Null => Ok(None),
            Json::Arr(_) | Json::Obj(_) => Err(()),
            v => Ok(Some(v.token_string())),
        }
    }
}

/// int.Parse (NumberStyles.Integer, invariant): surrounding white space and a leading sign.
pub fn parse_net_int(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<i32>().ok()
}

/// bool.Parse: "true"/"false" ignoring case and surrounding white space.
pub fn parse_net_bool(s: &str) -> Option<bool> {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\0');
    if t.eq_ignore_ascii_case("true") {
        Some(true)
    } else if t.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

// ---------------------------------------------------------------- JsonConvert.SerializeObject

/// JsonConvert.SerializeObject with the default settings (no indentation, non-ASCII as is).
pub fn serialize(v: &Json) -> String {
    let mut out = String::new();
    write_value(&mut out, v);
    out
}

fn write_value(out: &mut String, v: &Json) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Int(i) => {
            let _ = write!(out, "{i}");
        }
        Json::Float(f) => {
            // Newtonsoft writes a double with ".0" when it has no fraction.
            let s = ddt_core::netfmt::f64_str(*f);
            out.push_str(&s);
            if f.is_finite() && !s.contains(['.', 'E', 'e']) {
                out.push_str(".0");
            }
        }
        Json::Str(s) => write_string(out, s),
        Json::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, x);
            }
            out.push(']');
        }
        Json::Obj(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(out, k);
                out.push(':');
                write_value(out, x);
            }
            out.push('}');
        }
    }
}

/// JavaScriptUtils.WriteEscapedJavaScriptString with StringEscapeHandling.Default: control
/// characters, `"` and `\`, and U+0085 / U+2028 / U+2029.
fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || c == '\u{85}' || c == '\u{2028}' || c == '\u{2029}' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---------------------------------------------------------------- JObject.Parse

/// JObject.Parse: the text must hold one object. Err is the JsonReaderException message.
pub fn parse_object(text: &str) -> Result<Json, String> {
    let mut p = Parser { s: text.chars().collect(), i: 0, path: Vec::new() };
    p.skip_ws()?;
    let v = if p.peek() == Some('{') {
        p.value()?
    } else {
        let what = match p.peek() {
            None => "None".to_string(),
            Some('[') => "StartArray".to_string(),
            Some('"') | Some('\'') => "String".to_string(),
            Some(c) if c == '-' || c.is_ascii_digit() => "Integer".to_string(),
            _ => "Undefined".to_string(),
        };
        // the reader has consumed the token's first character
        p.i += 1;
        return Err(format!("Error reading JObject from JsonReader. Current JsonReader item is not an object: {what}. {}", p.where_()));
    };
    p.skip_ws()?;
    if let Some(c) = p.peek() {
        return Err(format!("Additional text encountered after finished reading JSON content: {c}. {}", p.where_()));
    }
    Ok(v)
}

struct Parser {
    s: Vec<char>,
    i: usize,
    /// JsonReader.Path: the property names being read.
    path: Vec<String>,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    /// "Path '', line 1, position N." as JsonTextReader reports where it stopped.
    fn where_(&self) -> String {
        let mut line = 1;
        let mut pos = 0;
        for c in &self.s[..self.i.min(self.s.len())] {
            if *c == '\n' {
                line += 1;
                pos = 0;
            } else {
                pos += 1;
            }
        }
        format!("Path '{}', line {line}, position {pos}.", self.path.join("."))
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("{msg} {}", self.where_()))
    }

    /// White space and comments (/* */ and //).
    fn skip_ws(&mut self) -> Result<(), String> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => self.i += 1,
                Some('/') => match self.s.get(self.i + 1) {
                    Some('*') => {
                        self.i += 2;
                        loop {
                            match self.peek() {
                                None => return self.err("Unexpected end while parsing comment."),
                                Some('*') if self.s.get(self.i + 1) == Some(&'/') => {
                                    self.i += 2;
                                    break;
                                }
                                _ => self.i += 1,
                            }
                        }
                    }
                    Some('/') => {
                        while let Some(c) = self.peek() {
                            if c == '\n' || c == '\r' {
                                break;
                            }
                            self.i += 1;
                        }
                    }
                    _ => return self.err("Error parsing comment. Expected: *, got /."),
                },
                _ => return Ok(()),
            }
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        self.skip_ws()?;
        match self.peek() {
            None => self.err("Unexpected end of content while loading JObject."),
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some(q @ ('"' | '\'')) => {
                self.i += 1;
                self.string(q).map(Json::Str)
            }
            Some(c) if c == '-' || c == '.' || c.is_ascii_digit() => self.number(),
            Some(_) => {
                let word = self.word();
                match word.as_str() {
                    "true" => Ok(Json::Bool(true)),
                    "false" => Ok(Json::Bool(false)),
                    "null" | "undefined" => Ok(Json::Null),
                    "NaN" => Ok(Json::Float(f64::NAN)),
                    "Infinity" => Ok(Json::Float(f64::INFINITY)),
                    _ => self.err(&format!("Unexpected character encountered while parsing value: {}.", word.chars().next().unwrap_or('?'))),
                }
            }
        }
    }

    fn word(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '$' {
                self.i += 1;
            } else {
                break;
            }
        }
        if self.i == start {
            self.i += 1;
        }
        self.s[start..self.i].iter().collect()
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.i += 1;
            if self.s[self.i..].starts_with(&['I', 'n', 'f', 'i', 'n', 'i', 't', 'y']) {
                self.i += 8;
                return Ok(Json::Float(f64::NEG_INFINITY));
            }
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '.' || c == '+' || c == '-' {
                self.i += 1;
            } else {
                break;
            }
        }
        let text: String = self.s[start..self.i].iter().collect();
        if !text.contains(['.', 'e', 'E']) {
            if let Ok(i) = text.parse::<i64>() {
                return Ok(Json::Int(i));
            }
        }
        match text.parse::<f64>() {
            Ok(f) if !text.contains(['x', 'X']) => Ok(Json::Float(f)),
            _ => self.err(&format!("Input string '{text}' is not a valid number.")),
        }
    }

    /// After the opening quote.
    fn string(&mut self, quote: char) -> Result<String, String> {
        let mut out = String::new();
        loop {
            match self.peek() {
                None => return self.err(&format!("Unterminated string. Expected delimiter: {quote}.")),
                Some(c) if c == quote => {
                    self.i += 1;
                    return Ok(out);
                }
                Some('\\') => {
                    self.i += 1;
                    let c = match self.peek() {
                        Some(c) => c,
                        None => return self.err("Unterminated string."),
                    };
                    self.i += 1;
                    match c {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{08}'),
                        'f' => out.push('\u{0c}'),
                        '"' | '\'' | '\\' | '/' => out.push(c),
                        'u' => {
                            let hex: String = self.s.get(self.i..self.i + 4).map(|h| h.iter().collect()).unwrap_or_default();
                            let v = u32::from_str_radix(&hex, 16).map_err(|_| format!("Invalid Unicode escape sequence: \\u{hex}. {}", self.where_()))?;
                            self.i += 4;
                            // A surrogate pair is two escapes.
                            if (0xD800..0xDC00).contains(&v) && self.s.get(self.i) == Some(&'\\') && self.s.get(self.i + 1) == Some(&'u') {
                                let lo: String = self.s.get(self.i + 2..self.i + 6).map(|h| h.iter().collect()).unwrap_or_default();
                                if let Ok(l) = u32::from_str_radix(&lo, 16) {
                                    if (0xDC00..0xE000).contains(&l) {
                                        self.i += 6;
                                        out.push(char::from_u32(0x10000 + ((v - 0xD800) << 10) + (l - 0xDC00)).unwrap_or('\u{fffd}'));
                                        continue;
                                    }
                                }
                            }
                            out.push(char::from_u32(v).unwrap_or('\u{fffd}'));
                        }
                        other => return self.err(&format!("Bad JSON escape sequence: \\{other}.")),
                    }
                }
                Some(c) => {
                    out.push(c);
                    self.i += 1;
                }
            }
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.i += 1; // {
        let mut members: Vec<(String, Json)> = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("Unexpected end of content while loading JObject."),
                Some('}') => {
                    self.i += 1;
                    return Ok(Json::Obj(members));
                }
                Some(q @ ('"' | '\'')) => {
                    self.i += 1;
                    let name = self.string(q)?;
                    self.member(name, &mut members)?;
                }
                Some(c) if c.is_alphanumeric() || c == '_' || c == '$' => {
                    let name = self.word();
                    self.member(name, &mut members)?;
                }
                Some(c) => return self.err(&format!("Invalid property identifier character: {c}.")),
            }
            self.skip_ws()?;
            match self.peek() {
                Some(',') => self.i += 1,
                Some('}') => {}
                None => return self.err("Unexpected end of content while loading JObject."),
                Some(c) => return self.err(&format!("After parsing a value an unexpected character was encountered: {c}.")),
            }
        }
    }

    fn member(&mut self, name: String, members: &mut Vec<(String, Json)>) -> Result<(), String> {
        self.skip_ws()?;
        if self.peek() != Some(':') {
            return self.err(&format!("Invalid character after parsing property name. Expected ':' but got: {}.", self.peek().unwrap_or(' ')));
        }
        self.i += 1;
        self.path.push(name.clone());
        let v = self.value()?;
        self.path.pop();
        // DuplicatePropertyNameHandling.Replace
        match members.iter_mut().find(|(k, _)| *k == name) {
            Some(m) => m.1 = v,
            None => members.push((name, v)),
        }
        Ok(())
    }

    fn array(&mut self) -> Result<Json, String> {
        self.i += 1; // [
        let mut items = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("Unexpected end when reading JSON."),
                Some(']') => {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                _ => items.push(self.value()?),
            }
            self.skip_ws()?;
            match self.peek() {
                Some(',') => self.i += 1,
                Some(']') => {}
                None => return self.err("Unexpected end when reading JSON."),
                Some(c) => return self.err(&format!("After parsing a value an unexpected character was encountered: {c}.")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_pages_bodies() {
        let v = parse_object("{title:'Xin chào', content:'a\"b', UserName:'rstestc1', param:''}").unwrap();
        assert_eq!(v.get_ignore_case("username"), Some(&Json::Str("rstestc1".into())));
        assert_eq!(v.get_ignore_case("content"), Some(&Json::Str("a\"b".into())));
        let v = parse_object("{Slot:1, page_number:2, show_smartpaginator:true}").unwrap();
        assert_eq!(v.get_ignore_case("page_number").and_then(Json::to_int), Some(2));
        assert_eq!(v.get_ignore_case("show_smartpaginator").and_then(Json::to_bool), Some(true));
        let v = parse_object(r#"{"Name":"SkipCheckCode","Value":false}"#).unwrap();
        assert_eq!(v.get_ignore_case("Value").and_then(Json::to_bool), Some(false));
        assert!(parse_object("{a:'x'").is_err());
        assert!(parse_object("{title:'it's'}").is_err());
        // the messages Newtonsoft gave on the test stack
        assert_eq!(parse_object("{GoodsID:").unwrap_err(), "Unexpected end of content while loading JObject. Path 'GoodsID', line 1, position 9.");
        assert_eq!(
            parse_object("[1]").unwrap_err(),
            "Error reading JObject from JsonReader. Current JsonReader item is not an object: StartArray. Path '', line 1, position 1."
        );
        assert_eq!(parse_object("  ").err().is_some(), true);
    }

    #[test]
    fn converts_like_newtonsoft() {
        assert_eq!(Json::Str(" 12 ".into()).to_int(), Some(12));
        assert_eq!(Json::Float(2.5).to_int(), Some(2));
        assert_eq!(Json::Int(1 << 40).to_int(), None);
        assert_eq!(Json::Null.to_int(), None);
        assert_eq!(Json::Str("True".into()).to_bool(), Some(true));
        assert_eq!(Json::Int(5).to_net_string(), Ok(Some("5".into())));
        assert_eq!(Json::Bool(true).to_net_string(), Ok(Some("True".into())));
    }

    #[test]
    fn serializes_like_newtonsoft() {
        let v = obj(vec![("d", Json::Str("<b>\"x\"</b>\n\u{2028}é".into()))]);
        assert_eq!(serialize(&v), "{\"d\":\"<b>\\\"x\\\"</b>\\n\\u2028é\"}");
        let v = obj(vec![("Saved", true.into()), ("Reloaded", false.into()), ("N", Json::Null)]);
        assert_eq!(serialize(&v), "{\"Saved\":true,\"Reloaded\":false,\"N\":null}");
    }
}
