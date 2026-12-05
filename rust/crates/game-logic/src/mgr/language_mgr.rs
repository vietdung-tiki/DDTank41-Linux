//! C#: Bussiness/LanguageMgr.cs (GetTranslation only), over `ddt_core::lang::Language`.

use std::sync::OnceLock;

use ddt_core::lang::Language;

static LANGUAGE: OnceLock<Language> = OnceLock::new();

/// C#: Bussiness/LanguageMgr.cs:14
pub struct LanguageMgr;

impl LanguageMgr {
    /// Installs the loaded language file (C# `LanguageMgr.Setup`).
    pub fn setup(lang: Language) {
        let _ = LANGUAGE.set(lang);
    }
    /// C#: Bussiness/LanguageMgr.cs:92 `GetTranslation(string translateId, params object[] args)`
    pub fn get_translation(translate_id: &str, args: &[&dyn std::fmt::Display]) -> String {
        match LANGUAGE.get() {
            Some(lang) => lang.t(translate_id, args),
            None => translate_id.to_string(),
        }
    }
}
