//! GameAdmin.Web/WebFormsLite.cs: renders the original GameAdmin .aspx/.master markup without
//! WebForms. The pages only use a few server controls, handled here:
//!   `<%@ ... %>`                          directives: removed
//!   asp:Content / asp:ContentPlaceHolder  the page's Content blocks go into the master's placeholders
//!   asp:Label ID="X"                      `<span id="X">text</span>` (text from the ported code-behind)
//!   asp:Menu                              a `<ul>` of links, like WebForms' list rendering
//!   runat="server", "~/"                  removed, resolved to the site root

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ddt_core::html::html_decode;
use regex::{Captures, Regex};

/// The asp:Label texts by ID (case-insensitive, as the C# Dictionary with OrdinalIgnoreCase).
#[derive(Default)]
pub struct Labels(HashMap<String, String>);

impl Labels {
    pub fn set(&mut self, id: &str, text: impl Into<String>) {
        self.0.insert(id.to_lowercase(), text.into());
    }

    fn get(&self, id: &str) -> Option<&String> {
        self.0.get(&id.to_lowercase())
    }
}

struct Patterns {
    directive: Regex,
    master_file: Regex,
    content: Regex,
    placeholder: Regex,
    label: Regex,
    menu: Regex,
    menu_item: Regex,
    runat: Regex,
    app_relative: Regex,
    server_form: Regex,
}

/// WebFormsLite.cs:22-50, the static Regex fields. .NET's `(?<=...)` lookbehind (AppRelative) is a
/// captured prefix here.
fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| Patterns {
        directive: Regex::new(r"(?s)<%@.*?%>\s*").unwrap(),
        master_file: Regex::new(r#"(?i)<%@\s*Page[^%]*MasterPageFile="~/([^"]+)""#).unwrap(),
        content: Regex::new(r#"(?is)<asp:Content\b[^>]*ContentPlaceHolderID="(\w+)"[^>]*>(.*?)</asp:Content>"#).unwrap(),
        placeholder: Regex::new(r#"(?is)<asp:ContentPlaceHolder\b[^>]*ID="(\w+)"[^>]*?(?:/>|>(.*?)</asp:ContentPlaceHolder>)"#).unwrap(),
        label: Regex::new(r"(?is)<asp:Label\b([^>]*?)(?:/>|>(.*?)</asp:Label>)").unwrap(),
        menu: Regex::new(r"(?is)<asp:Menu\b([^>]*)>(.*?)</asp:Menu>").unwrap(),
        menu_item: Regex::new(r"(?i)<asp:MenuItem\b([^>]*)/>").unwrap(),
        runat: Regex::new(r#"(?i)\s+runat="server""#).unwrap(),
        app_relative: Regex::new(r#"(?i)((?:href|src|action)=")~/"#).unwrap(),
        server_form: Regex::new(r#"(?i)<form\b([^>]*)runat="server"([^>]*)>"#).unwrap(),
    })
}

pub struct WebFormsLite {
    root: PathBuf,
}

/// File.ReadAllText: UTF-8, the byte order mark dropped.
fn read_text(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

impl WebFormsLite {
    pub fn new(root: &Path) -> Self {
        WebFormsLite { root: root.to_path_buf() }
    }

    /// WebFormsLite.cs:59 Render: a page (path relative to the site root, e.g. "Admin/popup.aspx");
    /// `labels` are the asp:Label texts by ID (missing IDs render the markup's text, as in WebForms).
    pub fn render(&self, page: &str, labels: &Labels) -> std::io::Result<String> {
        let p = patterns();
        let mut markup = read_text(&self.root.join(page))?;
        if let Some(master) = p.master_file.captures(&markup) {
            let master = master[1].to_string();
            let mut contents: HashMap<String, String> = HashMap::new();
            for m in p.content.captures_iter(&markup) {
                contents.insert(m[1].to_lowercase(), m[2].to_string());
            }
            markup = read_text(&self.root.join(self.find_file(&master)))?;
            markup = p
                .placeholder
                .replace_all(&markup, |m: &Captures| match contents.get(&m[1].to_lowercase()) {
                    Some(c) => c.clone(),
                    None => m.get(2).map(|g| g.as_str().to_string()).unwrap_or_default(),
                })
                .into_owned();
        }

        markup = p.directive.replace_all(&markup, "").into_owned();
        markup = p
            .label
            .replace_all(&markup, |m: &Captures| {
                let attrs = &m[1];
                let id = attribute(attrs, "ID");
                let text = match id.as_deref().and_then(|id| labels.get(id)) {
                    Some(v) => v.clone(),
                    None => html_decode(&attribute(attrs, "Text").unwrap_or_else(|| m.get(2).map(|g| g.as_str().to_string()).unwrap_or_default())),
                };
                match id {
                    None => format!("<span>{text}</span>"),
                    Some(id) => format!("<span id=\"{id}\">{text}</span>"),
                }
            })
            .into_owned();
        markup = p.menu.replace_all(&markup, |m: &Captures| render_menu(m)).into_owned();
        // WebForms posted the form back to the page; nothing here handles a postback.
        markup = p.server_form.replace_all(&markup, |m: &Captures| format!("<form{}{} onsubmit=\"return false;\">", &m[1], &m[2])).into_owned();
        markup = p.runat.replace_all(&markup, "").into_owned();
        markup = p.app_relative.replace_all(&markup, "${1}/").into_owned();
        // WebForms injected its menu script, which Site.Master calls (new Sys.WebForms.Menu(...)) for
        // hover pop-outs; the menus here are flat, so a no-op stands in for it.
        if let Some(head) = find_ignore_case(&markup, "</head>") {
            if markup.contains("Sys.WebForms") {
                markup.insert_str(head, "<script type=\"text/javascript\">window.Sys = window.Sys || { WebForms: { Menu: function () { } } };</script>\n");
            }
        }
        Ok(markup)
    }

    /// WebFormsLite.cs:117 FindFile: the markup links "Site.master" while the file is Site.Master:
    /// look the name up case-insensitively.
    fn find_file(&self, relative: &str) -> String {
        if self.root.join(relative).is_file() {
            return relative.to_string();
        }
        let (dir, name) = match relative.rfind('/') {
            Some(i) => (&relative[..i], &relative[i + 1..]),
            None => ("", relative),
        };
        if let Ok(entries) = std::fs::read_dir(self.root.join(dir)) {
            for e in entries.flatten() {
                let file = e.file_name().to_string_lossy().into_owned();
                if e.path().is_file() && file.to_lowercase() == name.to_lowercase() {
                    return if dir.is_empty() { file } else { format!("{dir}/{file}") };
                }
            }
        }
        relative.to_string()
    }
}

/// `markup.IndexOf(value, StringComparison.OrdinalIgnoreCase)` for an ASCII value.
fn find_ignore_case(haystack: &str, needle: &str) -> Option<usize> {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    (0..=h.len().checked_sub(n.len())?).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

/// WebFormsLite.cs:97 RenderMenu.
fn render_menu(menu: &Captures) -> String {
    let id = attribute(&menu[1], "ID");
    let css = attribute(&menu[1], "CssClass");
    let mut html = format!(
        "<div{}{}><ul class=\"level1\">",
        css.map(|c| format!(" class=\"{c}\"")).unwrap_or_default(),
        id.map(|i| format!(" id=\"{i}\"")).unwrap_or_default()
    );
    for item in patterns().menu_item.captures_iter(&menu[2]) {
        let url = attribute(&item[1], "NavigateUrl").unwrap_or_else(|| "#".into()).replace("~/", "/");
        html += &format!("<li><a class=\"level1\" href=\"{url}\">{}</a></li>", attribute(&item[1], "Text").unwrap_or_default());
    }
    html + "</ul></div>"
}

/// WebFormsLite.cs:110 Attribute: `\bName="value"`, ignoring case; None when missing.
fn attribute(attributes: &str, name: &str) -> Option<String> {
    let re = Regex::new(&format!(r#"(?i)\b{}="([^"]*)""#, regex::escape(name))).ok()?;
    re.captures(attributes).map(|m| m[1].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_master_labels_menu() {
        let dir = std::env::temp_dir().join(format!("webforms-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Admin")).unwrap();
        std::fs::write(
            dir.join("Site.Master"),
            "<%@ Master Language=\"C#\" %>\n<html><head><script>new Sys.WebForms.Menu({})</script></head><body><form id=\"f\" runat=\"server\">\
             <asp:Menu ID=\"NavigationMenu\" runat=\"server\" CssClass=\"menu\"><Items><asp:MenuItem NavigateUrl=\"~/Admin/a.aspx\" Text=\"A\"/></Items></asp:Menu>\
             <asp:ContentPlaceHolder ID=\"MainContent\" runat=\"server\"/><a href=\"~/x\">x</a></form></body></html>",
        )
        .unwrap();
        std::fs::write(
            dir.join("Admin/p.aspx"),
            "\u{feff}<%@ Page Title=\"\" MasterPageFile=\"~/Site.master\" %>\n<asp:Content ID=\"C\" ContentPlaceHolderID=\"MainContent\" runat=\"server\">\
             <asp:Label ID=\"L1\" runat=\"server\" /><asp:Label ID=\"L2\" runat=\"server\" Text=\"a &amp; b\" /></asp:Content>",
        )
        .unwrap();
        let mut labels = Labels::default();
        labels.set("l1", "<b>x</b>");
        let html = WebFormsLite::new(&dir).render("Admin/p.aspx", &labels).unwrap();
        assert_eq!(
            html,
            "<html><head><script>new Sys.WebForms.Menu({})</script>\
             <script type=\"text/javascript\">window.Sys = window.Sys || { WebForms: { Menu: function () { } } };</script>\n</head><body><form id=\"f\"  onsubmit=\"return false;\">\
             <div class=\"menu\" id=\"NavigationMenu\"><ul class=\"level1\"><li><a class=\"level1\" href=\"/Admin/a.aspx\">A</a></li></ul></div>\
             <span id=\"L1\"><b>x</b></span><span id=\"L2\">a & b</span><a href=\"/x\">x</a></form></body></html>"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
