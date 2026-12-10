//! The production shell around the core: a tokio TCP listener (Game.Base BaseServer) whose
//! connections feed one **core thread**. The core thread owns every ServerClient, room and game
//! (they are `Rc`, like the single battle thread of the port) and also runs the C# room thread
//! (20 ms, ProxyRoomMgr.RoomThread) and game thread (40 ms, GameMgr.smethod_0) loops.
//!
//! C# runs packet handlers on the I/O thread, the room loop and the game loop on three threads;
//! here they are serialised on one thread in arrival order, which is one of the interleavings the
//! C# server can produce (the handlers that C# runs "directly" still run as soon as the bytes
//! arrive, before the next tick).

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

use rsa::RsaPrivateKey;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::Notify;

use crate::games::game_mgr;
use crate::rooms::proxy_room_mgr;
use crate::server_client::{ServerClient, Transport};

/// What the network tasks tell the core thread.
pub enum CoreEvent {
    /// A socket was accepted and its RSA key made (ServerClient.OnConnect).
    Connect { id: u64, peer: String, key: RsaPrivateKey, tx: UnboundedSender<Option<Vec<u8>>>, closed: Arc<Notify> },
    /// Bytes read from the socket (BaseClient.OnRecv).
    Data { id: u64, bytes: Vec<u8> },
    /// The socket closed (BaseClient.OnDisconnect).
    Closed { id: u64 },
    /// A console command (`list -client|-room|-game`).
    Console(String),
    /// Stop the loops (FightServer.Stop).
    Stop,
}

struct TcpTransport {
    peer: String,
    tx: UnboundedSender<Option<Vec<u8>>>,
}

impl Transport for TcpTransport {
    fn send(&self, bytes: Vec<u8>) {
        let _ = self.tx.send(Some(bytes));
    }
    fn disconnect(&self) {
        let _ = self.tx.send(None);
    }
    fn endpoint(&self) -> String {
        self.peer.clone()
    }
}

/// Accept loop (BaseServer.AcceptAsync): each socket gets a reader and a writer task.
pub async fn listen(listener: TcpListener, core: mpsc::Sender<CoreEvent>) {
    let mut next_id: u64 = 1;
    loop {
        match listener.accept().await {
            Ok((sock, addr)) => {
                let _ = sock.set_nodelay(true);
                let id = next_id;
                next_id += 1;
                tokio::spawn(connection(id, sock, addr.to_string(), core.clone()));
            }
            Err(e) => tracing::error!("accept: {e}"),
        }
    }
}

async fn connection(id: u64, sock: TcpStream, peer: String, core: mpsc::Sender<CoreEvent>) {
    tracing::info!("Incoming connection from {peer}");
    let (mut rd, mut wr) = sock.into_split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Option<Vec<u8>>>();
    let closed = Arc::new(Notify::new());
    {
        let closed = closed.clone();
        tokio::spawn(async move {
            while let Some(m) = rx.recv().await {
                match m {
                    Some(b) => {
                        if wr.write_all(&b).await.is_err() {
                            break;
                        }
                    }
                    None => break,
                }
            }
            let _ = wr.shutdown().await;
            closed.notify_one();
        });
    }
    // ServerClient.OnConnect: `new RSACryptoServiceProvider()` = a fresh 1024-bit key
    let key = match tokio::task::spawn_blocking(|| RsaPrivateKey::new(&mut rand::thread_rng(), 1024)).await {
        Ok(Ok(k)) => k,
        _ => {
            tracing::error!("RSA key generation failed ({peer})");
            return;
        }
    };
    if core.send(CoreEvent::Connect { id, peer: peer.clone(), key, tx, closed: closed.clone() }).is_err() {
        return;
    }
    let mut buf = vec![0u8; 8192];
    loop {
        tokio::select! {
            r = rd.read(&mut buf) => match r {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if core.send(CoreEvent::Data { id, bytes: buf[..n].to_vec() }).is_err() {
                        break;
                    }
                }
            },
            _ = closed.notified() => break,
        }
    }
    tracing::info!("Disconnecting client ({peer})");
    let _ = core.send(CoreEvent::Closed { id });
}

/// The core thread's loop: network events as they come, the room loop every 20 ms and the game
/// loop every 40 ms (with the C# pacing: ticks that fall more than a second behind are dropped
/// with the same warning).
pub fn core_loop(rx: mpsc::Receiver<CoreEvent>) {
    let mut clients: HashMap<u64, Rc<ServerClient>> = HashMap::new();
    let start = game_logic::clock::ticks();
    proxy_room_mgr::start(start);
    game_mgr::start(start);
    let mut next_room = start;
    let mut next_game = start;
    loop {
        let now = game_logic::clock::ticks();
        let next = next_room.min(next_game);
        let ev = if next > now { rx.recv_timeout(Duration::from_millis((next - now) as u64)) } else { rx.try_recv().map_err(|e| match e {
            mpsc::TryRecvError::Empty => mpsc::RecvTimeoutError::Timeout,
            mpsc::TryRecvError::Disconnected => mpsc::RecvTimeoutError::Disconnected,
        }) };
        match ev {
            Ok(CoreEvent::Connect { id, peer, key, tx, closed: _ }) => {
                let c = ServerClient::new(id as i32, Box::new(TcpTransport { peer, tx }));
                c.on_connect(key);
                clients.insert(id, c);
            }
            Ok(CoreEvent::Data { id, bytes }) => {
                dump_received(id, &bytes);
                if let Some(c) = clients.get(&id).cloned() {
                    c.receive(&bytes);
                }
            }
            Ok(CoreEvent::Closed { id }) => {
                if let Some(c) = clients.remove(&id) {
                    c.on_disconnect();
                }
            }
            Ok(CoreEvent::Console(cmd)) => console_command(&cmd, &clients),
            Ok(CoreEvent::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        let now = game_logic::clock::ticks();
        if next_room <= now {
            proxy_room_mgr::room_tick(now);
            next_room += proxy_room_mgr::THREAD_INTERVAL;
            if now - next_room > 1000 {
                tracing::warn!("Room Mgr is delay {} ms!", next_room - now);
                next_room += 1000;
            }
        }
        if next_game <= now {
            game_mgr::game_tick(now);
            next_game += game_mgr::THREAD_INTERVAL;
            if now - next_game > 1000 {
                tracing::warn!("Room Mgr is delay {} ms!", next_game - now);
                next_game += 1000;
            }
        }
    }
    // FightServer.Stop: GameMgr.Stop, ProxyRoomMgr.Stop, then every client is disconnected
    game_mgr::stop();
    proxy_room_mgr::stop();
    for c in clients.values() {
        c.disconnect();
    }
}

/// Fighting.Service/Action/ConsoleStart.cs:45-127 `list -client|-room|-game`.
fn console_command(cmd: &str, clients: &HashMap<u64, Rc<ServerClient>>) {
    match cmd.trim() {
        "list -client" => {
            println!("server client list:");
            for c in clients.values() {
                println!("{c}");
            }
            println!("-------------------------------");
        }
        "list -room" => {
            println!("room list:");
            for r in proxy_room_mgr::get_all_room() {
                println!("{r}");
            }
            println!("-------------------------------");
        }
        "list -game" => {
            println!("game list:");
            for g in game_mgr::get_games() {
                println!("Id:{} State:{}", g.id(), g.game_state().0);
            }
            println!("-------------------------------");
        }
        other => println!("unknown command: {other}"),
    }
}

/// Test hook: with DDT_FIGHT_DUMP=<file>, every chunk read from a Road / RingStation link is
/// appended as "<connection> <hex>" (to compare what two Road implementations send).
fn dump_received(id: u64, bytes: &[u8]) {
    use std::io::Write;
    static PATH: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(path) = PATH.get_or_init(|| std::env::var("DDT_FIGHT_DUMP").ok().filter(|s| !s.is_empty())) else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let _ = writeln!(f, "{id} {hex}");
    }
}
