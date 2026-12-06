//! LanguageMgr: the translation files (Language-vn.txt: "id:text" lines) and string.Format.

use std::collections::HashMap;
use std::path::Path;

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

    /// Number of entries (LanguageMgr.Load succeeds only with at least one).
    pub fn len(&self) -> usize {
        self.sentences.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sentences.is_empty()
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

