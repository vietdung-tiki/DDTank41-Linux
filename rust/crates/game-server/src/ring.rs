//! Game.Server/RingStation as PvP-vs-bot uses it: RingStationMgr.Init (a second link to battle
//! server 4 with the key "1,7road"), CreateAutoBot (the bots the Fighting server asks for with
//! FIGHT_NPC 88), BaseRoomRingStation / VirtualGamePlayer and the bots' packet handlers
//! (RoomGamePkg/TankHandle). The bots' state lives in the room task ([`crate::rooms::Mgr::ring`]);
//! the link's packets come in order through [`crate::rooms::Msg::Ring`], as the C# connector's
//! ordered queue does. The ring station ranking (challenges, battle fields) is not ported.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ddt_core::packet::{Packet, HDR_SIZE};
use ddt_core::DbName;
use parking_lot::Mutex;
use rand::Rng;

use crate::battle::BattleServer;
use crate::connector::{self, Link};
use crate::rooms::{self, read_packet, send_to_game_packet, Mgr, Msg};

/// RingStationConfiguration.ServerID.
pub const SERVER_ID: i32 = 4;
static ROOM_ID: AtomicI32 = AtomicI32::new(3000);
static PLAYER_ID: AtomicI32 = AtomicI32::new(3000);
static LINK: Mutex<Option<Arc<Link>>> = Mutex::new(None);
/// RingStationMgr.Init got its server (`_names` is set from then on).
static INITED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// RingStationMgr._names: `GameProperties.VirtualName.Split(',')`, null until Init found battle
/// server 4.
pub fn names(world: &crate::world::World) -> Option<Vec<String>> {
    if !INITED.load(Ordering::SeqCst) {
        return None;
    }
    Some(world.prop("VirtualName").unwrap_or("Doreamon,Nobita,Xuneo,Xuka").split(',').map(str::to_string).collect())
}

const WEAKLESS: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

/// RingStationConfiguration.NextRoomId.
pub fn next_room_id() -> i32 {
    ROOM_ID.fetch_add(1, Ordering::SeqCst) + 1
}

/// RingStationConfiguration.NextPlayerID.
pub fn next_player_id() -> i32 {
    PLAYER_ID.fetch_add(1, Ordering::SeqCst) + 1
}

/// VirtualGamePlayer (the members SendAddRoom writes).
#[derive(Clone, Debug, Default)]
pub struct Bot {
    /// ID and GamePlayerId are one field in C#: UPDATE_GAME_ID (33) overwrites it.
    pub id: i32,
    pub room: i32,
    pub nick: String,
    pub sex: bool,
    pub style: String,
    pub gp: i32,
    pub grade: i32,
    pub attack: i32,
    pub defence: i32,
    pub luck: i32,
    pub agility: i32,
    pub hp: i32,
    pub base_attack: f64,
    pub base_defence: f64,
    pub base_agility: f64,
    pub base_blood: f64,
    pub template_id: i32,
    pub strength_level: i32,
}

/// BaseRoomRingStation.
#[derive(Default)]
pub struct RingRoom {
    pub id: i32,
    room_type: i32,
    game_type: i32,
    pick_up_npc_id: i32,
    /// The bots in AddPlayer order, by the key RingStationMgr.m_ringPlayers has them under.
    bots: Vec<i32>,
    game: Option<i32>,
    early: Vec<Packet>,
    is_playing: bool,
}

#[derive(Default)]
pub struct Ring {
    /// RingStationBattleServer.m_rooms.
    rooms: HashMap<i32, RingRoom>,
    /// RingStationMgr.m_ringPlayers: key = the bot's first ID.
    players: HashMap<i32, Bot>,
    /// GetOutfitItems: (category, male) -> templates.
    outfits: Option<HashMap<(i32, bool), Vec<i32>>>,
}

/// RingStationMgr.Init: the link to battle server 4 (reconnects like BattleServer).
pub fn start(battles: &[Arc<BattleServer>]) -> bool {
    let Some(bs) = battles.iter().find(|b| b.info.id == 4) else { return false };
    INITED.store(true, Ordering::SeqCst);
    let addr = format!("{}:{}", bs.info.ip, bs.info.port);
    tokio::spawn(async move {
        let mut retries: Vec<Instant> = Vec::new();
        loop {
            let (tx, rx) = tokio::sync::oneshot::channel::<()>();
            let on_packet: connector::Handler = Arc::new(|_l: &Arc<Link>, p: Packet| rooms::post(Msg::Ring(p)));
            let r = connector::connect("ringstation", &addr, "1,7road".into(), Box::new(Vec::new), on_packet, Box::new(move || {
                let _ = tx.send(());
            }))
            .await;
            match r {
                Ok(link) => {
                    *LINK.lock() = Some(link);
                    let _ = rx.await;
                    tracing::warn!("RingStation: disconnected from {addr}");
                }
                Err(e) => tracing::error!("RingStation: {addr} can't connect: {e}"),
            }
            *LINK.lock() = None;
            retries.retain(|t| t.elapsed() < Duration::from_secs(180));
            if retries.len() >= 3 {
                tracing::error!("RingStation {addr}: no more retries");
                return;
            }
            retries.push(Instant::now());
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
    true
}

fn send(p: &mut Packet) {
    if let Some(l) = LINK.lock().clone() {
        l.send(p);
    }
}

/// GetOutfitItems: shop-sold templates with a Pic in the outfit categories; weapons only when
/// every bomb of their BallConfig is a normal one (FiresNormalBombs).
async fn outfits(m: &mut Mgr) -> &HashMap<(i32, bool), Vec<i32>> {
    if m.ring.outfits.is_none() {
        let db = &m.world.db;
        let balls: std::collections::HashSet<i32> = match db.call(DbName::Game, "SP_Ball_All", &[]).await {
            Ok(r) => r.rows().iter().map(|r| r.i32("ID")).collect(),
            Err(e) => {
                tracing::error!("AutoBot: SP_Ball_All: {e}");
                Default::default()
            }
        };
        let configs: HashMap<i32, [i32; 4]> = match db.call(DbName::Game, "SP_Ball_Config_All", &[]).await {
            Ok(r) => r
                .rows()
                .iter()
                .map(|r| (r.i32("TemplateID"), [r.i32("Common"), r.i32("Special"), r.i32("CommonAddWound"), r.i32("CommonMultiBall")]))
                .collect(),
            Err(e) => {
                tracing::error!("AutoBot: SP_Ball_Config_All: {e}");
                Default::default()
            }
        };
        let normal = |b: i32| balls.contains(&b) && !matches!(b, 1 | 56 | 99 | 3 | 5 | 59 | 64 | 97 | 98 | 120 | 10009 | 110 | 117 | 128 | 129);
        let fires_normal = |w: i32| configs.get(&w).map(|c| c.iter().all(|b| normal(*b))).unwrap_or(false);
        let sold: std::collections::HashSet<i32> = m.world.shop_items.values().map(|r| r.i32("TemplateID")).collect();
        let mut res: HashMap<(i32, bool), Vec<i32>> = HashMap::new();
        for id in &m.world.template_order {
            let Some(t) = m.world.template(*id) else { continue };
            if ![1, 2, 3, 4, 5, 6, 7, 13, 15].contains(&t.category_id) || !sold.contains(&t.template_id) || t.pic.is_empty() {
                continue;
            }
            if t.category_id == 7 && !fires_normal(t.template_id) {
                continue;
            }
            for male in [true, false] {
                if t.need_sex == 0 || t.need_sex == if male { 1 } else { 2 } {
                    res.entry((t.category_id, male)).or_default().push(t.template_id);
                }
            }
        }
        tracing::info!("AutoBot outfits: {} items to pick from", res.values().map(|l| l.len()).sum::<usize>());
        m.ring.outfits = Some(res);
    }
    m.ring.outfits.as_ref().unwrap()
}

/// GetVirtualPlayerInfo: (style, weapon, male).
async fn virtual_player_info(m: &mut Mgr) -> (String, i32, bool) {
    // m_vplayers (SetupVirtualPlayer): weapon 7008 and the default outfit
    let base_style = "1142|head1,2104|glass1,3158|hair158,4101|eff1,5104|cloth4,6101|face1,7008|axe,,15001|wing1,,,,,,,,".to_string();
    let world = m.world.clone();
    let o = outfits(m).await.clone();
    if o.is_empty() {
        return (base_style, 7008, true);
    }
    let mut rng = rand::thread_rng();
    let male = rng.gen_range(0..2) == 0;
    let style_of = |tid: i32| world.template(tid).map(|t| format!("{}|{}", t.template_id, t.pic)).unwrap_or_default();
    let pick = |cat: i32, rng: &mut rand::rngs::ThreadRng| match o.get(&(cat, male)) {
        Some(l) if !l.is_empty() => style_of(l[rng.gen_range(0..l.len())]),
        _ => String::new(),
    };
    let weapon = match o.get(&(7, male)) {
        Some(l) if !l.is_empty() => l[rng.gen_range(0..l.len())],
        _ => 7008,
    };
    let weapon_style = style_of(weapon);
    let suit = if rng.gen_range(0..2) == 0 { pick(13, &mut rng) } else { String::new() };
    let style = format!(
        "{},{},{},{},{},{},{},{},{},,,,,,,,",
        pick(1, &mut rng),
        pick(2, &mut rng),
        pick(3, &mut rng),
        pick(4, &mut rng),
        pick(5, &mut rng),
        pick(6, &mut rng),
        weapon_style,
        suit,
        pick(15, &mut rng)
    );
    (style, weapon, male)
}

/// RingStationMgr.CreateAutoBot: `count` bots copied from the player, in a new ring room.
pub async fn create_auto_bot(m: &mut Mgr, player: i32, room_type: i32, game_type: i32, npc_id: i32, count: i32) {
    let world = m.world.clone();
    let Some(stats) = m
        .read(player, |d| {
            let r = &d.row;
            (
                r.i32("GP"),
                r.i32("Grade"),
                r.i32("Attack"),
                r.i32("Defence"),
                r.i32("Luck"),
                r.i32("Agility"),
                r.i32("hp"),
                crate::props::base_attack(&world, d),
                crate::props::base_defence(&world, d),
                1.0 - r.i32("Agility") as f64 * 0.001,
                crate::props::base_blood(d),
                d.equip.get(6).map(|w| w.strengthen_level).unwrap_or(0),
            )
        })
        .await
    else {
        return;
    };
    let names: Vec<String> = world.prop("VirtualName").unwrap_or("Doreamon,Nobita,Xuneo,Xuka").split(',').map(str::to_string).collect();
    let mut room = RingRoom { id: next_room_id(), room_type, game_type, pick_up_npc_id: npc_id, ..Default::default() };
    for x in 0..count {
        let name = names[rand::thread_rng().gen_range(0..names.len())].clone();
        let (style, weapon, male) = virtual_player_info(m).await;
        let bot = Bot {
            id: next_player_id(),
            room: room.id,
            nick: format!("{}{}{}", name, npc_id.unsigned_abs(), x),
            sex: male,
            style,
            gp: stats.0,
            grade: stats.1,
            attack: stats.2,
            defence: stats.3 * 4 / 8,
            luck: stats.4 * 2 / 8,
            agility: stats.5,
            hp: stats.6 * 2 / 8,
            base_attack: stats.7 * 4.0 / 8.0,
            base_defence: stats.8 * 4.0 / 8.0,
            base_agility: stats.9,
            base_blood: stats.10 * 2.0 / 8.0,
            template_id: weapon,
            strength_level: stats.11,
        };
        m.ring.players.entry(bot.id).or_insert_with(|| bot.clone());
        room.bots.push(bot.id);
    }
    // RingStationBattleServer.AddRoom
    let had = m.ring.rooms.remove(&room.id).is_some();
    let _ = had;
    let mut p = add_room_packet(&m.world.config, &m.ring, &room);
    room.is_playing = true;
    m.ring.rooms.insert(room.id, room);
    send(&mut p);
}

/// RingStationFightConnector.SendAddRoom.
fn add_room_packet(cfg: &crate::config::GameServerConfig, ring: &Ring, room: &RingRoom) -> Packet {
    let mut p = Packet::new(64);
    p.write_int(room.id);
    p.write_int(room.room_type);
    p.write_int(room.game_type);
    p.write_int(0); // GuildId
    p.write_int(room.pick_up_npc_id);
    p.write_bool(false);
    p.write_bool(true); // IsAutoBot
    p.write_bool(false);
    p.write_int(0);
    p.write_int(room.bots.len() as i32);
    for key in &room.bots {
        let Some(b) = ring.players.get(key) else { continue };
        p.write_int(b.id);
        p.write_string("");
        p.write_bool(false);
        p.write_int(cfg.zone_id);
        p.write_string(&cfg.zone_name);
        p.write_int(0);
        p.write_string(&b.nick);
        p.write_bool(b.sex);
        p.write_int(1111111111);
        p.write_string(&b.style);
        p.write_string(",,,,,,,,,,,,,,,");
        p.write_string(""); // Skin (null)
        p.write_int(0); // Offer
        p.write_int(b.gp);
        p.write_int(b.grade);
        p.write_int(0); // Repute
        p.write_int(0); // ConsortiaID
        p.write_string(""); // ConsortiaName
        p.write_int(0);
        p.write_int(0);
        p.write_bool(false);
        p.write_int(0); // badgeID
        p.write_string(""); // Honor
        p.write_int(0);
        p.write_string(WEAKLESS);
        for _ in 0..5 {
            p.write_int(0);
        }
        p.write_string("");
        p.write_int(0); // Win
        p.write_int(0); // Total
        p.write_int(b.attack);
        p.write_int(b.defence);
        p.write_int(b.agility);
        p.write_int(b.luck);
        p.write_int(b.hp);
        p.write_double(b.base_attack);
        p.write_double(b.base_defence);
        p.write_double(b.base_agility);
        p.write_double(b.base_blood);
        p.write_int(b.template_id);
        p.write_int(b.strength_level);
        p.write_int(0);
        p.write_bool(true); // CanUserProp
        p.write_int(0); // SecondWeapon
        p.write_int(b.strength_level);
        p.write_int(0);
        p.write_int(0);
        p.write_double(0.0); // GPAddPlus
        p.write_double(0.0); // GMExperienceRate
        p.write_double(0.0);
        p.write_double(0.0);
        p.write_double(0.0);
        p.write_int(SERVER_ID);
        p.write_int(0);
        p.write_int(0);
        p.write_int(0);
        p.write_byte(0); // typeVIP
        p.write_int(0); // VIPLevel
        p.write_datetime(&crate::world::now());
        p.write_bool(false);
        p.write_int(0);
        p.write_bool(false);
        p.write_int(0);
    }
    p
}

/// BaseRoomRingStation.SendTCP: kept until the room has its game (66).
fn room_send(ring: &mut Ring, room_id: i32, p: Packet) {
    let Some(r) = ring.rooms.get_mut(&room_id) else { return };
    match r.game {
        None => r.early.push(p),
        Some(g) => {
            let mut p = p;
            send(&mut send_to_game_packet(g, &mut p));
        }
    }
}

/// BaseRoomRingStation.RemovePlayer.
fn remove_bot(ring: &mut Ring, key: i32) {
    let Some(b) = ring.players.get(&key) else { return };
    let (room_id, id) = (b.room, b.id);
    if let Some(r) = ring.rooms.get_mut(&room_id) {
        if r.game.is_some() {
            let mut p = Packet::new(65);
            p.param1 = room_id;
            send(&mut p);
        }
        r.is_playing = false;
    }
    // RingStationMgr.RemovePlayer(player.ID): the current ID (the key only until 33 changed it)
    ring.players.remove(&id);
}

/// VirtualGamePlayer.ProcessPacket -> RingStationRoomLogicProcessor (TankHandle handlers).
fn bot_packet(ring: &mut Ring, key: i32, pkg: &mut Packet) {
    let Some(b) = ring.players.get(&key) else { return };
    let (id, room) = (b.id, b.room);
    match pkg.code {
        91 => match pkg.read_byte().unwrap_or(0) {
            // NextTurn -> SendSelfTurn -> FindTarget (BOT_COMMAND)
            6 => {
                if pkg.param1 == id {
                    let mut p = Packet::new(91);
                    p.param1 = id;
                    p.write_byte(143);
                    room_send(ring, room, p);
                }
            }
            100 => remove_bot(ring, key),
            103 => {
                let mut p = Packet::new(91);
                p.param1 = id;
                p.write_byte(16);
                p.write_int(100);
                room_send(ring, room, p);
            }
            _ => {}
        },
        94 => {
            let code = pkg.read_byte().unwrap_or(0);
            if code == 5 {
                ring.players.remove(&id);
            } else {
                println!("RingStation.RoomGamePkg.TankHandle.GameRoom: {code}");
            }
        }
        83 => remove_bot(ring, key),
        3 | 19 | 186 => {}
        code => {
            tracing::error!("LoadCommandHandler code026: {code}");
            println!("______________ERROR______________");
            println!("LoadCommandHandler not found!");
            println!("_______________END_______________");
        }
    }
}

/// RingStationFightConnector.AsynProcessPacket.
pub async fn packet(m: &mut Mgr, mut pkg: Packet) -> anyhow::Result<()> {
    let ring = &mut m.ring;
    match pkg.code {
        65 => {
            ring.rooms.remove(&pkg.client_id);
        }
        66 => {
            let _room_type = pkg.read_int()?;
            let _game_type = pkg.read_int()?;
            let _time_type = pkg.read_int()?;
            if let Some(r) = ring.rooms.get_mut(&pkg.param1) {
                r.game = Some(pkg.param2);
                for mut e in std::mem::take(&mut r.early) {
                    send(&mut send_to_game_packet(pkg.param2, &mut e));
                }
            }
        }
        67 => {
            let mut inner = read_packet(&mut pkg)?;
            let (except, except_game) = (pkg.param1, pkg.param2);
            let Some(r) = ring.rooms.get(&pkg.client_id) else { return Ok(()) };
            let bots = r.bots.clone();
            let skip = if except != 0 {
                match ring.players.get(&except) {
                    Some(b) if b.id == except_game => Some(except),
                    Some(_) => None,
                    None => return Ok(()),
                }
            } else {
                None
            };
            for key in bots {
                if Some(key) == skip {
                    continue;
                }
                inner.set_offset(HDR_SIZE);
                bot_packet(ring, key, &mut inner);
            }
        }
        68 => {
            ring.rooms.remove(&pkg.param1);
        }
        33 => {
            if let Some(b) = ring.players.get_mut(&pkg.param1) {
                b.id = pkg.param2;
            }
        }
        _ => {}
    }
    Ok(())
}

