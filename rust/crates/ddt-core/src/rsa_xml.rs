//! .NET `RSA.FromXmlString` (private keys): the replay harness's test key, Road's PrivateKey.

use base64::Engine;
use rsa::{BigUint, RsaPrivateKey};

fn tag(xml: &str, name: &str) -> anyhow::Result<BigUint> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let a = xml.find(&open).ok_or_else(|| anyhow::anyhow!("RSA key: no <{name}>"))? + open.len();
    let b = xml[a..].find(&close).ok_or_else(|| anyhow::anyhow!("RSA key: no </{name}>"))? + a;
    let bytes = base64::engine::general_purpose::STANDARD.decode(xml[a..b].trim())?;
    Ok(BigUint::from_bytes_be(&bytes))
}

/// Parses `<RSAKeyValue><Modulus>..</Modulus><Exponent>..</Exponent><P>..<Q>..<D>..`.
pub fn from_xml(xml: &str) -> anyhow::Result<RsaPrivateKey> {
    let n = tag(xml, "Modulus")?;
    let e = tag(xml, "Exponent")?;
    let d = tag(xml, "D")?;
    let p = tag(xml, "P")?;
    let q = tag(xml, "Q")?;
    Ok(RsaPrivateKey::from_components(n, e, d, vec![p, q])?)
}
