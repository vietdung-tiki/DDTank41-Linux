//! Recording proxy between a game client and a Road server (C# or Rust), for comparing what the
//! two servers send. Decrypts both directions with the server's PrivateKey (it reads the client's
//! session key out of the LOGIN packet) and writes one JSON line per packet.
//!
//! usage: road-proxy <listen addr> <upstream addr> <out.jsonl> <Road.Service.dll.config>
//! The login credentials are not written (only the user name).
//!
//! Injection: client packets are decrypted and re-encrypted with the proxy's own copy of the client
//! cipher, so extra packets can be sent to the server as if the client sent them. Lines appended to
//! `<out.jsonl>.inject` (`<code> <payload hex>`, one packet each) go to the newest connection;
//! `@<user> <code> <payload hex>` goes to the connection that logged in as `<user>`.

use std::io::Write;
use std::sync::Arc;

use ddt_core::packet::{CryptFramer, Packet, SendCipher};
use parking_lot::Mutex;
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

struct Shared {
    out: Mutex<std::fs::File>,
    /// login user name -> injection channel of that connection
    users: Mutex<std::collections::HashMap<String, tokio::sync::mpsc::UnboundedSender<Vec<u8>>>>,
    key: RsaPrivateKey,
    t0: std::time::Instant,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn log(sh: &Shared, conn: u64, dir: &str, p: &Packet, raw: &[u8], note: &str) {
    let line = format!(
        "{{\"t\":{},\"c\":{conn},\"dir\":\"{dir}\",\"code\":{},\"len\":{},\"cid\":{},\"p1\":{},\"p2\":{},\"note\":\"{note}\",\"hex\":\"{}\"}}\n",
        sh.t0.elapsed().as_millis(),
        p.code,
        p.len(),
        p.client_id,
        p.param1,
        p.param2,
        hex(raw)
    );
    sh.out.lock().write_all(line.as_bytes()).ok();
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        anyhow::bail!("usage: road-proxy <listen> <upstream> <out.jsonl> <Road.Service.dll.config>");
    }
    let settings = ddt_core::AppSettings::load(&[&a[4]])?;
    let key = ddt_core::rsa_xml::from_xml(&settings.get("PrivateKey", ""))?;
    let sh = Arc::new(Shared { out: Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&a[3])?), key, t0: std::time::Instant::now(), users: Mutex::new(Default::default()) });
    let l = TcpListener::bind(&a[1]).await?;
    println!("proxy {} -> {}", a[1], a[2]);
    let inject: Arc<Mutex<Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>>> = Arc::new(Mutex::new(None));
    {
        let (path, inject, sh) = (format!("{}.inject", a[3]), inject.clone(), sh.clone());
        tokio::spawn(async move {
            let mut done = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                let Ok(text) = std::fs::read(&path) else { continue };
                if (text.len() as u64) < done {
                    done = 0;
                }
                let new = String::from_utf8_lossy(&text[done as usize..]).into_owned();
                let Some(end) = new.rfind('\n') else { continue };
                done += end as u64 + 1;
                for line in new[..end].lines() {
                    let mut it = line.split_whitespace().peekable();
                    let target = match it.peek() {
                        Some(w) if w.starts_with('@') => {
                            let u = w[1..].to_string();
                            it.next();
                            Some(u)
                        }
                        _ => None,
                    };
                    let Some(Ok(code)) = it.next().map(|c| c.parse::<i16>()) else { continue };
                    let hexs: String = it.collect();
                    let bytes: Vec<u8> = (0..hexs.len() / 2).filter_map(|i| u8::from_str_radix(&hexs[2 * i..2 * i + 2], 16).ok()).collect();
                    let mut p = Packet::new(code);
                    p.write(&bytes);
                    let mut b = vec![0u8];
                    b.extend(p.to_bytes());
                    let tx = match &target {
                        Some(u) => sh.users.lock().get(u).cloned(),
                        None => inject.lock().clone(),
                    };
                    if let Some(tx) = tx {
                        let _ = tx.send(b);
                    }
                }
            }
        });
    }
    let mut n = 0u64;
    loop {
        let (c, _) = l.accept().await?;
        n += 1;
        let s = TcpStream::connect(&a[2]).await?;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        *inject.lock() = Some(tx.clone());
        tokio::spawn(run(sh.clone(), n, c, s, tx, rx));
    }
}

async fn run(
    sh: Arc<Shared>,
    conn: u64,
    c: TcpStream,
    s: TcpStream,
    tx: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
) {
    let _ = c.set_nodelay(true);
    let _ = s.set_nodelay(true);
    let (mut cr, mut cw) = c.into_split();
    let (mut sr, mut sw) = s.into_split();
    // the session key: set by the c2s side after LOGIN, read by the s2c side
    let session: Arc<Mutex<Option<[u8; 8]>>> = Arc::new(Mutex::new(None));
    let (sh2, sess2) = (sh.clone(), session.clone());
    // c2s writer: plain packets (client or injected) re-encrypted with the proxy's cipher; raw
    // policy bytes come as `<`-prefixed buffers and pass unchanged.
    let (sh3, sess3) = (sh.clone(), session.clone());
    let writer = tokio::spawn(async move {
        let mut enc = SendCipher::default();
        let mut keyed = false;
        while let Some(plain) = rx.recv().await {
            if plain.is_empty() {
                // the client closed: close the upstream side too
                let _ = sw.shutdown().await;
                break;
            }
            if plain.first() == Some(&b'<') {
                if sw.write_all(&plain).await.is_err() {
                    break;
                }
                continue;
            }
            let injected = plain.first() == Some(&0);
            let plain = if injected { plain[1..].to_vec() } else { plain };
            if injected {
                if let Ok(p) = Packet::parse(&plain) {
                    log(&sh3, conn, "inj", &p, &plain, "");
                }
            }
            let out = enc.encrypt(&plain);
            if sw.write_all(&out).await.is_err() {
                break;
            }
            if !keyed {
                if let Some(k) = *sess3.lock() {
                    enc.key = k;
                    keyed = true;
                }
            }
        }
    });
    let up = tokio::spawn(async move {
        let mut f = CryptFramer::default();
        let mut buf = vec![0u8; 16384];
        let mut first = true;
        loop {
            let n = match cr.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            if first && buf[0] == b'<' {
                first = false;
                let _ = tx.send(buf[..n].to_vec());
                continue;
            }
            first = false;
            f.push(&buf[..n]);
            while let Ok(Some(mut p)) = f.next() {
                let raw = p.to_bytes_raw();
                let mut note = String::new();
                if p.code == 1 && sess2.lock().is_none() {
                    let _ = p.read_int();
                    let _ = p.read_int();
                    let mut src = p.read_rest();
                    if src.len() < 128 {
                        let mut v = vec![0u8; 128 - src.len()];
                        v.extend(src);
                        src = v;
                    }
                    if let Ok(d) = sh2.key.decrypt(Pkcs1v15Encrypt, &src) {
                        let mut k = [0u8; 8];
                        k.copy_from_slice(&d[7..15]);
                        f.key = k;
                        *sess2.lock() = Some(k);
                        let text = String::from_utf8_lossy(&d[15..]).into_owned();
                        let user = text.split(',').next().unwrap_or("").to_string();
                        sh2.users.lock().insert(user.clone(), tx.clone());
                        note = format!("login user={user}");
                    } else {
                        note = "login: RSA decrypt failed".into();
                    }
                    // credentials are not logged
                    log(&sh2, conn, "c2s", &p, &raw[..20], &note);
                    let _ = tx.send(raw);
                    continue;
                }
                log(&sh2, conn, "c2s", &p, &raw, &note);
                let _ = tx.send(raw);
            }
        }
        let _ = tx.send(Vec::new());
    });
    let mut f = CryptFramer::default();
    f.max_size = 65535;
    let mut have_key = false;
    let mut buf = vec![0u8; 16384];
    loop {
        let n = match sr.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        if cw.write_all(&buf[..n]).await.is_err() {
            break;
        }
        if buf[0] == b'<' && f.pending() == 0 && !have_key {
            continue;
        }
        if !have_key {
            if let Some(k) = *session.lock() {
                f.key = k;
                have_key = true;
            }
        }
        f.push(&buf[..n]);
        while let Ok(Some(p)) = f.next() {
            let raw = p.to_bytes_raw();
            log(&sh, conn, "s2c", &p, &raw, "");
        }
    }
    up.abort();
    writer.abort();
}
