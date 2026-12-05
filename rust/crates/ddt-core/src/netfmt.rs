//! Values formatted the way .NET (invariant culture, .NET Core 3.0+) formats them, so responses
//! match the C# servers byte for byte.

use chrono::{NaiveDateTime, Timelike};

/// Shortest round-trip digits as (digits, exponent of the first digit).
fn shortest(sci: &str) -> (String, i32, bool) {
    // sci is Rust's `{:e}` output, e.g. "-1.2345e-5"
    let neg = sci.starts_with('-');
    let s = sci.trim_start_matches('-');
    let (mant, exp) = s.split_once('e').unwrap_or((s, "0"));
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0".to_string() } else { digits.to_string() };
    (digits, exp.parse().unwrap_or(0), neg)
}

fn format_shortest(sci: &str, precision: i32) -> String {
    let (digits, exp, neg) = shortest(sci);
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if digits == "0" {
        return "0".into();
    }
    if exp >= precision || exp < -4 {
        // d.dddE+XX
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('E');
        out.push(if exp < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", exp.abs()));
    } else if exp < 0 {
        out.push_str("0.");
        for _ in 0..(-exp - 1) {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        let int_len = (exp + 1) as usize;
        if digits.len() <= int_len {
            out.push_str(&digits);
            for _ in digits.len()..int_len {
                out.push('0');
            }
        } else {
            out.push_str(&digits[..int_len]);
            out.push('.');
            out.push_str(&digits[int_len..]);
        }
    }
    out
}

/// double.ToString() (invariant).
pub fn f64_str(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    format_shortest(&format!("{v:e}"), 15)
}

/// float.ToString() (invariant).
pub fn f32_str(v: f32) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    format_shortest(&format!("{v:e}"), 7)
}

/// XmlConvert.ToString(double): what `new XAttribute(name, someDouble)` writes.
pub fn f64_xml(v: f64) -> String {
    if v.is_infinite() {
        return if v > 0.0 { "INF".into() } else { "-INF".into() };
    }
    f64_str(v)
}

pub fn f32_xml(v: f32) -> String {
    if v.is_infinite() {
        return if v > 0.0 { "INF".into() } else { "-INF".into() };
    }
    f32_str(v)
}

fn fraction(dt: &NaiveDateTime) -> String {
    // .NET keeps 100 ns ticks; MariaDB gives at most microseconds.
    let ticks = dt.nanosecond() / 100;
    if ticks == 0 {
        return String::new();
    }
    let s = format!("{ticks:07}");
    format!(".{}", s.trim_end_matches('0'))
}

/// XmlConvert.ToString(DateTime, RoundtripKind) for an Unspecified DateTime: what
/// `new XAttribute(name, someDateTime)` writes, e.g. 2010-09-13T00:00:00 or 2026-12-05T13:46:12.123.
pub fn dt_xml(dt: &NaiveDateTime) -> String {
    format!("{}{}", dt.format("%Y-%m-%dT%H:%M:%S"), fraction(dt))
}

/// DateTime.ToString() with the invariant culture: 12/05/2026 13:46:12.
pub fn dt_str(dt: &NaiveDateTime) -> String {
    dt.format("%m/%d/%Y %H:%M:%S").to_string()
}

/// DateTime.MinValue / SQL Server's default 1900-01-01, used where the C# code substitutes it.
pub fn dt_1900() -> NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(1900, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()
}

pub fn dt_min() -> NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()
}

/// bool.ToString(): "True"/"False" (XAttribute writes "true"/"false" instead, see xml::XVal).
pub fn bool_str(v: bool) -> &'static str {
    if v {
        "True"
    } else {
        "False"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(f64_str(0.5), "0.5");
        assert_eq!(f64_str(1.0), "1");
        assert_eq!(f64_str(100.0), "100");
        assert_eq!(f64_str(0.00001), "1E-05");
        assert_eq!(f64_str(0.0001), "0.0001");
        assert_eq!(f64_str(1e15), "1E+15");
        assert_eq!(f64_str(123456789012345.0), "123456789012345");
        assert_eq!(f64_str(-2.25), "-2.25");
        assert_eq!(f64_str(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(f32_str(0.1), "0.1");
        assert_eq!(f32_str(1e7), "1E+07");
    }

    #[test]
    fn dates() {
        let dt = chrono::NaiveDate::from_ymd_opt(2010, 9, 13).unwrap().and_hms_milli_opt(1, 2, 3, 120).unwrap();
        assert_eq!(dt_xml(&dt), "2010-09-13T01:02:03.12");
        assert_eq!(dt_str(&dt), "09/13/2010 01:02:03");
    }
}
