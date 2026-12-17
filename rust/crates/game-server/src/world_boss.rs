//! WorldBoss room (RoomMgr.WorldBossRoom = BaseWorldBossRoom), the WORLDBOSS_CMD (102) handlers
//! of Game.Server/WorldBoss (WorldBossLogicProcessor reads a byte sub-type), SendOpenWorldBoss
//! and the Center world boss packets (LoginServerConnector 79-85).
//!
//! C# never opens the world boss: GameServer's WorldBossScan1/2 timers are commented out and no
//! Center sends WORLD_BOSS_START (80), so the room keeps its constructor state (WorldOpen false,
//! Blood 0) and creating a WordBossFight room always fails. The room itself still works: players
//! can enter it, move, change state, revive and buy the damage buffer. The fight (UpdateRank,
//! ReduceBlood from GamePlayer's PvE damage) needs the PvE engine (phase 6).
//!
//! GamePlayer.X / Y / States (scene position and state; only the world boss handlers change them
//! here, marry rooms and hot spring are not ported) live in `Wb::pos`. The other players'
//! PlayerCharacter fields ViewOtherPlayerRoom writes come from a snapshot each player refreshes
//! on its own 102 packets. FightBuffs: see buffer.rs (only the 402 / 403 stacking is modelled).

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::bail;
use chrono::NaiveDateTime;
use ddt_core::packet::Packet;
use parking_lot::Mutex;

use crate::client::ClientHandle;
use crate::net_dict::NetDict;
use crate::player::{Buffer, GamePlayer, PlayerData};
use crate::world::{now, World};
use crate::out;

/// WorldBossProcessor._syncStop: one 102 packet at a time.
static WB_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// WorldBossPackageType (server -> client sub-codes)
const OPEN: u8 = 0;
const OVER: u8 = 1;
const CANENTER: u8 = 2;
const ENTER: u8 = 3;
const EXIT: u8 = 4;
const BLOOD_UPDATE: u8 = 5;
const MOVE: u8 = 6;
const STATUS_UPDATE: u8 = 7;
const FIGHTOVER: u8 = 8;
const ROOM_CLOSE: u8 = 9;
const RANKING: u8 = 10;
const PLAYER_REVIVE: u8 = 11;
const PRIVATE_INFO: u8 = 22;

/// eChatServerPacket.WORLDBOSS_PRIVATE_INFO (to Center).
const CENTER_PRIVATE_INFO: u8 = 85;

/// BuffType.WorldBossAttrack_MoneyBuff.
const WORLD_BOSS_ATTRACK_MONEY_BUFF: i32 = 403;

/// GamePlayer's constructor position.
const START_X: i32 = 646;
const START_Y: i32 = 1241;

/// GamePlayer.X / Y / States.
#[derive(Clone, Copy)]
struct Pos {
    x: i32,
    y: i32,
    states: u8,
}

impl Default for Pos {
    fn default() -> Self {
        Pos { x: START_X, y: START_Y, states: 0 }
    }
}

/// The PlayerCharacter fields the ENTER packet writes, and Pet.PetID (None: no pet, `p.Pet` is
/// null).
#[derive(Clone, Default)]
struct Snap {
    grade: i32,
    hide: i32,
    repute: i32,
    id: i32,
    nick: String,
    type_vip: i32,
    vip_level: i32,
    sex: bool,
    style: String,
    colors: String,
    skin: String,
    fight_power: i32,
    win: i32,
    total: i32,
    offer: i32,
    pet_id: Option<i32>,
}

impl Snap {
    fn of(d: &PlayerData) -> Snap {
        let r = &d.row;
        Snap {
            grade: r.i32("Grade"),
            hide: r.i32("Hide"),
            repute: r.i32("Repute"),
            id: r.i32("UserID"),
            nick: r.str("NickName"),
            type_vip: r.i32("typeVIP"),
            vip_level: r.i32("VIPLevel"),
            sex: r.bool("Sex"),
            style: r.str("Style"),
            colors: r.str("Colors"),
            skin: r.str("Skin"),
            fight_power: r.i32("FightPower"),
            win: r.i32("Win"),
            total: r.i32("Total"),
            offer: r.i32("Offer"),
            pet_id: d.pets.active.map(|i| d.pets.arena[i].pet_id),
        }
    }
}

/// RankingPersonInfo.
#[derive(Clone, Default)]
struct Rank {
    id: i32,
    name: String,
    damage: i32,
    total_damage: i32,
}

/// BaseWorldBossRoom.
pub struct Wb {
    max_blood: i32,
    blood: i32,
    name: String,
    boss_resource_id: String,
    begin_time: NaiveDateTime,
    end_time: NaiveDateTime,
    current_pve: i32,
    fight_over: bool,
    room_close: bool,
    world_open: bool,
    fight_time: i32,
    /// _mList.
    list: NetDict<Arc<ClientHandle>>,
    /// _ranklist.
    rank: NetDict<Rank>,
    pos: HashMap<i32, Pos>,
    snaps: HashMap<i32, Snap>,
}

// The BaseWorldBossRoom field initialisers.
const PLAYER_DEFAULT_POS_X: i32 = 265;
const PLAYER_DEFAULT_POS_Y: i32 = 1030;
const TICKET_ID: i32 = 11573;
const NEED_TICKET_COUNT: i32 = 0;
const TIME_CD: i32 = 15;
const REVIVE_MONEY: i32 = 1000;
const RE_FIGHT_MONEY: i32 = 1200;
const ADD_INJURE_BUFF_MONEY: i32 = 30;
const ADD_INJURE_VALUE: i32 = 200;

impl Default for Wb {
    fn default() -> Self {
        let min = ddt_core::netfmt::dt_min();
        Wb {
            max_blood: 0,
            blood: 0,
            name: "boss".into(),
            boss_resource_id: "0".into(),
            begin_time: min,
            end_time: min,
            current_pve: 0,
            fight_over: true,
            room_close: true,
            world_open: false,
            fight_time: 0,
            list: NetDict::default(),
            rank: NetDict::default(),
            pos: HashMap::new(),
            snaps: HashMap::new(),
        }
    }
}

/// RoomMgr.WorldBossRoom.
#[derive(Default)]
pub struct WorldBossRoom {
    wb: Mutex<Wb>,
}

impl WorldBossRoom {
    pub fn is_open(&self) -> bool {
        self.wb.lock().world_open
    }

    /// `!WorldOpen || Blood <= 0` (GameRoom Create of a WordBossFight room).
    pub fn closed_for_fight(&self) -> bool {
        let wb = self.wb.lock();
        !wb.world_open || wb.blood <= 0
    }
}

fn pkt(sub: u8) -> Packet {
    let mut p = Packet::new(102);
    p.write_byte(sub);
    p
}

fn pkt_of(pid: i32, sub: u8) -> Packet {
    let mut p = Packet::with_client(102, pid);
    p.write_byte(sub);
    p
}

impl Wb {
    fn pos(&mut self, pid: i32) -> &mut Pos {
        self.pos.entry(pid).or_default()
    }

    /// SendToAll(packet, except).
    fn send_to_all(&self, p: &Packet, except: Option<i32>) {
        for (k, c) in self.list.iter() {
            if Some(*k) != except {
                c.send(&mut p.clone());
            }
        }
    }

    /// ResetConfigRoom (the constructor state; pos and snaps are GamePlayer state).
    fn reset(&mut self) {
        let pos = std::mem::take(&mut self.pos);
        let snaps = std::mem::take(&mut self.snaps);
        *self = Wb { pos, snaps, ..Wb::default() };
    }

    /// The ENTER packet of a player (AddPlayer writes PetsID 0, ViewOtherPlayerRoom Pet.PetID).
    fn enter_pkt(&mut self, pid: i32, pet_id: i32) -> Packet {
        let s = self.snaps.get(&pid).cloned().unwrap_or_default();
        let pos = *self.pos(pid);
        let mut p = pkt(ENTER);
        p.write_int(s.grade);
        p.write_int(s.hide);
        p.write_int(s.repute);
        p.write_int(s.id);
        p.write_string(&s.nick);
        p.write_byte(s.type_vip as u8);
        p.write_int(s.vip_level);
        p.write_bool(s.sex);
        p.write_string(&s.style);
        p.write_string(&s.colors);
        p.write_string(&s.skin);
        p.write_int(pos.x);
        p.write_int(pos.y);
        p.write_int(s.fight_power);
        p.write_int(s.win);
        p.write_int(s.total);
        p.write_int(s.offer);
        p.write_byte(pos.states);
        p.write_int(0);
        p.write_int(0);
        p.write_int(pet_id);
        p
    }

    /// RankPlayerCommit(player): adds the player to the ranking, then the top ten by TotalDamage
    /// (a stable sort, OrderByDescending) to the room.
    fn rank_player_commit(&mut self, pid: Option<i32>) {
        if let Some(pid) = pid {
            if !self.rank.contains(pid) {
                let name = self.snaps.get(&pid).map(|s| s.nick.clone()).unwrap_or_default();
                self.rank.add(pid, Rank { id: pid, name, ..Default::default() });
            }
        }
        let mut list: Vec<Rank> = self.rank.iter().map(|e| e.1.clone()).collect();
        list.sort_by(|a, b| b.total_damage.cmp(&a.total_damage));
        list.truncate(10);
        let mut p = pkt(RANKING);
        p.write_bool(false);
        p.write_int(list.len() as i32);
        for r in &list {
            p.write_int(r.id);
            p.write_string(&r.name);
            p.write_int(r.damage);
        }
        self.send_to_all(&p, None);
    }

    /// AddPlayer.
    fn add_player(&mut self, world: &World, client: &Arc<ClientHandle>, pid: i32) -> bool {
        let mut result = false;
        if !self.list.contains(pid) {
            self.list.add(pid, client.clone());
            result = true;
            let nick = self.snaps.get(&pid).map(|s| s.nick.clone()).unwrap_or_default();
            send_center_private_info(world, &nick);
        }
        self.rank_player_commit(Some(pid));
        if result {
            let p = self.enter_pkt(pid, 0);
            self.send_to_all(&p, None);
        }
        result
    }

    /// ViewOtherPlayerRoom: the ENTER packet of every other player to the new one. A player
    /// without a pet throws (`p.Pet.PetID`) before its packet is sent.
    fn view_other_player_room(&mut self, client: &ClientHandle, pid: i32) -> anyhow::Result<()> {
        let others: Vec<i32> = self.list.iter().map(|e| e.0).filter(|k| *k != pid).collect();
        for k in others {
            let Some(pet_id) = self.snaps.get(&k).and_then(|s| s.pet_id) else {
                bail!("NullReferenceException: Object reference not set to an instance of an object. (ViewOtherPlayerRoom, p.Pet)");
            };
            client.send(&mut self.enter_pkt(k, pet_id));
        }
        Ok(())
    }

    /// The locked part of RemovePlayer: EXIT to the room (always), whether the player was in it.
    fn remove_from_list(&mut self, pid: i32) -> bool {
        let result = self.list.remove(pid);
        let mut p = pkt(EXIT);
        p.write_int(pid);
        self.send_to_all(&p, None);
        result
    }

    /// SendToAllPlayers: every online player.
    fn send_to_all_players(world: &World, p: &Packet) {
        for (_, c) in world.players_snapshot() {
            c.send(&mut p.clone());
        }
    }
}

/// BaseWorldBossRoom.SendPrivateInfo(name): to Center.
fn send_center_private_info(world: &World, nick: &str) {
    let mut p = Packet::new(CENTER_PRIVATE_INFO as i16);
    p.write_string(nick);
    world.send_center(&mut p);
}

/// RemovePlayer: EXIT to the room; when the player was in it, SceneRemovePlayer (21) to the
/// player and the room, then CurrentRoom.RemovePlayerUnsafe.
async fn remove_player(world: &World, pid: i32) {
    let result = world.boss.wb.lock().remove_from_list(pid);
    if result {
        let p = out::scene_remove_player(pid);
        if let Some(c) = world.client_of(pid) {
            c.send(&mut p.clone());
        }
        world.boss.wb.lock().send_to_all(&p, Some(pid));
        crate::rooms::leave_room(pid, false).await;
    }
}

/// SendOpenWorldBoss(pX, pY): WORLDBOSS_CMD (102) OPEN.
pub fn send_open(world: &World, c: &ClientHandle, x: i32, y: i32) {
    let wb = world.boss.wb.lock();
    let mut p = pkt(OPEN);
    p.write_string(&wb.boss_resource_id);
    p.write_int(wb.current_pve);
    p.write_string("Thần thú");
    p.write_string(&wb.name);
    p.write_int(wb.max_blood);
    p.write_int(0);
    p.write_int(0);
    p.write_int(1);
    p.write_int(if x == 0 { PLAYER_DEFAULT_POS_X } else { x });
    p.write_int(if y == 0 { PLAYER_DEFAULT_POS_Y } else { y });
    p.write_datetime(&wb.begin_time);
    p.write_datetime(&wb.end_time);
    p.write_int(wb.fight_time);
    p.write_bool(wb.fight_over);
    p.write_bool(wb.room_close);
    p.write_int(TICKET_ID);
    p.write_int(NEED_TICKET_COUNT);
    p.write_int(TIME_CD);
    p.write_int(REVIVE_MONEY);
    p.write_int(1);
    p.write_int(1);
    p.write_string("Tăng Sát Thương");
    p.write_int(30);
    p.write_string("Sát thương cơ bản tăng 200.");
    p.write_int(-1);
    p.write_bool(true);
    p.write_bool(false);
    drop(wb);
    c.send(&mut p);
}

/// The login's SendOpenWorldBoss(X, Y) of a new GamePlayer.
pub fn send_open_login(world: &World, c: &ClientHandle) {
    send_open(world, c, START_X, START_Y);
}

/// GamePlayer.Quit: RoomMgr.WorldBossRoom.RemovePlayer(this) (not under _syncStop). The
/// GamePlayer and its X / Y / States go away.
pub async fn quit(world: &World, pid: i32) {
    remove_player(world, pid).await;
    let mut wb = world.boss.wb.lock();
    wb.pos.remove(&pid);
    wb.snaps.remove(&pid);
}

/// WorldBossPackageType's name (the log prints the sub-type cast to it).
fn type_name(t: u8) -> String {
    match t {
        0 => "OPEN".into(),
        1 => "OVER".into(),
        2 => "CANENTER".into(),
        3 => "ENTER".into(),
        4 => "WORLDBOSS_EXIT".into(),
        5 => "WORLDBOSS_BLOOD_UPDATE".into(),
        6 => "MOVE".into(),
        7 => "WORLDBOSS_PLAYERSTAUTSUPDATE".into(),
        8 => "WORLDBOSS_FIGHTOVER".into(),
        9 => "WORLDBOSS_ROOM_CLOSE".into(),
        10 => "WORLDBOSS_RANKING".into(),
        11 => "WORLDBOSS_PLAYER_REVIVE".into(),
        12 => "WORLDBOSS_BUYBUFF".into(),
        22 => "WORLDBOSS_PRIVATE_INFO".into(),
        n => n.to_string(),
    }
}

/// WorldBossHandler (102) -> WorldBossProcessor.ProcessData -> WorldBossLogicProcessor.
pub async fn handle(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let _g = WB_LOCK.lock().await;
    let t = pkg.read_byte()?;
    {
        let g = me.data.lock().await;
        let Some(d) = g.as_ref() else { return Ok(()) };
        world.boss.wb.lock().snaps.insert(me.id, Snap::of(d));
    }
    if let Err(e) = command(world, client, me, t, pkg).await {
        tracing::error!("WorldBossLogicProcessor PackageType:{}, OnGameData is Error: {e:#}", type_name(t));
        tracing::error!("IP: {}", client.peer);
    }
    Ok(())
}

async fn command(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, t: u8, pkg: &mut Packet) -> anyhow::Result<()> {
    let pid = me.id;
    let boss = &world.boss;
    match t {
        // ENTER_WORLDBOSSROOM
        32 => {
            let mut p = pkt_of(pid, CANENTER);
            p.write_bool(true);
            p.write_bool(false);
            p.write_int(0);
            p.write_int(0);
            client.send(&mut p);
        }
        // LEAVE_ROOM: RemovePlayer, then ClearFightBuffOneMatch
        33 => {
            remove_player(world, pid).await;
            let mut g = me.data.lock().await;
            if let Some(d) = g.as_mut() {
                crate::buffer::clear_fight_buff_one_match(d);
            }
        }
        // ADDPLAYERS
        34 => {
            let x = pkg.read_int()?;
            let y = pkg.read_int()?;
            {
                let mut wb = boss.wb.lock();
                let pos = wb.pos(pid);
                pos.x = x;
                pos.y = y;
            }
            crate::rooms::leave_room(pid, false).await;
            let mut wb = boss.wb.lock();
            if wb.add_player(world, client, pid) {
                wb.view_other_player_room(client, pid)?;
            }
        }
        // MOVE
        35 => {
            let x = pkg.read_int()?;
            let y = pkg.read_int()?;
            let s = pkg.read_string()?;
            let mut p = pkt_of(pid, MOVE);
            p.write_int(pid);
            p.write_int(x);
            p.write_int(y);
            p.write_string(&s);
            client.send(&mut p.clone());
            let mut wb = boss.wb.lock();
            wb.send_to_all(&p, Some(pid));
            let pos = wb.pos(pid);
            pos.x = x;
            pos.y = y;
        }
        // STAUTS
        36 => {
            let state = pkg.read_byte()?;
            let pos = *boss.wb.lock().pos(pid);
            if state != 3 || pos.states != 3 {
                let mut p = pkt_of(pid, STATUS_UPDATE);
                p.write_int(pid);
                p.write_byte(state);
                p.write_int(pos.x);
                p.write_int(pos.y);
                boss.wb.lock().send_to_all(&p, None);
                // `state == 3 && Player.CurrentRoom.Game != null`: CurrentRoom null throws
                if state == 3 && !crate::rooms::leave_room(pid, true).await {
                    bail!("NullReferenceException: Object reference not set to an instance of an object. (Status, Player.CurrentRoom)");
                }
                let nick = boss.wb.lock().snaps.get(&pid).map(|s| s.nick.clone()).unwrap_or_default();
                send_center_private_info(world, &nick);
            }
            boss.wb.lock().pos(pid).states = state;
        }
        // REQUEST_REVIVE: 1 revive, 2 fight again
        37 => {
            let kind = pkg.read_int()?;
            let _is_band = pkg.read_bool()?;
            let need = if kind == 2 { RE_FIGHT_MONEY } else { REVIVE_MONEY };
            let mut g = me.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(()) };
            if crate::actives::money_direct(world, client, d, need).await {
                let mut p = pkt_of(pid, PLAYER_REVIVE);
                p.write_int(pid);
                boss.wb.lock().send_to_all(&p, None);
            }
        }
        // BUFF_BUY
        38 => {
            let mut g = me.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(()) };
            if crate::actives::money_direct(world, client, d, ADD_INJURE_BUFF_MONEY).await {
                // C# bug: MoneyDirect already took the money, RemoveMoney takes it again
                crate::shop::remove_money(world, client, d, ADD_INJURE_BUFF_MONEY).await;
                let b = Buffer {
                    type_: WORLD_BOSS_ATTRACK_MONEY_BUFF,
                    is_exist: true,
                    begin_date: now(),
                    valid_date: 1,
                    value: ADD_INJURE_VALUE,
                    valid_count: 1,
                    template_id: 0,
                    data: String::new(),
                };
                crate::buffer::start(world, client, d, b);
            }
        }
        n => bail!("KeyNotFoundException: The given key '{n}' was not present in the dictionary."),
    }
    Ok(())
}

/// LoginServerConnector's world boss packets (79 UPDATE_BLOOD, 80 START, 81 RANK, 82 FIGHTOVER,
/// 83 ROOMCLOSE, 85 PRIVATE_INFO).
pub async fn center_packet(world: &World, code: i16, pkg: &mut Packet) -> anyhow::Result<()> {
    let boss = &world.boss;
    match code {
        // SendUpdateBlood
        79 => {
            let max_blood = pkg.read_int()?;
            let blood = pkg.read_int()?;
            let mut wb = boss.wb.lock();
            wb.blood = blood;
            let mut p = pkt(BLOOD_UPDATE);
            p.write_bool(false);
            p.write_int(max_blood);
            p.write_int(blood);
            wb.send_to_all(&p, None);
        }
        // UpdateWorldBoss
        80 => {
            let max_blood = pkg.read_int()?;
            let revert_blood = pkg.read_int()?;
            let name = pkg.read_string()?;
            let resource = pkg.read_string()?;
            let current_pve = pkg.read_int()?;
            {
                let mut wb = boss.wb.lock();
                wb.fight_over = pkg.read_bool()?;
                wb.room_close = pkg.read_bool()?;
                wb.begin_time = pkg.read_datetime()?;
                wb.end_time = pkg.read_datetime()?;
                wb.fight_time = pkg.read_int()?;
                let is_open = pkg.read_bool()?;
                wb.max_blood = max_blood;
                wb.blood = revert_blood;
                wb.name = name;
                wb.boss_resource_id = resource;
                wb.current_pve = current_pve;
                wb.world_open = is_open;
            }
            for (id, c) in world.players_snapshot() {
                let pos = *boss.wb.lock().pos(id);
                send_open(world, &c, pos.x, pos.y);
            }
        }
        // UpdateWorldBossRankCrosszone
        81 => {
            let ty = pkg.read_bool()?;
            let count = pkg.read_int()?;
            let mut p = pkt(RANKING);
            p.write_bool(ty);
            p.write_int(count);
            for _ in 0..count {
                let id = pkg.read_int()?;
                let name = pkg.read_string()?;
                let damage = pkg.read_int()?;
                p.write_int(id);
                p.write_string(&name);
                p.write_int(damage);
            }
            if ty {
                Wb::send_to_all_players(world, &p);
            } else {
                boss.wb.lock().send_to_all(&p, None);
            }
        }
        // SendFightOver
        82 => {
            let mut p = pkt(FIGHTOVER);
            p.write_bool(true);
            Wb::send_to_all_players(world, &p);
        }
        83 => {
            if pkg.read_byte()? == 0 {
                // SendRoomClose
                Wb::send_to_all_players(world, &pkt(ROOM_CLOSE));
            } else {
                // WorldBossClose: WorldOpen = false, RemovePlayer of everyone in the room
                let players: Vec<i32> = {
                    let mut wb = boss.wb.lock();
                    wb.world_open = false;
                    wb.list.iter().map(|e| e.0).collect()
                };
                for pid in players {
                    remove_player(world, pid).await;
                }
            }
        }
        // SendPrivateInfo(name, damage, honor): to the room member with that nick name
        85 => {
            let name = pkg.read_string()?;
            let damage = pkg.read_int()?;
            let honor = pkg.read_int()?;
            let mut p = pkt(PRIVATE_INFO);
            p.write_int(damage);
            p.write_int(honor);
            let wb = boss.wb.lock();
            for (k, c) in wb.list.iter() {
                if wb.snaps.get(k).map(|s| s.nick == name).unwrap_or(false) {
                    c.send(&mut p.clone());
                    break;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// SendAllOver / SendFightOver / SendRoomClose are only called by the disabled WorldBossScan;
/// kept for the scan's port.
#[allow(dead_code)]
fn send_all_over(world: &World) {
    world.boss.wb.lock().reset();
    Wb::send_to_all_players(world, &pkt(OVER));
}
