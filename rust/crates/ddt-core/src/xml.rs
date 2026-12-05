//! XElement-style builder whose output matches the C# servers:
//! `XElement.ToString(false)` (Bussiness.XmlExtends: XmlWriter, Indent = true, no declaration,
//! CheckCharacters = false) and `XElement.ToString()` (same layout).

use chrono::NaiveDateTime;

use crate::netfmt;

/// How a value is written as an XAttribute/XElement value (XmlConvert rules).
pub trait XVal {
    fn xval(&self) -> String;
}

macro_rules! xval_display {
    ($($t:ty),*) => {$(
        impl XVal for $t {
            fn xval(&self) -> String { self.to_string() }
        }
    )*};
}
xval_display!(i8, i16, i32, i64, u8, u16, u32, u64, usize, isize, String, str);

impl XVal for bool {
    fn xval(&self) -> String {
        if *self { "true".into() } else { "false".into() }
    }
}
impl XVal for f64 {
    fn xval(&self) -> String {
        netfmt::f64_xml(*self)
    }
}
impl XVal for f32 {
    fn xval(&self) -> String {
        netfmt::f32_xml(*self)
    }
}
impl XVal for NaiveDateTime {
    fn xval(&self) -> String {
        netfmt::dt_xml(self)
    }
}
impl<T: XVal + ?Sized> XVal for &T {
    fn xval(&self) -> String {
        (**self).xval()
    }
}

#[derive(Debug, Clone)]
pub enum Node {
    El(El),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct El {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<Node>,
}

impl El {
    pub fn new(name: &str) -> Self {
        El { name: name.to_string(), attrs: Vec::new(), kids: Vec::new() }
    }

    /// Builder form of `new XAttribute(name, value)`.
    pub fn a(mut self, name: &str, value: impl XVal) -> Self {
        self.set(name, value);
        self
    }

    /// `result.Add(new XAttribute(name, value))`; replaces an existing attribute of that name
    /// in place, like SetAttributeValue (adding a duplicate throws in .NET).
    pub fn set(&mut self, name: &str, value: impl XVal) {
        let v = value.xval();
        if let Some(slot) = self.attrs.iter_mut().find(|(n, _)| n == name) {
            slot.1 = v;
        } else {
            self.attrs.push((name.to_string(), v));
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    /// Builder form of adding a child element.
    pub fn c(mut self, child: El) -> Self {
        self.kids.push(Node::El(child));
        self
    }

    pub fn add(&mut self, child: El) {
        self.kids.push(Node::El(child));
    }

    /// Text content (`new XElement(name, value)`).
    pub fn t(mut self, value: impl XVal) -> Self {
        let v = value.xval();
        if let Some(Node::Text(last)) = self.kids.last_mut() {
            last.push_str(&v);
        } else {
            self.kids.push(Node::Text(v));
        }
        self
    }

    pub fn children(&self) -> impl Iterator<Item = &El> {
        self.kids.iter().filter_map(|k| match k {
            Node::El(e) => Some(e),
            _ => None,
        })
    }

    /// `ToString(false)` / `ToString()`: indented, "\n" line ends (the servers run on Linux).
    pub fn to_xml(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, 0, true);
        out
    }

    /// `ToString(SaveOptions.DisableFormatting)`.
    pub fn to_xml_compact(&self) -> String {
        let mut out = String::new();
        self.write(&mut out, 0, false);
        out
    }

    fn write(&self, out: &mut String, depth: usize, indent: bool) {
        out.push('<');
        out.push_str(&self.name);
        for (n, v) in &self.attrs {
            out.push(' ');
            out.push_str(n);
            out.push_str("=\"");
            escape_attr(v, out);
            out.push('"');
        }
        if self.kids.is_empty() {
            out.push_str(" />");
            return;
        }
        out.push('>');
        // XmlWriter stops indenting inside an element once it holds text (mixed content).
        let mixed = self.kids.iter().any(|k| matches!(k, Node::Text(_)));
        let child_indent = indent && !mixed;
        for k in &self.kids {
            match k {
                Node::Text(t) => escape_text(t, out),
                Node::El(e) => {
                    if child_indent {
                        out.push('\n');
                        push_indent(out, depth + 1);
                    }
                    e.write(out, depth + 1, child_indent);
                }
            }
        }
        if child_indent {
            out.push('\n');
            push_indent(out, depth);
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push('>');
    }
}

fn push_indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn escape_attr(v: &str, out: &mut String) {
    for c in v.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            _ => out.push(c),
        }
    }
}

fn escape_text(v: &str, out: &mut String) {
    let mut chars = v.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            // NewLineHandling.Replace: \r\n and \r become the writer's newline ("\n").
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            _ => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        let mut r = El::new("Result");
        r.add(El::new("Item").a("ID", 1).a("Name", "a\"b<").a("On", true));
        r.add(El::new("Item").a("ID", 2).c(El::new("Sub").a("x", 0.5)));
        r.set("value", true);
        r.set("message", "Success!");
        assert_eq!(
            r.to_xml(),
            "<Result value=\"true\" message=\"Success!\">\n  <Item ID=\"1\" Name=\"a&quot;b&lt;\" On=\"true\" />\n  <Item ID=\"2\">\n    <Sub x=\"0.5\" />\n  </Item>\n</Result>"
        );
        assert_eq!(El::new("Result").a("value", false).to_xml(), "<Result value=\"false\" />");
        assert_eq!(El::new("a").t("x").to_xml(), "<a>x</a>");
    }
}
