//! Shared pieces of the Rust servers: settings, database access, and .NET-compatible output
//! (XML as XmlWriter writes it, numbers and dates as .NET formats them, zlib).

pub mod config;
pub mod db;
pub mod html;
pub mod lang;
pub mod net;
pub mod packet;
pub mod netfmt;
pub mod player;
pub mod rsa_xml;
#[cfg(feature = "web")]
pub mod web;
pub mod xml;
pub mod zlib;

pub use config::AppSettings;
pub use db::{Db, DbName, P, ProcResult, R};
pub use xml::{El, XVal};

/// Lower-case hex MD5 of the UTF-8 bytes, as the original code's md5 helpers return it.
pub fn md5_hex(s: &str) -> String {
    use md5::{Digest, Md5};
    let mut out = String::with_capacity(32);
    for b in Md5::digest(s.as_bytes()) {
        out.push_str(&format!("{b:02x}"));
    }
    out
}
