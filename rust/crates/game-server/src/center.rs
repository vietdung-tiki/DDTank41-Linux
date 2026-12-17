//! Game.Server/LoginServerConnector.cs: Road's link to Center. Ported: the RSA login (+ listen
//! address), AllowUserLogin (3), KitoffPlayer (2), UserOffline (4), UserOnline (5) and the senders
//! login needs. Every other Center packet is logged at debug level and ignored (phase 1).

use std::net::Ipv4Addr;
use std::sync::Arc;

use ddt_core::packet::Packet;

use crate::connector::{self, Link};
use crate::out;
use crate::world::World;

/// GameServer.InitLoginServer: connect, `{serverId},{serverName}` as the login key.
pub async fn init_login_server(world: &Arc<World>) -> bool {
    let cfg = &world.config;
    let addr = format!("{}:{}", cfg.login_server_ip, cfg.login_server_port);
    let key = format!("{},{}", cfg.server_id, cfg.server_name);
    let (ip, port) = (cfg.ip.clone(), cfg.port);
    let after = Box::new(move || {
        // SendListenIPPort(IPAddress.Parse(Configuration.Ip), Configuration.Port): code 240
        let mut p = Packet::new(240);
        let a: Ipv4Addr = ip.trim().parse().unwrap_or(Ipv4Addr::UNSPECIFIED);
        p.write(&a.octets());
        p.write_int(port as i32);
        vec![p]
    });
    let w = world.clone();
    let on_packet: connector::Handler = Arc::new(move |_l: &Arc<Link>, p: Packet| {
        let w = w.clone();
        // OnRecvPacket: ThreadPool.QueueUserWorkItem(AsynProcessPacket)
        tokio::spawn(async move { process(&w, p).await });
    });
    let on_close = Box::new(|| {
        // GameServer.loginServer_Disconnected stops the server (and retries a restart); here the
        // process exits so the container's start.sh restarts every service.
        tracing::error!("Center Server Disconnect! Stopping Server");
        std::process::exit(1);
    });
    match connector::connect("center", &addr, key, after, on_packet, on_close).await {
        Ok(link) => {
            *world.center.lock() = Some(link);
            true
        }
        Err(e) => {
            tracing::error!("Login To CenterServer {addr}: {e}");
            false
        }
    }
}

async fn process(world: &Arc<World>, mut p: Packet) {
    let r: anyhow::Result<()> = async {
        match p.code {
            2 => {
                // HandleKitoffPlayer
                let id = p.read_int()?;
                let c = world.players.lock().get(&id).cloned();
                match c {
                    Some(c) => {
                        let msg = p.read_string()?;
                        out::send_kitoff(&c, &msg);
                        c.disconnect();
                    }
                    None => send_user_offline(world, id, 0),
                }
            }
            3 => handle_allow_user_login(world, &mut p).await?,
            4 => {
                // HandleUserOffline
                let n = p.read_int()?;
                for _ in 0..n {
                    let id = p.read_int()?;
                    let consortia = p.read_int()?;
                    let waiting = world.login.lock().get(&id).map(|c| c.is_connected()).unwrap_or(false);
                    if waiting {
                        send_allow_user_login(world, id);
                    }
                    // WorldMgr.OnPlayerOffline
                    crate::social::change_player_state(world, id, 0, consortia);
                }
            }
            5 => {
                // HandleUserOnline: the player went online elsewhere
                let n = p.read_int()?;
                for _ in 0..n {
                    let id = p.read_int()?;
                    let consortia = p.read_int()?;
                    // LoginMgr.ClearLoginPlayer(id): a client waiting here is kicked
                    let waiting = world.login.lock().remove(&id);
                    if let Some(c) = waiting {
                        out::send_kitoff(&c, &world.lang.t("Game.Server.LoginNext", &[]));
                        c.disconnect();
                    }
                    let online = world.players.lock().get(&id).cloned();
                    if let Some(c) = online {
                        tracing::error!("Player hang in server!!!");
                        out::send_kitoff(&c, &world.lang.t("Game.Server.LoginNext", &[]));
                        c.disconnect();
                    }
                    // WorldMgr.OnPlayerOnline
                    crate::social::change_player_state(world, id, 1, consortia);
                }
            }
            117 => {
                // HandleMailResponse: the packet as it came, to the player
                let id = p.read_int()?;
                let c = world.players.lock().get(&id).cloned();
                if let Some(c) = c {
                    c.send(&mut p);
                }
            }
            // HandleSystemNotice / HandleBigBugle: the packet to every player
            10 | 72 | 73 => {
                for (_, c) in world.players_snapshot() {
                    c.send(&mut p.clone());
                }
            }
            79 | 80 | 81 | 82 | 83 | 85 => crate::world_boss::center_packet(world, p.code, &mut p).await?,
            19 => crate::consortia::center_chat(world, &mut p)?,
            37 => crate::social::center_chat_personal(world, &mut p)?,
            38 => {
                // HandleSysMess
                if p.read_int()? == 1 {
                    let id = p.read_int()?;
                    let text = p.read_string()?;
                    if let Some(c) = world.client_of(id) {
                        out::send_message(&c, 3, &world.lang.t("LoginServerConnector.HandleSysMess.Msg1", &[&text]));
                    }
                }
            }
            128 => crate::consortia::center_response(world, &mut p).await?,
            130 => crate::consortia::center_create(&mut p)?,
            160 => {
                // HandleFriend: 165 friend state, 166 friend response (to the player named)
                match p.read_byte()? {
                    165 => {
                        let state = p.read_int()?;
                        let consortia = p.read_int()?;
                        crate::social::change_player_state(world, p.client_id, state, consortia);
                    }
                    166 => {
                        let id = p.read_int()?;
                        if let Some(c) = world.client_of(id) {
                            c.send(&mut p);
                        }
                    }
                    _ => {}
                }
            }
            code => tracing::debug!("center packet {code} ignored (len {})", p.len()),
        }
        Ok(())
    }
    .await;
    if let Err(e) = r {
        tracing::error!("LoginServerConnector packet {}: {e:#}", p.code);
    }
}

/// HandleAllowUserLogin: Center answered code 3 (player id, allowed).
async fn handle_allow_user_login(world: &Arc<World>, p: &mut Packet) -> anyhow::Result<()> {
    let id = p.read_int()?;
    if !p.read_bool()? {
        return Ok(());
    }
    // LoginMgr.LoginClient
    let client = world.login.lock().remove(&id);
    let player = client.as_ref().and_then(|c| c.player());
    match (client, player) {
        (Some(c), Some(pl)) => {
            match crate::player::login(world, &c, &pl).await {
                Some(consortia) => {
                    send_user_online(world, id, consortia);
                    // WorldMgr.OnPlayerOnline
                    crate::social::change_player_state(world, id, 1, consortia);
                }
                None => {
                    c.disconnect();
                    send_user_offline(world, id, 0);
                }
            }
        }
        _ => send_user_offline(world, id, 0),
    }
    Ok(())
}

/// SendAllowUserLogin: code 3.
pub fn send_allow_user_login(world: &World, id: i32) {
    let mut p = Packet::new(3);
    p.write_int(id);
    world.send_center(&mut p);
}

/// SendUserOffline(playerid, consortiaID): code 4 with one entry.
pub fn send_user_offline(world: &World, id: i32, consortia_id: i32) {
    let mut p = Packet::new(4);
    p.write_int(1);
    p.write_int(id);
    p.write_int(consortia_id);
    world.send_center(&mut p);
}

/// SendUserOnline(playerid, consortiaID): code 5 with one entry.
pub fn send_user_online(world: &World, id: i32, consortia_id: i32) {
    let mut p = Packet::new(5);
    p.write_int(1);
    p.write_int(id);
    p.write_int(consortia_id);
    world.send_center(&mut p);
}

/// SendPingCenter: code 12 with the number of players online.
pub fn send_ping_center(world: &World) {
    let n = world.players.lock().len();
    let mut p = Packet::new(12);
    p.write_int(n as i32);
    world.send_center(&mut p);
}
