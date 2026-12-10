//! Game.Server/Battle: BattleMgr.Setup reads battle.xml, BattleMgr.Start connects one
//! FightServerConnector per server (RSA login with the `key` attribute). Phase 1 keeps the links up
//! and logs what Fighting sends; rooms/games over the link are phase 3. A dropped link is
//! reconnected (BattleMgr.AutoReconnect: up to 3 tries per 3 minutes).

use std::sync::Arc;
use std::time::{Duration, Instant};

use ddt_core::packet::Packet;
use parking_lot::Mutex;

use crate::connector::{self, Link};

#[derive(Clone, Debug)]
pub struct BattleServerInfo {
    pub id: i32,
    pub ip: String,
    pub port: u16,
    pub key: String,
}

pub struct BattleServer {
    pub info: BattleServerInfo,
    pub link: Mutex<Option<Arc<Link>>>,
}

impl BattleServer {
    pub fn is_active(&self) -> bool {
        self.link.lock().as_ref().map(|l| l.is_connected()).unwrap_or(false)
    }
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let pat = format!("{name}=\"");
    let i = tag.find(&pat)? + pat.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

/// BattleMgr.Setup: `<list><server id ip port key/>...</list>` in battle.xml (cwd).
pub fn setup() -> Vec<Arc<BattleServer>> {
    let mut list = Vec::new();
    if let Ok(text) = std::fs::read_to_string("battle.xml") {
        for part in text.split('<').skip(1) {
            if !part.starts_with("server") {
                continue;
            }
            let parsed = (|| {
                Some(BattleServerInfo {
                    id: attr(part, "id")?.trim().parse().ok()?,
                    ip: attr(part, "ip")?,
                    port: attr(part, "port")?.trim().parse().ok()?,
                    key: attr(part, "key")?,
                })
            })();
            match parsed {
                Some(info) => {
                    tracing::info!("Battle server {}:{} loaded...", info.ip, info.port);
                    list.push(Arc::new(BattleServer { info, link: Mutex::new(None) }));
                }
                None => tracing::error!("BattleMgr setup error: bad <{}", part.trim()),
            }
        }
    }
    tracing::info!("Total {} battle server loaded.", list.len());
    list
}

/// BattleMgr.Start / BattleServer.Start.
pub fn start(list: &[Arc<BattleServer>]) {
    for (n, s) in list.iter().enumerate() {
        let s = s.clone();
        tokio::spawn(async move { run(n, s).await });
    }
}

async fn run(n: usize, server: Arc<BattleServer>) {
    let mut retries: Vec<Instant> = Vec::new();
    loop {
        let addr = format!("{}:{}", server.info.ip, server.info.port);
        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        // FightServerConnector.OnRecvPacket: the room task handles them in arrival order
        let on_packet: connector::Handler = Arc::new(move |_l: &Arc<Link>, p: Packet| crate::rooms::post(crate::rooms::Msg::Fight(n, p)));
        let r = connector::connect(&format!("battle{}", server.info.id), &addr, server.info.key.clone(), Box::new(Vec::new), on_packet, Box::new(move || {
            let _ = tx.send(());
        }))
        .await;
        match r {
            Ok(link) => {
                *server.link.lock() = Some(link);
                let _ = rx.await;
                crate::rooms::post(crate::rooms::Msg::FightClosed(n));
                tracing::warn!("Disconnect from battle server {}:{}", server.info.ip, server.info.port);
            }
            Err(e) => {
                tracing::error!("Batter server {}:{} can't connected!", server.info.ip, server.info.port);
                tracing::error!("{e}");
            }
        }
        *server.link.lock() = None;
        retries.retain(|t| t.elapsed() < Duration::from_secs(180));
        if retries.len() >= 3 {
            tracing::error!("battle server {addr}: no more retries");
            return;
        }
        retries.push(Instant::now());
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
