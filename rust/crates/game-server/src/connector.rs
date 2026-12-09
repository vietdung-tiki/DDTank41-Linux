//! Game.Base BaseConnector as Road uses it for Center (LoginServerConnector) and Fighting
//! (FightServerConnector): a plain (unencrypted) Game.Base link. The server opens with its RSA
//! public key (code 0: 128-byte modulus, then the exponent); the connector answers with its login
//! key encrypted with it (code 1, SendRSALogin), then whatever HandleRSAKey sends next.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::Result;
use ddt_core::packet::{Framer, Packet};
use rsa::{BigUint, Pkcs1v15Encrypt, RsaPublicKey};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedSender;

pub struct Link {
    pub name: String,
    tx: UnboundedSender<Vec<u8>>,
    connected: AtomicBool,
}

impl Link {
    pub fn send(&self, p: &mut Packet) {
        let _ = self.tx.send(p.to_bytes());
    }
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }
}

pub type Handler = Arc<dyn Fn(&Arc<Link>, Packet) + Send + Sync>;

/// HandleRSAKey + SendRSALogin: code 1 with `key` encrypted (PKCS#1 v1.5) with the server's key.
fn rsa_login(pkg: &mut Packet, key: &str) -> Result<Packet> {
    let m = pkg.read_bytes(128)?;
    let e = pkg.read_rest();
    let pk = RsaPublicKey::new(BigUint::from_bytes_be(&m), BigUint::from_bytes_be(&e))?;
    let enc = pk.encrypt(&mut rand::thread_rng(), Pkcs1v15Encrypt, key.as_bytes())?;
    let mut p = Packet::new(1);
    p.write(&enc);
    Ok(p)
}

/// BaseConnector.Connect: opens the socket (false when it fails) and starts the receive loop.
/// `after_login` builds what HandleRSAKey sends after the RSA login; `on_packet` gets every other
/// packet (in arrival order, on the link's task); `on_close` runs once when the socket closes.
pub async fn connect(
    name: &str,
    addr: &str,
    login_key: String,
    after_login: Box<dyn Fn() -> Vec<Packet> + Send + Sync>,
    on_packet: Handler,
    on_close: Box<dyn FnOnce() + Send>,
) -> Result<Arc<Link>> {
    let sock = TcpStream::connect(addr).await?;
    let _ = sock.set_nodelay(true);
    let (mut rd, mut wr) = sock.into_split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    let link = Arc::new(Link { name: name.to_string(), tx, connected: AtomicBool::new(true) });
    tokio::spawn(async move {
        while let Some(b) = rx.recv().await {
            if wr.write_all(&b).await.is_err() {
                break;
            }
        }
    });
    let l = link.clone();
    tokio::spawn(async move {
        let mut framer = Framer::default();
        let mut buf = vec![0u8; 8192];
        'outer: loop {
            let n = match rd.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            };
            match framer.push(&buf[..n]) {
                Ok(pkts) => {
                    for mut p in pkts {
                        if p.code == 0 {
                            match rsa_login(&mut p, &login_key) {
                                Ok(mut r) => {
                                    l.send(&mut r);
                                    for mut q in after_login() {
                                        l.send(&mut q);
                                    }
                                }
                                Err(e) => tracing::error!("{}: RSA login failed: {e:#}", l.name),
                            }
                            continue;
                        }
                        on_packet(&l, p);
                    }
                }
                // Strict connector: a bad length disconnects
                Err(_) => break 'outer,
            }
        }
        l.connected.store(false, Ordering::Relaxed);
        on_close();
    });
    Ok(link)
}
