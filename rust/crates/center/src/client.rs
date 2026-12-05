//! ServerClient: one game server's TCP connection (BaseServer accepts, BaseClient reads, the
//! StreamProcessor frames) and its packet handlers.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use anyhow::Result;
use ddt_core::packet::{Framer, Packet};
use rsa::traits::PublicKeyParts;
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::server::{Center, Client, Consortia, PlayerState, RankingPerson};

pub async fn listen(center: Arc<Center>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((sock, addr)) => {
                let _ = sock.set_nodelay(true);
                tokio::spawn(run(center.clone(), sock, addr.to_string()));
            }
            Err(e) => tracing::error!("accept: {e}"),
        }
    }
}

async fn run(center: Arc<Center>, sock: TcpStream, peer: String) {
    tracing::info!("Incoming connection from {peer}");
    let (mut rd, mut wr) = sock.into_split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
    let id = center.next_client.fetch_add(1, Ordering::Relaxed);
    let client = Arc::new(Client::new(id, peer.clone(), tx));
    center.clients.lock().push(client.clone());
    let writer = tokio::spawn(async move {
        while let Some(b) = rx.recv().await {
            if wr.write_all(&b).await.is_err() {
                break;
            }
        }
    });

    // OnConnect: a fresh RSA key; the game server answers with its login, encrypted with it.
    match tokio::task::spawn_blocking(|| RsaPrivateKey::new(&mut rand::thread_rng(), 1024)).await {
        Ok(Ok(key)) => {
            let mut pkg = Packet::new(0);
            pkg.write(&key.n().to_bytes_be());
            pkg.write(&key.e().to_bytes_be());
            *client.rsa.lock() = Some(key);
            client.send(&mut pkg);
        }
        _ => tracing::error!("RSA key generation failed"),
    }

    let mut framer = Framer::default();
    let mut buf = vec![0u8; 8192];
    loop {
        let n = match rd.read(&mut buf).await {
            Ok(0) | Err(_) => {
                tracing::info!("Disconnecting client ({peer}), received bytes=0");
                break;
            }
            Ok(n) => n,
        };
        match framer.push(&buf[..n]) {
            Ok(pkts) => {
                for p in pkts {
                    if let Err(e) = on_packet(&center, &client, p).await {
                        tracing::error!("HandlePacket(pak): {e}");
                    }
                    if client.closed.load(Ordering::Relaxed) {
                        break;
                    }
                }
            }
            Err(_) => {
                if client.strict.load(Ordering::Relaxed) {
                    break;
                }
            }
        }
        if client.closed.load(Ordering::Relaxed) {
            break;
        }
    }
    client.closed.store(true, Ordering::Relaxed);
    writer.abort();
    on_disconnect(&center, &client);
}

/// OnDisconnect: the server's players go offline everywhere, its ServerInfo is free again.
fn on_disconnect(center: &Arc<Center>, client: &Arc<Client>) {
    center.clients.lock().retain(|c| c.id != client.id);
    *client.rsa.lock() = None;
    let ids: Vec<i32> = {
        let mut st = center.state.lock();
        let ids: Vec<i32> = st.players.values().filter(|p| p.server == Some(client.id)).map(|p| p.id).collect();
        for id in &ids {
            st.players.shift_remove(id);
        }
        if let Some(sid) = client.server_id.lock().take() {
            if let Some(s) = st.servers.iter_mut().find(|s| s.id == sid) {
                s.state = 1;
                s.online = 0;
            }
        }
        ids
    };
    // SendUserOffline: code 4 in batches of 100, to this server (gone) and the others.
    for chunk in ids.chunks(100) {
        let mut pkg = Packet::new(4);
        pkg.write_int(chunk.len() as i32);
        for id in chunk {
            pkg.write_int(*id);
            pkg.write_int(0);
        }
        center.send_to_all(&mut pkg, Some(client.id));
    }
}

fn disconnect(client: &Client) {
    client.closed.store(true, Ordering::Relaxed);
}

async fn on_packet(center: &Arc<Center>, c: &Arc<Client>, mut pkg: Packet) -> Result<()> {
    let me = Some(c.id);
    match pkg.code {
        1 => handle_login(center, c, &mut pkg)?,
        3 => {
            // HandleUserLogin: LoginMgr.TryLoginPlayer, answer code 3.
            let id = pkg.read_int()?;
            let mut kick = None;
            let allow = {
                let mut st = center.state.lock();
                match st.players.get_mut(&id) {
                    Some(p) if p.server.is_none() => {
                        p.server = Some(c.id);
                        p.state = PlayerState::Logining;
                        true
                    }
                    Some(p) => {
                        if p.state == PlayerState::Play {
                            kick = p.server;
                        }
                        false
                    }
                    None => false,
                }
            };
            if let Some(other) = kick.and_then(|s| center.client(s)) {
                center.send_kitoff_user(&other, id, None);
            }
            let mut r = Packet::new(3);
            r.write_int(id);
            r.write_bool(allow);
            c.send(&mut r);
        }
        4 => {
            // HandleUserOffline, then forwarded to every server (this one too).
            let n = pkg.read_int()?;
            for _ in 0..n {
                let id = pkg.read_int()?;
                pkg.read_int()?;
                let mut st = center.state.lock();
                if let Some(p) = st.players.get_mut(&id) {
                    if p.server == Some(c.id) {
                        p.server = None;
                        p.state = PlayerState::NotLogin;
                    }
                }
            }
            center.send_to_all(&mut pkg, None);
        }
        5 => {
            let n = pkg.read_int()?;
            for _ in 0..n {
                let id = pkg.read_int()?;
                pkg.read_int()?;
                let mut st = center.state.lock();
                if let Some(p) = st.players.get_mut(&id) {
                    p.server = Some(c.id);
                    p.state = PlayerState::Play;
                }
            }
            center.send_to_all(&mut pkg, me);
        }
        6 => {
            // HandleQuestUserState: code 6 (client id = player) with whether the player is on a server.
            let id = pkg.read_int()?;
            let online = center.state.lock().players.get(&id).map(|p| p.server.is_some()).unwrap_or(false);
            let mut r = Packet::with_client(6, id);
            r.write_bool(online);
            c.send(&mut r);
        }
        10 | 19 | 72 | 73 | 160 => {
            // ItemStrengthen, ChatScene (only type 3, consortia chat), big bugles, friends.
            if pkg.code == 19 && pkg.read_byte()? != 3 {
                return Ok(());
            }
            center.send_to_all(&mut pkg, me);
        }
        11 => {
            let ty = pkg.read_int()?;
            let n = pkg.read_int()?;
            let ok = pkg.read_bool()?;
            println!("{n} {ty} is reload {}", if ok { "succeed!" } else { "fail" });
        }
        12 => {
            // HandlePing: Info.Online and its state.
            let online = pkg.read_int()?;
            let sid = *c.server_id.lock();
            if let Some(sid) = sid {
                let mut st = center.state.lock();
                if let Some(s) = st.servers.iter_mut().find(|s| s.id == sid) {
                    s.online = online;
                    s.state = if online >= s.total {
                        5
                    } else if online as f64 > s.total as f64 * 0.5 {
                        4
                    } else {
                        2
                    };
                }
            }
        }
        13 | 14 => {
            // UpdatePlayerState / MarryRoomInfoToPlayer: to the player's server.
            let id = pkg.read_int()?;
            let sid = center.state.lock().players.get(&id).and_then(|p| p.server);
            if let Some(t) = sid.and_then(|s| center.client(s)) {
                t.send(&mut pkg);
            }
        }
        15 => {
            let n = pkg.read_int()?;
            if pkg.read_bool()? {
                println!("{n}  begin stoping !");
            } else {
                println!("{n}  is stoped !");
            }
        }
        37 | 158 => center.send_to_all(&mut pkg, None),
        81 | 86 => {
            if pkg.code == 81 {
                let damage = pkg.read_int()?;
                let honor = pkg.read_int()?;
                let name = pkg.read_string()?;
                let mut st = center.state.lock();
                if let Some(w) = st.world.as_mut() {
                    let next = w.rank.len() as i32 + 1;
                    let e = w.rank.entry(name.clone()).or_insert(RankingPerson { id: next, name, ..Default::default() });
                    e.damage += damage;
                    e.honor += honor;
                }
            }
            send_update_rank(center, false);
        }
        82 => {
            if let Some(w) = center.state.lock().world.as_mut() {
                w.fight_over = true;
            }
            center.send_to_all(&mut Packet::new(82), None);
        }
        83 => {
            if let Some(w) = center.state.lock().world.as_mut() {
                w.room_close = true;
            }
            let mut r = Packet::new(83);
            r.write_byte(0);
            center.send_to_all(&mut r, None);
        }
        84 => {
            let n = pkg.read_int()?;
            let (max, cur) = {
                let mut st = center.state.lock();
                let w = st.world.as_mut().ok_or_else(|| anyhow::anyhow!("WorldMgr not started"))?;
                if n > 0 && w.current_blood > 0 {
                    w.current_blood -= n;
                }
                (crate::server::MAX_BLOOD, w.current_blood)
            };
            let mut r = Packet::new(79);
            r.write_long(max as i64);
            r.write_long(cur as i64);
            center.send_to_all(&mut r, None);
        }
        85 => {
            let name = pkg.read_string()?;
            let found = center.state.lock().world.as_ref().and_then(|w| w.rank.get(&name).cloned());
            if let Some(p) = found {
                let mut r = Packet::new(85);
                r.write_string(&name);
                r.write_int(p.damage);
                r.write_int(p.honor);
                center.send_to_all(&mut r, None);
            }
        }
        117 => {
            // HandleMailResponse: to the player's server.
            let id = pkg.read_int()?;
            let sid = center.state.lock().players.get(&id).and_then(|p| p.server);
            if let Some(t) = sid.and_then(|s| center.client(s)) {
                t.send(&mut pkg);
            }
        }
        128 => {
            pkg.read_byte()?;
            center.send_to_all(&mut pkg, None);
        }
        130 => {
            pkg.read_int()?;
            pkg.read_int()?;
            center.send_to_all(&mut pkg, None);
        }
        156 => {
            pkg.read_int()?;
            pkg.read_int()?;
            pkg.read_int()?;
        }
        178 => {
            // HandleMacroDrop: drops the server made, taken from the counts.
            let n = pkg.read_int()?;
            let mut items = Vec::new();
            for _ in 0..n {
                items.push((pkg.read_int()?, pkg.read_int()?));
            }
            let mut st = center.state.lock();
            for (id, count) in items {
                if let Some(d) = st.drops.iter_mut().find(|d| d.id == id) {
                    if d.count > 0 {
                        d.count -= count;
                    }
                }
            }
            drop(st);
            c.need_sync_macro_drop.store(true, Ordering::Relaxed);
        }
        180 => consortia_boss_add(center, &mut pkg)?,
        181 => {
            let id = pkg.read_int()?;
            let damage = pkg.read_int()?;
            let richer = pkg.read_int()?;
            let honor = pkg.read_int()?;
            let name = pkg.read_string()?;
            let user_id = pkg.read_int()?;
            let mut st = center.state.lock();
            if let Some(cs) = st.consortia.get_mut(&id) {
                let list = cs.rank_list.get_or_insert_with(Default::default);
                if let Some(p) = list.get_mut(&name) {
                    p.total_damage += damage;
                    p.damage += richer;
                    p.honor += honor;
                } else {
                    let next = list.len() as i32 + 1;
                    list.insert(name.clone(), RankingPerson { id: next, name, user_id, total_damage: damage, damage: richer, honor });
                }
            }
        }
        182 => {
            let id = pkg.read_int()?;
            let riches = pkg.read_int()?;
            let code = {
                let mut st = center.state.lock();
                match st.consortia.get_mut(&id) {
                    Some(cs) if cs.extend_available_num <= 0 => Some(184),
                    Some(cs) => {
                        cs.extend_available_num -= 1;
                        cs.end_time += chrono::Duration::minutes(10);
                        cs.riches = riches;
                        Some(182)
                    }
                    None => None,
                }
            };
            if let Some(code) = code {
                send_consortia_boss_info(center, id, code);
            }
        }
        183 => {
            let id = pkg.read_int()?;
            let boss_state = pkg.read_byte()? as i32;
            let end_time = pkg.read_datetime()?;
            let last_open = pkg.read_datetime()?;
            let max_blood = pkg.read_int()? as i64;
            let exists = {
                let mut st = center.state.lock();
                match st.consortia.get_mut(&id) {
                    Some(cs) => {
                        cs.boss_state = boss_state;
                        cs.end_time = end_time;
                        cs.last_open_boss = last_open;
                        cs.max_blood = max_blood;
                        cs.total_all_member_dame = 0;
                        true
                    }
                    None => false,
                }
            };
            if exists {
                send_consortia_boss_info(center, id, 183);
            }
        }
        184 => {
            let id = pkg.read_int()?;
            let code = {
                let mut st = center.state.lock();
                match st.consortia.get_mut(&id) {
                    None => None,
                    Some(cs) if cs.boss_state == 2 && cs.send_to_client => {
                        let code = if cs.is_boss_die { 188 } else { 187 };
                        Some((code, true))
                    }
                    Some(_) => Some((184, false)),
                }
            };
            if let Some((code, clear)) = code {
                send_consortia_boss_info(center, id, code);
                if clear {
                    if let Some(cs) = center.state.lock().consortia.get_mut(&id) {
                        cs.send_to_client = false;
                    }
                }
            }
        }
        186 => {
            let id = pkg.read_int()?;
            let damage = pkg.read_int()?;
            let mut st = center.state.lock();
            if let Some(cs) = st.consortia.get_mut(&id) {
                cs.total_all_member_dame += damage as i64;
                if cs.total_all_member_dame >= cs.max_blood {
                    close_consortia(cs, true);
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// HandleLogin: "serverId,..." decrypted with this connection's key; the ServerInfo must be free.
fn handle_login(center: &Arc<Center>, c: &Arc<Client>, pkg: &mut Packet) -> Result<()> {
    let data = pkg.read_rest();
    let key = c.rsa.lock().take().ok_or_else(|| anyhow::anyhow!("no RSA key (second login packet)"))?;
    let text = String::from_utf8_lossy(&key.decrypt(Pkcs1v15Encrypt, &data)?).into_owned();
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != 2 {
        tracing::error!("Error Login Packet from {}", c.peer);
        disconnect(c);
        return Ok(());
    }
    let id: i32 = parts[0].trim().parse()?;
    let ok = center.state.lock().servers.iter().any(|s| s.id == id && s.state == 1);
    if !ok {
        tracing::error!("Error Login Packet from {} want to login serverid:{id}", c.peer);
        disconnect(c);
        return Ok(());
    }
    *c.server_id.lock() = Some(id);
    c.strict.store(false, Ordering::Relaxed);
    center.send_config_state();
    let mut st = center.state.lock();
    if let Some(s) = st.servers.iter_mut().find(|s| s.id == id) {
        s.online = 0;
        s.state = 2;
    }
    Ok(())
}

/// CenterServer.SendUpdateRank(type): the top ten by damage (stable order), code 81.
pub fn send_update_rank(center: &Center, ty: bool) {
    let mut list: Vec<RankingPerson> = center.state.lock().world.as_ref().map(|w| w.rank.values().cloned().collect()).unwrap_or_default();
    if list.is_empty() {
        return;
    }
    list.sort_by(|a, b| b.damage.cmp(&a.damage));
    list.truncate(10);
    let mut pkg = Packet::new(81);
    pkg.write_bool(ty);
    pkg.write_int(list.len() as i32);
    for p in &list {
        pkg.write_int(p.id);
        pkg.write_string(&p.name);
        pkg.write_int(p.damage);
    }
    center.send_to_all(&mut pkg, None);
}

fn consortia_boss_add(center: &Arc<Center>, pkg: &mut Packet) -> Result<()> {
    let cs = Consortia {
        consortia_id: pkg.read_int()?,
        chairman_id: pkg.read_int()?,
        boss_state: pkg.read_byte()? as i32,
        end_time: pkg.read_datetime()?,
        extend_available_num: pkg.read_int()?,
        call_boss_level: pkg.read_int()?,
        level: pkg.read_int()?,
        smith_level: pkg.read_int()?,
        store_level: pkg.read_int()?,
        skill_level: pkg.read_int()?,
        riches: pkg.read_int()?,
        last_open_boss: pkg.read_datetime()?,
        max_blood: 0,
        total_all_member_dame: 0,
        is_boss_die: false,
        is_send_award: false,
        send_to_client: false,
        rank_list: None,
    };
    let id = cs.consortia_id;
    center.state.lock().consortia.entry(id).or_insert(cs);
    send_consortia_boss_info(center, id, 180);
    Ok(())
}

pub fn close_consortia(cs: &mut Consortia, die: bool) {
    if cs.boss_state == 1 {
        cs.boss_state = 2;
        cs.is_send_award = true;
        cs.is_boss_die = die;
        cs.send_to_client = true;
    }
}

/// HandleSendConsortiaBossInfo: code 180 with the guild's boss state and ranking, the sub-code last.
fn send_consortia_boss_info(center: &Center, id: i32, code: u8) {
    let mut pkg = Packet::new(180);
    {
        let st = center.state.lock();
        let Some(cs) = st.consortia.get(&id) else { return };
        pkg.write_int(cs.consortia_id);
        pkg.write_int(cs.chairman_id);
        pkg.write_byte(cs.boss_state as u8);
        pkg.write_datetime(&cs.end_time);
        pkg.write_int(cs.extend_available_num);
        pkg.write_int(cs.call_boss_level);
        pkg.write_int(cs.level);
        pkg.write_int(cs.smith_level);
        pkg.write_int(cs.store_level);
        pkg.write_int(cs.skill_level);
        pkg.write_int(cs.riches);
        pkg.write_datetime(&cs.last_open_boss);
        pkg.write_long(cs.max_blood);
        pkg.write_long(cs.total_all_member_dame);
        pkg.write_bool(cs.is_boss_die);
        let mut list: Vec<&RankingPerson> = cs.rank_list.as_ref().map(|l| l.values().collect()).unwrap_or_default();
        list.sort_by(|a, b| b.total_damage.cmp(&a.total_damage));
        pkg.write_int(list.len() as i32);
        for (i, p) in list.iter().enumerate() {
            pkg.write_string(&p.name);
            pkg.write_int(i as i32 + 1);
            pkg.write_int(p.total_damage);
            pkg.write_int(p.honor);
            pkg.write_int(p.damage);
        }
    }
    pkg.write_byte(code);
    center.send_to_all(&mut pkg, None);
}
