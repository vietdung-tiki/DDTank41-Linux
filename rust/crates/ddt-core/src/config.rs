//! appSettings as the .NET servers read them: `<add key="..." value="..." />` entries, here from
//! one or more files (later files override earlier ones). deploy/docker/start.sh writes these files.
//! Keys are case-insensitive, as in .NET's AppSettings.

use std::collections::HashMap;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

#[derive(Debug, Clone, Default)]
pub struct AppSettings {
    values: HashMap<String, String>,
}

impl AppSettings {
    pub fn load<P: AsRef<Path>>(files: &[P]) -> anyhow::Result<Self> {
        let mut s = AppSettings::default();
        for f in files {
            let text = std::fs::read_to_string(f.as_ref())
                .map_err(|e| anyhow::anyhow!("{}: {e}", f.as_ref().display()))?;
            s.merge_xml(&text)?;
        }
        Ok(s)
    }

    pub fn merge_xml(&mut self, text: &str) -> anyhow::Result<()> {
        let mut reader = Reader::from_str(text.trim_start_matches('\u{feff}'));
        loop {
            match reader.read_event()? {
                Event::Empty(e) | Event::Start(e) if e.name().as_ref() == b"add" => {
                    let (mut key, mut value) = (None, None);
                    for a in e.attributes().flatten() {
                        let v = a.unescape_value()?.into_owned();
                        match a.key.as_ref() {
                            b"key" => key = Some(v),
                            b"value" => value = Some(v),
                            _ => {}
                        }
                    }
                    if let (Some(k), Some(v)) = (key, value) {
                        self.values.insert(k.to_ascii_lowercase(), v);
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_ascii_lowercase(), value.to_string());
    }

    /// Raw value (None when missing), like ConfigurationManager.AppSettings[key].
    pub fn raw(&self, key: &str) -> Option<&str> {
        self.values.get(&key.to_ascii_lowercase()).map(String::as_str)
    }

    /// Trimmed value, or the default when missing or blank.
    pub fn get(&self, key: &str, default: &str) -> String {
        match self.values.get(&key.to_ascii_lowercase()) {
            Some(v) if !v.trim().is_empty() => v.trim().to_string(),
            _ => default.to_string(),
        }
    }

    /// Every (lower-cased key, value) pair.
    pub fn entries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.values.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.raw(key).and_then(|v| v.trim().parse().ok()).unwrap_or(default)
    }
}
