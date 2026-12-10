//! Game.Server GameClient over Game.Base BaseClient/StreamProcessor: one socket of a game client.
//! Both directions are encrypted (Encryted = true) with StreamProcessor.KEY until the LOGIN packet
//! hands over the session key; a first read starting with '<' before any packet gets the Flash
//! policy file. Packets go through PacketProcessor: LOGIN (1), the ping answer (4) and the hall
//! handlers of `handlers.rs`; any other code is logged and ignored, as C# ignores codes without a
//! handler.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use ddt_core::packet::{CryptFramer, Packet, SendCipher};
use parking_lot::Mutex;
use rsa::Pkcs1v15Encrypt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::UnboundedSender;

use crate::out;
use crate::player::GamePlayer;
use crate::world::World;

/// GameClient.POLICY.
const POLICY: &[u8] = b"<?xml version=\"1.0\"?><!DOCTYPE cross-domain-policy SYSTEM \"http://www.adobe.com/xml/dtds/cross-domain-policy.dtd\"><cross-domain-policy><allow-access-from domain=\"*\" to-ports=\"*\" /></cross-domain-policy>\0";

enum Out {
    /// A packet (plain bytes, header written): encrypted on the way out.
    Pkt(Vec<u8>),
    /// Bytes sent as they are (the policy file: m_sock.Send).
    Raw(Vec<u8>),
    /// BaseClient.setKey for the send direction (keeps its place among the packets).
    Key([u8; 8]),
    Close,
}

pub struct ClientHandle {
    pub id: u64,
    pub peer: String,
    tx: UnboundedSender<Out>,
    connected: AtomicBool,
    pub player: Mutex<Option<Arc<GamePlayer>>>,
    /// GameClient.m_pingTime (ticks of the last read).
    pub ping_time: AtomicU64,
}

impl ClientHandle {
    pub fn send(&self, p: &mut Packet) {
        if self.connected.load(Ordering::Relaxed) {
            let _ = self.tx.send(Out::Pkt(p.to_bytes()));
        }
    }

    pub fn disconnect(&self) {
        if self.connected.swap(false, Ordering::Relaxed) {
            let _ = self.tx.send(Out::Close);
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    pub fn player(&self) -> Option<Arc<GamePlayer>> {
        self.player.lock().clone()
    }

    pub fn account(&self) -> Option<String> {
        self.player().map(|p| p.account.clone())
    }
}

impl std::fmt::Display for ClientHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let nick = self.player().and_then(|p| p.nick_name()).unwrap_or_else(|| "null".into());
        write!(f, " pakLib:Game.Server.Packets.AbstractPacketLib IP:{} char:{nick}", self.peer)
    }
}

/// BaseServer accept loop.
pub async fn listen(world: Arc<World>, listener: TcpListener) {
    let next = AtomicU64::new(1);
    loop {
        match listener.accept().await {
            Ok((sock, addr)) => {
                let id = next.fetch_add(1, Ordering::Relaxed);
                tokio::spawn(run(world.clone(), id, sock, addr.to_string()));
            }
            Err(e) => tracing::error!("accept: {e}"),
        }
    }
}

fn ticks() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

async fn run(world: Arc<World>, id: u64, sock: TcpStream, peer: String) {
    tracing::info!("Incoming connection from {peer}");
    let _ = sock.set_nodelay(true);
    let (mut rd, mut wr) = sock.into_split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Out>();
    let client = Arc::new(ClientHandle {
        id,
        peer: peer.clone(),
        tx,
        connected: AtomicBool::new(true),
        player: Mutex::new(None),
        ping_time: AtomicU64::new(ticks()),
    });
    let closed = Arc::new(tokio::sync::Notify::new());
    {
        let closed = closed.clone();
        tokio::spawn(async move {
            let mut cipher = SendCipher::default();
            while let Some(m) = rx.recv().await {
                let r = match m {
                    Out::Pkt(b) => wr.write_all(&cipher.encrypt(&b)).await,
                    Out::Raw(b) => wr.write_all(&b).await,
                    Out::Key(k) => {
                        cipher.key = k;
                        Ok(())
                    }
                    Out::Close => break,
                };
                if r.is_err() {
                    break;
                }
            }
            let _ = wr.shutdown().await;
            closed.notify_one();
        });
    }
    let mut framer = CryptFramer::default();
    let mut processor = false;
    let mut buf = vec![0u8; 8192];
    'read: loop {
        let n = tokio::select! {
            r = rd.read(&mut buf) => match r {
                Ok(0) | Err(_) => break,
                Ok(n) => n,
            },
            _ = closed.notified() => break,
        };
        client.ping_time.store(ticks(), Ordering::Relaxed);
        if !processor && buf[0] == b'<' {
            let _ = client.tx.send(Out::Raw(POLICY.to_vec()));
            continue;
        }
        framer.push(&buf[..n]);
        loop {
            match framer.next() {
                Ok(Some(pkg)) => {
                    processor = true;
                    handle_packet(&world, &client, &mut framer, pkg).await;
                    if !client.is_connected() {
                        break 'read;
                    }
                }
                Ok(None) => break,
                // a bad length drops the buffer; GameClient is not Strict, so it stays connected
                Err(_) => break,
            }
        }
    }
    client.disconnect();
    on_disconnect(&world, &client).await;
    tracing::info!("Disconnecting client ({peer})");
}

/// GameClient.OnDisconnect: LoginMgr.ClearLoginPlayer, GamePlayer.Quit (saves the player).
async fn on_disconnect(world: &Arc<World>, client: &Arc<ClientHandle>) {
    let player = client.player.lock().take();
    if let Some(p) = player {
        world.login_clear(p.id, client);
        p.quit(world).await;
    }
}

/// PacketProcessor.HandlePacket.
async fn handle_packet(world: &Arc<World>, client: &Arc<ClientHandle>, framer: &mut CryptFramer, mut pkg: Packet) {
    // GameClient.OnRecvPacket: a logged-in player's packets carry his id (echoed by the handlers
    // that answer with packet.Clone())
    if let Some(p) = client.player() {
        pkg.client_id = p.id;
    }
    match pkg.code {
        1 => {
            if let Err(e) = user_login(world, client, framer, &mut pkg).await {
                // UserLoginHandler's catch
                out::send_kitoff(client, &world_lang(world, "UserLoginHandler.ServerError"));
                client.disconnect();
                tracing::error!("UserLoginHandler.ServerError: {e:#}");
            }
        }
        // PingTimeCallBackHandler: PingTime = now - PingStart
        4 => {
            if let Some(p) = client.player() {
                p.ping_answered();
            }
        }
        code => match crate::handlers::handle(world, client, &mut pkg).await {
            Ok(true) => {}
            Ok(false) => {
                if client.player().is_some() {
                    tracing::debug!("unhandled client packet {code} (len {}) from {}", pkg.len(), client.peer);
                }
            }
            // PacketProcessor.HandlePacket logs a handler exception and keeps the client
            Err(e) => tracing::error!("packet {code} from {}: {e:#}", client.peer),
        },
    }
}

fn world_lang(world: &World, key: &str) -> String {
    world.lang.t(key, &[])
}

/// Game.Server/Packets/Client/UserLoginHandler.cs.
async fn user_login(world: &Arc<World>, client: &Arc<ClientHandle>, framer: &mut CryptFramer, pkg: &mut Packet) -> anyhow::Result<()> {
    if client.player().is_some() {
        return Ok(());
    }
    let version = pkg.read_int()?;
    let client_type = pkg.read_int()?;
    if client_type == 69 {
        return Ok(());
    }
    let mut src = pkg.read_rest();
    // as3crypto drops leading zero bytes: pad back to the key size
    let key_bytes = 128;
    if src.len() < key_bytes {
        let mut padded = vec![0u8; key_bytes - src.len()];
        padded.extend(src);
        src = padded;
    }
    let src = match world.rsa.decrypt(Pkcs1v15Encrypt, &src) {
        Ok(s) if s.len() >= 15 => s,
        r => {
            out::send_kitoff(client, &world_lang(world, "UserLoginHandler.RsaCryptorError"));
            client.disconnect();
            tracing::error!("RsaCryptor: {:?}", r.err());
            return Ok(());
        }
    };
    let mut key = [0u8; 8];
    key.copy_from_slice(&src[7..15]);
    // setKey: both directions
    framer.key = key;
    let _ = client.tx.send(Out::Key(key));
    let text = String::from_utf8_lossy(&src[15..]).into_owned();
    let temp: Vec<&str> = text.split(',').collect();
    if temp.len() != 2 {
        out::send_kitoff(client, &world_lang(world, "UserLoginHandler.LoginError"));
        client.disconnect();
        return Ok(());
    }
    let (user, pass) = (temp[0].to_string(), temp[1].to_string());
    if world.login_contains_account(&user) {
        out::send_kitoff(client, &world_lang(world, "UserLoginHandler.LoginError"));
        client.disconnect();
        return Ok(());
    }
    // BaseInterface.LoginGame: Center's ValidateLoginAndGetID (errors give null)
    let r = ddt_core::web::center::validate_login_and_get_id(&world.http, &world.settings, &user, &pass, world.config.area_id).await;
    let (id, is_first) = match r {
        Ok(Some((id, first))) if id != 0 => (id, first),
        other => {
            if let Err(e) = other {
                tracing::error!("LoginGame: {e:#}");
            }
            // "{0} Login with {1} OverTime....": the C# prints the password; not here
            println!("{user} Login OverTime....");
            out::send_kitoff(client, &world_lang(world, "UserLoginHandler.OverTime"));
            client.disconnect();
            return Ok(());
        }
    };
    if id == -2 {
        out::send_kitoff(client, &world_lang(world, "UserLoginHandler.Forbid"));
        client.disconnect();
        println!("{user} Forbid!");
        return Ok(());
    }
    if is_first {
        out::send_kitoff(client, &world_lang(world, "UserLoginHandler.Register"));
        client.disconnect();
        return Ok(());
    }
    let player = Arc::new(GamePlayer::new(id, user.clone(), version, Arc::downgrade(client)));
    // client.Player = ...: a previous player of this client quits
    let old = client.player.lock().replace(player);
    if let Some(o) = old {
        o.quit(world).await;
    }
    world.login_add(id, client.clone());
    crate::center::send_allow_user_login(world, id);
    println!("Tai Khoan {user} login Game ....");
    Ok(())
}
