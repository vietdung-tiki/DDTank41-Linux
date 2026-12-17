//! Game.Server/Rooms (RoomMgr, BaseRoom, BaseWaitingRoom and the room actions), the GameRoom
//! handlers of GAME_ROOM (94), GameDataHandler (91) and the room side of Battle (BattleMgr,
//! BattleServer, ProxyGame, FightServerConnector's handlers). Phase 3.
//!
//! C# runs the room actions on one thread (RoomMgr.RoomThread, a 40 ms action queue) while the
//! client handlers and the fight-server handlers run on other threads and touch the rooms too.
//! Here everything that reads or changes a room goes through one task ([`run`]) fed by one
//! channel ([`post`]): the client's room packets, the waiting room, the Fighting links (in the
//! order each link received them) and the RingStation bots. C#'s "AddAction from inside an
//! action" runs after the current message ([`Mgr::pending`]), like the next RoomThread pass.
//!
//! Player state C# keeps on GamePlayer (CurrentRoom, CurrentRoomIndex/Team, IsViewer,
//! GamePlayerId, TempGameId) lives in [`Mgr::members`]; the PlayerCharacter is read under the
//! player's data lock when a packet needs it. Handlers never wait for this task while they hold
//! a data lock, so the task may wait for a player's lock.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

use ddt_core::packet::Packet;
use rand::Rng;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

use crate::battle::BattleServer;
use crate::bag::tr;
use crate::client::ClientHandle;
use crate::player::{GamePlayer, PlayerData};
use crate::world::World;
use crate::{out, ring};

// eRoomType
pub const RT_MATCH: i32 = 0;
pub const RT_FREEDOM: i32 = 1;
pub const RT_BOSS: i32 = 3;
pub const RT_DUNGEON: i32 = 4;
pub const RT_FIGHTLAB: i32 = 5;
pub const RT_FRESHMAN: i32 = 10;
pub const RT_ACADEMY: i32 = 11;
pub const RT_WORLDBOSS: i32 = 14;
pub const RT_LABYRINTH: i32 = 15;
pub const RT_ACADEMY_DUNGEON: i32 = 18;
pub const RT_ACTIVITY_DUNGEON: i32 = 21;
pub const RT_SPECIAL_ACTIVITY_DUNGEON: i32 = 23;
// eGameType
pub const GT_FREE: i32 = 0;
pub const GT_GUILD: i32 = 1;
pub const GT_ALL: i32 = 4;
pub const GT_DUNGEON: i32 = 7;
pub const GT_FIGHTLAB: i32 = 8;
pub const GT_FRESHMAN: i32 = 10;
// eHardLevel
const HL_NORMAL: i32 = 1;
const HL_HARD: i32 = 2;
const HL_TERROR: i32 = 3;
const HL_SIMPLE: i32 = 5;
// eMessageType
const MSG_GM: i32 = 0;
const MSG_BIGBUGLE: i32 = 1;
const MSG_CHAT_ERROR: i32 = 3;
const MSG_SYS: i32 = 3;
// ePlayerState
pub const PS_AWAY: i32 = 2;

/// What the room task is told.
pub enum Msg {
    /// A client packet for the room task: GAME_ROOM (94), GAME_CMD (91), GAME_MISSION_START (82).
    Client(i32, Packet),
    /// RoomMgr.EnterWaitingRoom (UserEnterSceneHandler).
    EnterWaitingRoom(i32),
    /// RoomMgr.ExitWaitingRoom (UserLeaveSceneHandler).
    ExitWaitingRoom(i32),
    /// GamePlayer.Quit's room part (CurrentRoom.RemovePlayerUnsafe or WaitingRoom.RemovePlayer).
    Quit(i32, oneshot::Sender<()>),
    /// A packet from battle server `n` (FightServerConnector.AsynProcessPacket).
    Fight(usize, Packet),
    /// Battle server `n` disconnected (BattleServer.method_2 -> RemoveAllRoom; ProxyGame.Stop).
    FightClosed(usize),
    /// A packet from the RingStation link (RingStationFightConnector).
    Ring(Packet),
    /// RoomMgr.ClearRooms (every CLEAR_ROOM_INTERVAL).
    Tick,
    /// `m_currentRoom.SendToAll(pkg, this)` from a player's thread (GamePlayer.UpdateProperties).
    ToRoomOthers(i32, Packet),
    /// `CurrentRoom.RemovePlayerUnsafe(player)` from the world boss handlers; with the bool, only
    /// when `CurrentRoom.Game != null`. Answers whether the player had a room.
    LeaveRoom(i32, bool, oneshot::Sender<bool>),
    /// GamePlayer.GamePlayerId = value, from a local game (the game thread).
    SetGamePlayerId(i32, i32),
    /// A local game's GameStopped (room index, game id).
    LocalGameStopped(usize, i32),
    /// GamePlayer.UpdateBarrier(barrier, pic) from a PvE game (the game thread).
    UpdateBarrier(i32, i32, String),
    /// GamePlayer.ResetRoom from a PvE game (the game thread).
    ResetRoom(i32),
}

static TX: OnceLock<UnboundedSender<Msg>> = OnceLock::new();

/// RoomMgr.AddAction (and the other threads' entry points).
pub fn post(m: Msg) {
    if let Some(t) = TX.get() {
        let _ = t.send(m);
    }
}

/// GamePlayer.Quit: leaves the room (or the waiting room) before the save.
pub async fn quit(id: i32) {
    let (tx, rx) = oneshot::channel();
    post(Msg::Quit(id, tx));
    let _ = rx.await;
}

/// `CurrentRoom.RemovePlayerUnsafe(player)` (only if the room has a game when `only_in_game`);
/// false when the player has no room (C#'s `CurrentRoom` is null).
pub async fn leave_room(id: i32, only_in_game: bool) -> bool {
    let (tx, rx) = oneshot::channel();
    post(Msg::LeaveRoom(id, only_in_game, tx));
    rx.await.unwrap_or(false)
}

/// ProxyGame (Battle/ProxyGame.cs): the game a Fighting server runs for a room.
#[derive(Clone, Copy, Debug)]
pub struct ProxyGame {
    pub id: i32,
    pub server: usize,
    pub room_type: i32,
    pub game_type: i32,
    pub time_type: i32,
    /// A game Road runs itself (GameMgr: Freedom / PvE) instead of a battle server's ProxyGame.
    pub local: bool,
}

/// BaseRoom.
pub struct Room {
    pub id: i32,
    places: [Option<i32>; 10],
    places_state: [i32; 10],
    player_state: [u8; 10],
    player_count: i32,
    places_count: i32,
    using: bool,
    host: Option<i32>,
    pub is_playing: bool,
    pick_up_npc_id: i32,
    max_viewer_cnt: i32,
    viewer_cnt: i32,
    game_style: i32,
    name: String,
    pic: String,
    password: String,
    is_crosszone: bool,
    bot_count: i32,
    ally_bot_count: i32,
    is_within_leage_time: bool,
    is_open_boss: bool,
    pub room_type: i32,
    pub game_type: i32,
    hard_level: i32,
    level_limits: i32,
    current_floor: i32,
    time_mode: u8,
    map_id: i32,
    area_id: i32,
    start_with_npc: bool,
    avg_level: i32,
    pub game: Option<ProxyGame>,
    battle: Option<usize>,
}

impl Room {
    fn new(id: i32) -> Room {
        let mut r = Room {
            id,
            places: [None; 10],
            places_state: [-1; 10],
            player_state: [0; 10],
            player_count: 0,
            places_count: 10,
            using: false,
            host: None,
            is_playing: false,
            pick_up_npc_id: -1,
            max_viewer_cnt: 0,
            viewer_cnt: 0,
            game_style: 0,
            name: String::new(),
            pic: String::new(),
            password: String::new(),
            is_crosszone: false,
            bot_count: 0,
            ally_bot_count: 0,
            is_within_leage_time: false,
            is_open_boss: false,
            room_type: 0,
            game_type: 0,
            hard_level: HL_SIMPLE,
            level_limits: 0,
            current_floor: 0,
            time_mode: 0,
            map_id: 10000,
            area_id: 0,
            start_with_npc: false,
            avg_level: 0,
            game: None,
            battle: None,
        };
        r.reset();
        r
    }

    /// BaseRoom.Reset.
    fn reset(&mut self) {
        for i in 0..10 {
            self.places[i] = None;
            self.places_state[i] = -1;
            self.player_state[i] = 0;
        }
        self.host = None;
        self.is_playing = false;
        self.places_count = 10;
        self.player_count = 0;
        self.is_crosszone = false;
        self.hard_level = HL_SIMPLE;
        self.pick_up_npc_id = -1;
        self.start_with_npc = false;
        self.pic = String::new();
        self.map_id = 10000;
        self.current_floor = 0;
        self.is_open_boss = false;
    }

    fn is_empty(&self) -> bool {
        self.player_count == 0
    }

    fn need_password(&self) -> bool {
        !self.password.is_empty()
    }

    fn can_add_player(&self) -> bool {
        self.player_count < self.places_count
    }

    fn can_add_view_player(&self) -> bool {
        self.viewer_cnt < self.max_viewer_cnt
    }

    /// GetPlayers: places 0-9 in order.
    fn players(&self) -> Vec<i32> {
        self.places.iter().flatten().copied().collect()
    }

    /// CanStart.
    fn can_start(&self) -> bool {
        if self.room_type == RT_FREEDOM {
            let (mut a, mut b) = (0, 0);
            for i in 0..10 {
                if self.player_state[i] > 0 {
                    if i % 2 == 0 {
                        a += 1;
                    } else {
                        b += 1;
                    }
                }
            }
            return a > 0 && b > 0;
        }
        let (mut n, mut v) = (0, 0);
        for j in 0..10 {
            if self.player_state[j] > 0 {
                if j < 8 {
                    n += 1;
                } else {
                    v += 1;
                }
            }
        }
        n == self.player_count && v == self.viewer_cnt
    }

    /// UpdateRoomGameType.
    fn update_room_game_type(&mut self) {
        self.game_type = match self.room_type {
            RT_FIGHTLAB => GT_FIGHTLAB,
            RT_BOSS | RT_DUNGEON | RT_ACADEMY => GT_DUNGEON,
            RT_FRESHMAN => GT_FRESHMAN,
            RT_MATCH | RT_FREEDOM => GT_FREE,
            _ => GT_ALL,
        };
    }

    /// UpdateRoom.
    fn update_room(&mut self, name: String, pwd: String, room_type: i32, time_mode: u8, map_id: i32) {
        self.name = name;
        self.password = pwd;
        self.room_type = room_type;
        self.time_mode = time_mode;
        self.map_id = map_id;
        self.update_room_game_type();
        self.places_count = if room_type == RT_FREEDOM { 8 } else { 2 };
        for i in self.places_count as usize..10 {
            self.places_state[i] = 0;
        }
    }
}

/// The GamePlayer members the rooms use.
#[derive(Clone, Copy, Default)]
pub struct Member {
    room: Option<usize>,
    index: usize,
    team: i32,
    is_viewer: bool,
    pub game_player_id: i32,
    pub temp_game_id: i32,
}

/// Actions C# queues from inside another action (they run on the next RoomThread pass).
enum Pending {
    ExitRoom(usize, i32),
    EnterWaitingRoom(i32),
    CancelPickup(usize, usize),
    StopProxyGame(usize),
    UpdatePlayerState(i32, usize, u8),
}

pub struct Mgr {
    pub world: Arc<World>,
    rooms: Vec<Room>,
    pub members: HashMap<i32, Member>,
    battles: Vec<Arc<BattleServer>>,
    /// BattleServer.dictionary_0 of each server: room id -> room index.
    battle_rooms: Vec<HashMap<i32, usize>>,
    pending: VecDeque<Pending>,
    pub ring: ring::Ring,
}

/// RoomMgr.Setup + Start: the room task and the ClearRooms timer.
pub fn start(world: Arc<World>, battles: Vec<Arc<BattleServer>>, max_room: i32) {
    let (tx, rx) = unbounded_channel();
    let _ = TX.set(tx);
    let n = max_room.max(1);
    let mgr = Mgr {
        world,
        rooms: (0..n).map(|i| Room::new(i + 1)).collect(),
        members: HashMap::new(),
        battle_rooms: battles.iter().map(|_| HashMap::new()).collect(),
        battles,
        pending: VecDeque::new(),
        ring: ring::Ring::default(),
    };
    tokio::spawn(run(mgr, rx));
    tokio::spawn(async {
        let mut t = tokio::time::interval(std::time::Duration::from_millis(400));
        loop {
            t.tick().await;
            post(Msg::Tick);
        }
    });
}

async fn run(mut m: Mgr, mut rx: UnboundedReceiver<Msg>) {
    while let Some(msg) = rx.recv().await {
        let started = std::time::Instant::now();
        let what = msg_name(&msg);
        let r = m.handle(msg).await;
        if let Err(e) = r {
            tracing::error!("RoomMgr execute action error: {e:#}");
        }
        while let Some(p) = m.pending.pop_front() {
            m.run_pending(p).await;
        }
        let ms = started.elapsed().as_millis();
        if ms > 40 {
            tracing::warn!("RoomMgr action spent too much times:{what},{ms}ms!");
        }
    }
}

fn msg_name(m: &Msg) -> String {
    match m {
        Msg::Client(_, p) => format!("Client({})", p.code),
        Msg::EnterWaitingRoom(_) => "EnterWaitingRoom".into(),
        Msg::ExitWaitingRoom(_) => "ExitWaitingRoom".into(),
        Msg::Quit(..) => "Quit".into(),
        Msg::Fight(_, p) => format!("Fight({})", p.code),
        Msg::FightClosed(_) => "FightClosed".into(),
        Msg::Ring(p) => format!("Ring({})", p.code),
        Msg::Tick => "ClearRooms".into(),
        Msg::ToRoomOthers(id, p) => format!("ToRoomOthers({id}, {})", p.code),
        Msg::LeaveRoom(..) => "LeaveRoom".into(),
        Msg::SetGamePlayerId(..) => "SetGamePlayerId".into(),
        Msg::LocalGameStopped(..) => "m_game_GameStopped".into(),
        Msg::UpdateBarrier(..) => "UpdateBarrier".into(),
        Msg::ResetRoom(..) => "ResetRoom".into(),
    }
}

// ------------------------------------------------------------------------------ packets

/// SendRoomCreate: 94/0.
fn pkt_room_create(r: &Room) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(0);
    p.write_int(r.id);
    p.write_byte(r.room_type as u8);
    p.write_byte(r.hard_level as u8);
    p.write_byte(r.time_mode);
    p.write_byte(r.player_count as u8);
    p.write_byte(r.viewer_cnt as u8);
    p.write_byte(r.places_count as u8);
    p.write_bool(!r.password.is_empty());
    p.write_int(r.map_id);
    p.write_bool(r.is_playing);
    p.write_string(&r.name);
    p.write_byte(r.game_type as u8);
    p.write_int(r.level_limits);
    p.write_bool(r.is_crosszone);
    p.write_bool(r.is_within_leage_time);
    p.write_bool(r.is_open_boss);
    p.write_string(&r.pic);
    p
}

/// SendRoomPlayerAdd: 94/4.
fn pkt_room_player_add(world: &World, d: &PlayerData, m: &Member, ping_ms: i64) -> Packet {
    let r = &d.row;
    let mut p = Packet::with_client(94, d.id());
    p.write_byte(4);
    p.write_bool(m.room.is_some());
    p.write_byte(m.index as u8);
    p.write_byte(m.team as u8);
    p.write_bool(false);
    p.write_int(r.i32("Grade"));
    p.write_int(r.i32("Offer"));
    p.write_int(r.i32("Hide"));
    p.write_int(r.i32("Repute"));
    // (int)PingTime / 1000 / 10, PingTime in .NET ticks
    p.write_int(((ping_ms * 10000) as i32) / 1000 / 10);
    p.write_int(world.config.server_id);
    p.write_int(d.id());
    p.write_string(&r.str("NickName"));
    p.write_byte(r.i32("typeVIP") as u8);
    p.write_int(r.i32("VIPLevel"));
    p.write_bool(r.bool("Sex"));
    p.write_string(&r.str("Style"));
    p.write_string(&r.str("Colors"));
    p.write_string(&r.str("Skin"));
    p.write_int(d.equip.get(6).map(|i| i.template_id).unwrap_or(-1));
    p.write_int(second_weapon(d).map(|i| i.template_id).unwrap_or(0));
    p.write_int(r.i32("ConsortiaID"));
    p.write_string(&r.str("ConsortiaName"));
    p.write_int(r.i32("badgeID"));
    p.write_int(r.i32("Win"));
    p.write_int(r.i32("Total"));
    p.write_int(r.i32("Escape"));
    p.write_int(r.i32("ConsortiaLevel"));
    p.write_int(r.i32("ConsortiaRepute"));
    let married = r.bool("IsMarried");
    p.write_bool(married);
    if married {
        p.write_int(r.i32("SpouseID"));
        p.write_string(&r.str("SpouseName"));
    }
    p.write_string(&r.str("UserName"));
    p.write_int(r.i32("Nimbus"));
    p.write_int(r.i32("FightPower"));
    p.write_int(r.i32("apprenticeshipState"));
    p.write_int(r.i32("masterID"));
    p.write_string(&r.str("masterOrApprentices"));
    p.write_int(r.i32("graduatesCount"));
    p.write_string(&r.str("honourOfMaster"));
    p.write_bool(d.match_info.daily_league_first);
    p.write_int(d.match_info.daily_league_last_score);
    // GamePlayer.Pet; SkillEquip pairs as (place, id) (int.Parse of a bad pair throws in C#)
    match d.pets.active_pet() {
        None => p.write_int(0),
        Some(pet) => {
            p.write_int(1);
            p.write_int(pet.place);
            p.write_int(pet.template_id);
            p.write_int(pet.id);
            p.write_string(pet.name.as_deref().unwrap_or(""));
            p.write_int(d.id());
            p.write_int(pet.level);
            let pairs: Vec<&str> = pet.skill_equip.as_deref().unwrap_or("").split('|').collect();
            p.write_int(pairs.len() as i32);
            for t in pairs {
                let mut it = t.split(',');
                let a: i32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
                let b: i32 = it.next().and_then(|x| x.trim().parse().ok()).unwrap_or(0);
                p.write_int(b);
                p.write_int(a);
            }
        }
    }
    p
}

/// GamePlayer.SecondWeapon: the item UpdateSecondWeapon last saw in slot 15.
fn second_weapon(d: &PlayerData) -> Option<&crate::item::ItemInfo> {
    d.second_weapon.and_then(|id| d.equip.items.iter().flatten().find(|i| i.item_id == id))
}

/// SendRoomPlayerRemove: 94/5.
fn pkt_room_player_remove(id: i32, zone: i32) -> Packet {
    let mut p = Packet::with_client(94, id);
    p.write_byte(5);
    p.param1 = id;
    p.write_int(zone);
    p
}

fn pkt_player_states(states: &[u8; 10]) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(15);
    for s in states {
        p.write_byte(*s);
    }
    p
}

fn pkt_places_states(states: &[i32; 10]) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(10);
    for s in states {
        p.write_int(*s);
    }
    p
}

fn pkt_sub(sub: u8) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(sub);
    p
}

fn pkt_room_type(game_type: i32) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(12);
    p.write_byte(game_type as u8);
    p
}

/// SendGameRoomSetupChange: 94/2.
fn pkt_setup_change(r: &Room) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(2);
    p.write_bool(r.is_open_boss);
    if r.is_open_boss {
        p.write_string(&r.pic);
    }
    p.write_int(r.map_id);
    p.write_byte(r.room_type as u8);
    p.write_string(&r.password);
    p.write_string(&r.name);
    p.write_byte(r.time_mode);
    p.write_byte(r.hard_level as u8);
    p.write_int(r.level_limits);
    p.write_bool(r.is_crosszone);
    p
}

/// SendUpdateRoomList: 94/9 (at most 9 rooms).
fn pkt_room_list(rooms: &[&Room]) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(9);
    p.write_int(rooms.len() as i32);
    let n = rooms.len().min(9);
    p.write_int(n as i32);
    for r in &rooms[..n] {
        p.write_int(r.id);
        p.write_byte(r.room_type as u8);
        p.write_byte(r.time_mode);
        p.write_byte(r.player_count as u8);
        p.write_byte(r.viewer_cnt as u8);
        p.write_byte(r.max_viewer_cnt as u8);
        p.write_byte(r.places_count as u8);
        p.write_bool(!r.password.is_empty());
        p.write_int(r.map_id);
        p.write_bool(r.is_playing);
        p.write_string(&r.name);
        p.write_byte(r.game_type as u8);
        p.write_byte(r.hard_level as u8);
        p.write_int(r.level_limits);
        p.write_bool(r.is_open_boss);
    }
    p
}

fn pkt_login_result(ok: bool) -> Packet {
    let mut p = Packet::new(94);
    p.write_byte(1);
    p.write_bool(ok);
    p
}

fn pkt_changed_team(id: i32, m: &Member) -> Packet {
    let mut p = Packet::with_client(94, id);
    p.write_byte(6);
    p.write_byte(m.team as u8);
    p.write_byte(m.index as u8);
    p
}

pub fn pkt_message(t: i32, msg: &str) -> Packet {
    let mut p = Packet::new(3);
    p.write_int(t);
    p.write_string(msg);
    p
}

// ------------------------------------------------------------------------------ the task

impl Mgr {
    pub fn client(&self, id: i32) -> Option<Arc<ClientHandle>> {
        self.world.client_of(id)
    }

    pub fn game_player(&self, id: i32) -> Option<Arc<GamePlayer>> {
        self.client(id).and_then(|c| c.player())
    }

    pub fn send(&self, id: i32, p: &Packet) {
        if let Some(c) = self.client(id) {
            c.send(&mut p.clone());
        }
    }

    /// Reads the player's data (None when offline or not loaded).
    pub async fn read<R>(&self, id: i32, f: impl FnOnce(&PlayerData) -> R) -> Option<R> {
        let p = self.game_player(id)?;
        let g = p.data.lock().await;
        g.as_ref().map(f)
    }

    fn member(&self, id: i32) -> Member {
        self.members.get(&id).copied().unwrap_or_default()
    }

    fn member_mut(&mut self, id: i32) -> &mut Member {
        self.members.entry(id).or_default()
    }

    pub fn tr(&self, key: &str) -> String {
        tr(&self.world, key, &[])
    }

    fn player_state(&self, id: i32) -> i32 {
        self.game_player(id).map(|p| p.player_state.load(Ordering::Relaxed)).unwrap_or(1)
    }

    async fn handle(&mut self, msg: Msg) -> anyhow::Result<()> {
        match msg {
            Msg::Client(id, mut pkt) => match pkt.code {
                94 => self.game_room(id, &mut pkt).await?,
                91 => self.game_data(id, pkt)?,
                19 => self.scene_chat(id, &mut pkt).await?,
                82 => {
                    // GameUserStartHandler -> RoomMgr.StartGameMission -> StartGameMissionAction
                    if pkt.read_bool()? {
                        if let Some(ri) = self.member(id).room {
                            self.start_game_mission(ri);
                        }
                    }
                }
                _ => {}
            },
            Msg::EnterWaitingRoom(id) => self.enter_waiting_room(id).await,
            Msg::ExitWaitingRoom(id) => self.waiting_remove(id),
            Msg::Quit(id, done) => {
                if let Some(ri) = self.member(id).room {
                    self.remove_player_unsafe(ri, id, false).await;
                    // CurrentRoom = null: the ExitRoomAction queued by RemovePlayerUnsafe
                } else {
                    self.waiting_remove(id);
                }
                let _ = done.send(());
            }
            Msg::LeaveRoom(id, only_in_game, done) => {
                let room = self.member(id).room;
                if let Some(ri) = room {
                    if !only_in_game || self.rooms[ri].game.is_some() {
                        self.remove_player_unsafe(ri, id, false).await;
                    }
                }
                let _ = done.send(room.is_some());
            }
            Msg::SetGamePlayerId(id, v) => {
                if let Some(m) = self.members.get_mut(&id) {
                    m.game_player_id = v;
                }
            }
            // C#: GamePlayer.cs:5156 (UpdateBarrier); barrierNum is never read, not kept
            Msg::UpdateBarrier(id, barrier, pic) => {
                if let Some(ri) = self.members.get(&id).and_then(|m| m.room) {
                    let r = &mut self.rooms[ri];
                    r.pic = pic;
                    r.current_floor = barrier;
                }
            }
            // C#: GamePlayer.cs:5823 (ResetRoom)
            Msg::ResetRoom(id) => {
                if let Some(ri) = self.members.get(&id).and_then(|m| m.room) {
                    if self.rooms[ri].room_type == RT_DUNGEON {
                        let r = &mut self.rooms[ri];
                        r.pic = String::new();
                        r.map_id = 10000;
                        r.current_floor = 0;
                        r.is_open_boss = false;
                        self.send_room_setup_change(ri);
                    }
                }
            }
            Msg::LocalGameStopped(ri, gid) => {
                if self.rooms.get(ri).and_then(|r| r.game).is_some_and(|g| g.local && g.id == gid) {
                    self.game_stopped(ri);
                }
            }
            Msg::Fight(n, pkt) => self.fight_packet(n, pkt).await?,
            Msg::FightClosed(n) => self.fight_closed(n),
            Msg::Ring(pkt) => self.ring_packet(pkt).await?,
            Msg::ToRoomOthers(id, pkt) => {
                if let Some(ri) = self.member(id).room {
                    self.send_to_all(ri, &pkt, Some(id));
                }
            }
            Msg::Tick => {
                // ClearRooms
                for ri in 0..self.rooms.len() {
                    if self.rooms[ri].using && self.rooms[ri].player_count == 0 {
                        self.room_stop(ri);
                    }
                }
                // members of players who left
                let world = self.world.clone();
                self.members.retain(|id, m| m.room.is_some() || world.client_of(*id).is_some());
            }
        }
        Ok(())
    }

    async fn run_pending(&mut self, p: Pending) {
        match p {
            Pending::ExitRoom(ri, id) => self.exit_room_action(ri, id).await,
            Pending::EnterWaitingRoom(id) => self.enter_waiting_room(id).await,
            Pending::CancelPickup(n, ri) => self.cancel_pickup(n, ri).await,
            Pending::StopProxyGame(ri) => self.stop_proxy_game(ri),
            Pending::UpdatePlayerState(id, ri, state) => {
                if self.member(id).room == Some(ri) {
                    self.update_player_state(ri, id, state, true);
                }
            }
        }
    }

    // ---------------------------------------------------------------- BaseRoom senders

    /// SendToAll(pkg, except).
    fn send_to_all(&self, ri: usize, p: &Packet, except: Option<i32>) {
        for id in self.rooms[ri].places.iter().flatten() {
            if Some(*id) != except {
                self.send(*id, p);
            }
        }
    }

    /// `m_host.Out.SendX(...)` then SendToAll(pkg, m_host): the host first, then the others.
    fn send_host_then_others(&self, ri: usize, p: &Packet) {
        if let Some(h) = self.rooms[ri].host {
            self.send(h, p);
            self.send_to_all(ri, p, Some(h));
        }
    }

    fn send_player_state(&self, ri: usize) {
        let p = pkt_player_states(&self.rooms[ri].player_state);
        self.send_host_then_others(ri, &p);
    }

    fn send_place_state(&self, ri: usize) {
        let p = pkt_places_states(&self.rooms[ri].places_state);
        self.send_host_then_others(ri, &p);
    }

    fn send_cancel_pickup(&self, ri: usize) {
        self.send_host_then_others(ri, &pkt_sub(11));
    }

    fn send_start_pickup(&self, ri: usize) {
        self.send_host_then_others(ri, &pkt_sub(13));
    }

    fn room_message(&self, ri: usize, t: i32, msg: &str) {
        self.send_host_then_others(ri, &pkt_message(t, msg));
    }

    fn send_room_setup_change(&self, ri: usize) {
        let p = pkt_setup_change(&self.rooms[ri]);
        self.send_host_then_others(ri, &p);
    }

    /// UpdatePlayerState: m_playerState[player.CurrentRoomIndex] (the index may be stale).
    fn update_player_state(&mut self, ri: usize, id: i32, state: u8, send: bool) {
        let idx = self.member(id).index;
        self.rooms[ri].player_state[idx] = state;
        if send {
            self.send_player_state(ri);
        }
    }

    /// SetHost.
    fn set_host(&mut self, ri: usize, id: i32) {
        if self.rooms[ri].host != Some(id) {
            if self.rooms[ri].host.is_some() {
                self.update_player_state(ri, id, 0, false);
            }
            self.rooms[ri].host = Some(id);
            self.update_player_state(ri, id, 2, true);
        }
    }

    /// UpdateAvgLevel.
    async fn update_avg_level(&mut self, ri: usize) {
        let mut num = 0;
        for i in 0..8 {
            if let Some(id) = self.rooms[ri].places[i] {
                num += self.read(id, |d| d.row.i32("Grade")).await.unwrap_or(0);
            }
        }
        let r = &mut self.rooms[ri];
        if r.places_count > 0 && num > 0 {
            r.avg_level = num / r.player_count;
        }
    }

    /// IsAllSameGuild.
    fn is_all_same_guild(&self, ri: usize) -> bool {
        let r = &self.rooms[ri];
        let guild = r.host.and_then(|h| self.game_player(h)).map(|p| p.consortia_id()).unwrap_or(0);
        if guild == 0 {
            return false;
        }
        let players = r.players();
        if players.len() < 2 {
            return false;
        }
        players.iter().all(|id| self.game_player(*id).map(|p| p.consortia_id()).unwrap_or(0) == guild)
    }

    /// UpdateGameStyle: SendRoomType to the host, then SendToAll (the host again).
    fn update_game_style(&mut self, ri: usize) {
        let Some(h) = self.rooms[ri].host else { return };
        if self.rooms[ri].room_type != RT_MATCH {
            return;
        }
        if self.is_all_same_guild(ri) {
            self.rooms[ri].game_style = 1;
            self.rooms[ri].game_type = GT_GUILD;
        } else {
            self.rooms[ri].game_style = 0;
            self.rooms[ri].game_type = GT_FREE;
        }
        let p = pkt_room_type(self.rooms[ri].game_type);
        self.send(h, &p);
        self.send_to_all(ri, &p, None);
    }

    /// UpdatePosUnsafe.
    async fn update_pos_unsafe(&mut self, ri: usize, pos: i32, place: i32) -> bool {
        if !(0..=9).contains(&pos) {
            return false;
        }
        let pos = pos as usize;
        if self.rooms[ri].places_state[pos] != place {
            if let Some(id) = self.rooms[ri].places[pos] {
                Box::pin(self.remove_player_unsafe(ri, id, false)).await;
            }
            self.rooms[ri].places_state[pos] = place;
            self.send_place_state(ri);
            let r = &mut self.rooms[ri];
            if place == -1 {
                if pos < 8 {
                    r.places_count += 1;
                } else {
                    r.max_viewer_cnt += 1;
                }
            } else if place == 0 {
                if pos < 8 {
                    r.places_count -= 1;
                } else {
                    r.max_viewer_cnt -= 1;
                }
            }
            return true;
        }
        false
    }

    /// AddPlayerUnsafe.
    async fn add_player_unsafe(&mut self, ri: usize, id: i32) -> bool {
        let mut num = None;
        for i in 0..10 {
            let r = &mut self.rooms[ri];
            if r.places[i].is_none() && r.places_state[i] == -1 {
                r.places[i] = Some(id);
                r.places_state[i] = id;
                if i < 8 {
                    r.player_count += 1;
                } else {
                    r.viewer_cnt += 1;
                }
                num = Some(i);
                break;
            }
        }
        let Some(num) = num else {
            self.member_mut(id).is_viewer = false;
            return false;
        };
        let freedom = self.rooms[ri].room_type == RT_FREEDOM;
        {
            let m = self.member_mut(id);
            m.is_viewer = false;
            m.room = Some(ri);
            m.index = num;
            m.team = if freedom { num as i32 % 2 + 1 } else { 1 };
            if num >= 8 {
                m.is_viewer = true;
                m.team = 99;
            }
        }
        let me = self.member(id);
        let ping = self.game_player(id).map(|p| p.ping_time.load(Ordering::Relaxed)).unwrap_or(0);
        let world = self.world.clone();
        if let Some((add, buffs)) = self.read(id, |d| (pkt_room_player_add(&world, d, &me, ping), buffer_list_pkt(d))).await {
            self.send(id, &add);
            self.send_to_all(ri, &add, Some(id));
            self.send(id, &buffs);
            self.send_to_all(ri, &buffs, Some(id));
        }
        for other in self.rooms[ri].players() {
            if other == id {
                continue;
            }
            let om = self.member(other);
            let ping = self.game_player(other).map(|p| p.ping_time.load(Ordering::Relaxed)).unwrap_or(0);
            if let Some((add, buffs)) = self.read(other, |d| (pkt_room_player_add(&world, d, &om, ping), buffer_list_pkt(d))).await {
                self.send(id, &add);
                self.send(id, &buffs);
            }
        }
        if self.rooms[ri].host.is_none() {
            self.rooms[ri].host = Some(id);
            self.update_player_state(ri, id, 2, true);
        } else {
            self.update_player_state(ri, id, 0, true);
        }
        self.send_place_state(ri);
        self.update_game_style(ri);
        true
    }

    /// RemovePlayerUnsafe(player, isKick).
    async fn remove_player_unsafe(&mut self, ri: usize, id: i32, is_kick: bool) -> bool {
        let mut num = None;
        {
            let r = &mut self.rooms[ri];
            for i in 0..10 {
                if r.places[i] == Some(id) {
                    r.places[i] = None;
                    r.player_state[i] = 0;
                    r.places_state[i] = -1;
                    if i < 8 {
                        r.player_count -= 1;
                    } else {
                        r.viewer_cnt -= 1;
                    }
                    num = Some(i);
                    break;
                }
            }
        }
        let Some(num) = num else { return false };
        // UpdatePosUnsafe(num, false, -1, -100): the place is already -1, nothing happens
        let _ = Box::pin(self.update_pos_unsafe(ri, num as i32, -1)).await;
        // CurrentRoom = null: the setter queues RoomMgr.ExitRoom(room, player)
        if self.member(id).room.is_some() {
            self.member_mut(id).room = None;
            self.pending.push_back(Pending::ExitRoom(ri, id));
        }
        // TempBag.ClearBag: the temp bag is empty outside of games (not ported)
        let p = pkt_room_player_remove(id, self.world.config.server_id);
        self.send(id, &p);
        self.send_to_all(ri, &p, None);
        if is_kick {
            self.send(id, &pkt_message(MSG_CHAT_ERROR, &self.tr("Game.Server.SceneGames.KickRoom")));
        }
        let mut flag = false;
        if self.rooms[ri].host == Some(id) {
            if self.rooms[ri].player_count > 0 || self.rooms[ri].viewer_cnt > 0 {
                if let Some(h) = self.rooms[ri].places.iter().flatten().next().copied() {
                    self.set_host(ri, h);
                    flag = true;
                }
            } else {
                self.rooms[ri].host = None;
            }
        }
        if self.rooms[ri].is_playing {
            // tempStyle: not ported; m_game.RemovePlayer: nothing for a ProxyGame
            if let Some(g) = self.rooms[ri].game.filter(|g| g.local) {
                // `flag && m_game is PVEGame`: the new host's Player gets Ready = false first
                let new_host = if flag { self.rooms[ri].host } else { None };
                // C# calls it right here, on the room thread: wait for the game thread
                let (tx, rx) = oneshot::channel();
                crate::games::run(move || {
                    crate::games::remove_player(g.id, id, is_kick, new_host);
                    let _ = tx.send(());
                });
                let _ = rx.await;
            }
            if let Some(n) = self.rooms[ri].battle {
                if let Some(g) = self.rooms[ri].game {
                    let mut p = Packet::with_client(83, g.id);
                    p.param1 = self.member(id).temp_game_id;
                    self.battle_send(n, &mut p);
                    if self.rooms[ri].player_count == 0 {
                        self.battle_remove_room(n, ri);
                    }
                } else {
                    self.room_message(ri, MSG_CHAT_ERROR, &self.tr("Game.Server.SceneGames.PairUp.Failed"));
                    self.pending.push_back(Pending::CancelPickup(n, ri));
                    self.battle_remove_room(n, ri);
                    self.rooms[ri].is_playing = false;
                }
            }
        } else {
            self.update_game_style(ri);
            if flag {
                self.rooms[ri].hard_level = if self.rooms[ri].room_type == RT_DUNGEON { HL_NORMAL } else { HL_SIMPLE };
                let p = pkt_setup_change(&self.rooms[ri]);
                for other in self.rooms[ri].players() {
                    self.send(other, &p);
                }
            }
        }
        true
    }

    /// Start.
    fn room_start(&mut self, ri: usize) {
        if !self.rooms[ri].using {
            self.rooms[ri].using = true;
            self.rooms[ri].reset();
        }
    }

    /// Stop.
    fn room_stop(&mut self, ri: usize) {
        if self.rooms[ri].using {
            self.rooms[ri].using = false;
            if self.rooms[ri].game.is_some() {
                self.rooms[ri].game = None;
                self.rooms[ri].is_playing = false;
            }
            self.send_update_current_room(ri);
        }
    }

    /// RemoveAllPlayer: ExitRoomAction + EnterWaitingRoomAction for each place.
    fn remove_all_player(&mut self, ri: usize) {
        for i in 0..10 {
            if let Some(id) = self.rooms[ri].places[i] {
                self.pending.push_back(Pending::ExitRoom(ri, id));
                self.pending.push_back(Pending::EnterWaitingRoom(id));
            }
        }
    }

    /// StartGame(game).
    fn room_start_game(&mut self, ri: usize, game: ProxyGame) {
        if let Some(old) = self.rooms[ri].game.filter(|g| g.local) {
            // m_game.RemovePlayer(item, false) for every player of the old game
            let ids = self.rooms[ri].players();
            crate::games::run(move || {
                for id in ids {
                    crate::games::remove_player(old.id, id, false, None);
                }
            });
        }
        if self.rooms[ri].game.is_some() {
            self.game_stopped(ri);
        }
        self.rooms[ri].game = Some(game);
        self.rooms[ri].is_playing = true;
    }

    /// m_game_GameStopped.
    fn game_stopped(&mut self, ri: usize) {
        // UpdatePublicPlayer for a tempStyle: not ported (no temp styles outside PvE)
        self.rooms[ri].game = None;
        self.rooms[ri].is_playing = false;
        self.send_update_current_room(ri);
    }

    /// RemovePlayerAtUnsafe (KickProtect = buffer type 11).
    async fn remove_player_at_unsafe(&mut self, ri: usize, pos: usize) {
        if pos > 9 {
            return;
        }
        let Some(id) = self.rooms[ri].places[pos] else { return };
        let protect = self.read(id, |d| (d.buffers.iter().any(|b| b.type_ == 11), d.row.str("NickName"))).await;
        if let Some((true, nick)) = protect {
            let msg = tr(&self.world, "Game.Server.SceneGames.Protect", &[&nick]);
            let mut p = Packet::new(3);
            p.write_int(0);
            p.write_string(&msg);
            if let Some(h) = self.rooms[ri].host {
                if self.rooms[ri].places.contains(&Some(h)) {
                    self.send(h, &p);
                }
            }
        } else {
            self.remove_player_unsafe(ri, id, true).await;
        }
    }

    /// SwitchTeamUnsafe.
    fn switch_team_unsafe(&mut self, ri: usize, id: i32) -> bool {
        if self.rooms[ri].room_type == RT_MATCH {
            return false;
        }
        let cur = self.member(id).index;
        let mut num = None;
        let mut i = (cur + 1) % 2;
        while i < 8 {
            let r = &mut self.rooms[ri];
            if r.places[i].is_none() && r.places_state[i] == -1 {
                num = Some(i);
                r.places[cur] = None;
                r.places[i] = Some(id);
                r.places_state[cur] = -1;
                r.places_state[i] = id;
                r.player_state[i] = r.player_state[cur];
                r.player_state[cur] = 0;
                break;
            }
            i += 2;
        }
        let Some(num) = num else { return false };
        {
            let m = self.member_mut(id);
            m.index = num;
            m.team = num as i32 % 2 + 1;
        }
        let p = pkt_changed_team(id, &self.member(id));
        self.send(id, &p);
        self.send_to_all(ri, &p, Some(id));
        self.send_place_state(ri);
        true
    }

    /// SwitchToView.
    fn switch_to_view(&mut self, ri: usize, id: i32, place_view: i32) -> bool {
        let Ok(i) = usize::try_from(place_view) else { return false };
        if i > 9 {
            return false;
        }
        let cur = self.member(id).index;
        let mut num: i32 = -1;
        self.member_mut(id).is_viewer = false;
        {
            let r = &mut self.rooms[ri];
            if r.places[i].is_none() && r.places_state[i] == -1 {
                num = i as i32;
                r.places[cur] = None;
                r.places[i] = Some(id);
                r.places_state[cur] = -1;
                r.places_state[i] = id;
                r.player_state[i] = r.player_state[cur];
                r.player_state[cur] = 0;
            }
        }
        if place_view >= 8 {
            let m = self.member_mut(id);
            m.is_viewer = true;
            m.team = 9;
            self.rooms[ri].player_count -= 1;
            self.rooms[ri].viewer_cnt += 1;
        } else {
            let m = self.member_mut(id);
            m.is_viewer = false;
            m.team = num % 2 + 1;
            self.rooms[ri].player_count += 1;
            self.rooms[ri].viewer_cnt -= 1;
        }
        if num != -1 {
            self.member_mut(id).index = num as usize;
            let p = pkt_changed_team(id, &self.member(id));
            self.send(id, &p);
            self.send_to_all(ri, &p, Some(id));
            self.send_place_state(ri);
            return true;
        }
        false
    }

    // ---------------------------------------------------------------- waiting room

    fn waiting_players(&self) -> Vec<i32> {
        self.world.waiting_room.lock().clone()
    }

    /// BaseWaitingRoom.RemovePlayer: SendSceneRemovePlayer to the player and the others.
    fn waiting_remove(&self, id: i32) {
        crate::handlers::exit_waiting_room(&self.world, id);
    }

    /// GetAllRooms(): the rooms with players.
    fn all_rooms(&self) -> Vec<usize> {
        (0..self.rooms.len()).filter(|&i| !self.rooms[i].is_empty()).collect()
    }

    fn match_rooms(&self) -> Vec<usize> {
        (0..self.rooms.len()).filter(|&i| self.rooms[i].using && matches!(self.rooms[i].room_type, RT_MATCH | RT_FREEDOM)).collect()
    }

    fn pve_rooms(&self) -> Vec<usize> {
        (0..self.rooms.len()).filter(|&i| self.rooms[i].using && matches!(self.rooms[i].room_type, RT_DUNGEON | RT_ACADEMY | RT_BOSS)).collect()
    }

    fn list_pkt(&self, list: &[usize]) -> Packet {
        let rooms: Vec<&Room> = list.iter().map(|&i| &self.rooms[i]).collect();
        pkt_room_list(&rooms)
    }

    /// BaseWaitingRoom.SendUpdateRoom(player).
    fn send_update_room_to(&self, id: i32) {
        let list = if self.player_state(id) == PS_AWAY { self.pve_rooms() } else { self.match_rooms() };
        self.send(id, &self.list_pkt(&list));
    }

    /// BaseWaitingRoom.SendUpdateRoom(room): the match rooms to the Online players, the dungeons
    /// to the Away ones.
    fn waiting_send_update_room(&self) {
        let all = self.all_rooms();
        let (mut online, mut away) = (Vec::new(), Vec::new());
        for id in self.waiting_players() {
            match self.player_state(id) {
                1 => online.push(id),
                PS_AWAY => away.push(id),
                _ => {}
            }
        }
        let matches: Vec<usize> = all.iter().copied().filter(|&i| matches!(self.rooms[i].room_type, RT_FREEDOM | RT_MATCH)).collect();
        let dungeons: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&i| matches!(self.rooms[i].room_type, RT_DUNGEON | RT_ACADEMY_DUNGEON | RT_ACTIVITY_DUNGEON | RT_SPECIAL_ACTIVITY_DUNGEON))
            .collect();
        if !online.is_empty() {
            let p = self.list_pkt(&matches);
            for id in online {
                self.send(id, &p);
            }
        }
        if !away.is_empty() {
            let p = self.list_pkt(&dungeons);
            for id in away {
                self.send(id, &p);
            }
        }
    }

    /// BaseWaitingRoom.SendUpdateCurrentRoom(room): GetAllRooms(room) to the room's players.
    fn send_update_current_room(&self, ri: usize) {
        let players = self.rooms[ri].players();
        if players.is_empty() {
            return;
        }
        let mut list = vec![ri];
        let host_away = self.rooms[ri].host.map(|h| self.player_state(h) == PS_AWAY).unwrap_or(false);
        list.extend(if host_away { self.pve_rooms() } else { self.match_rooms() });
        let p = self.list_pkt(&list);
        for id in players {
            self.send(id, &p);
        }
    }

    /// EnterWaitingRoomAction.
    async fn enter_waiting_room(&mut self, id: i32) {
        if let Some(ri) = self.member(id).room {
            self.remove_player_unsafe(ri, id, false).await;
        }
        let Some(me) = self.read(id, out::scene_add_player).await else { return };
        let added = {
            let mut w = self.world.waiting_room.lock();
            if w.contains(&id) {
                false
            } else {
                w.push(id);
                true
            }
        };
        let others: Vec<i32> = self.waiting_players().into_iter().filter(|&o| o != id).collect();
        if added {
            // AddPlayer: SendSceneAddPlayer to the player, then SendToALL; the room list
            self.send(id, &me);
            for o in &others {
                self.send(*o, &me);
            }
            let list = self.all_rooms();
            self.send(id, &self.list_pkt(&list));
        } else {
            // SendUpdateRoom(player), then SendSceneUpdate
            self.send_update_room_to(id);
            self.send(id, &me);
            for o in &others {
                self.send(*o, &me);
            }
        }
        for o in &others {
            if let Some(p) = self.read(*o, out::scene_add_player).await {
                self.send(id, &p);
            }
        }
    }

    // ---------------------------------------------------------------- actions

    /// ExitRoomAction.
    async fn exit_room_action(&mut self, ri: usize, id: i32) {
        self.remove_player_unsafe(ri, id, false).await;
        self.send_place_state(ri);
        self.send_update_current_room(ri);
        if self.rooms[ri].is_empty() {
            self.remove_all_player(ri);
            self.room_stop(ri);
        }
        self.waiting_send_update_room();
    }

    /// CancelPickupAction.
    async fn cancel_pickup(&mut self, _n: usize, ri: usize) {
        if self.rooms[ri].game.is_none() {
            self.rooms[ri].battle = None;
            self.rooms[ri].is_playing = false;
            self.update_game_style(ri);
            self.rooms[ri].update_room_game_type();
            self.send_room_setup_change(ri);
            self.send_cancel_pickup(ri);
            self.send_update_current_room(ri);
        }
    }

    /// StopProxyGameAction.
    fn stop_proxy_game(&mut self, ri: usize) {
        if self.rooms[ri].game.is_some() {
            // Game.Stop -> GameStopped -> m_game_GameStopped
            self.game_stopped(ri);
        }
        self.send_update_current_room(ri);
    }

    /// CreateRoomAction.
    async fn create_room(&mut self, id: i32, name: String, pwd: String, room_type: i32, time_type: u8) {
        if let Some(ri) = self.member(id).room {
            self.remove_player_unsafe(ri, id, false).await;
        }
        if !self.client(id).map(|c| c.is_connected()).unwrap_or(false) {
            return;
        }
        let n = self.rooms.len();
        let mut found = None;
        {
            let mut rng = rand::thread_rng();
            let mut num = rng.gen_range(0..n);
            for _ in 0..n {
                if !self.rooms[num].using {
                    found = Some(num);
                    break;
                }
                num = rng.gen_range(0..n);
            }
        }
        let Some(ri) = found else { return };
        self.waiting_remove(id);
        self.room_start(ri);
        if room_type == RT_DUNGEON {
            let grade = self.read(id, |d| d.row.i32("Grade")).await.unwrap_or(0);
            let r = &mut self.rooms[ri];
            r.hard_level = HL_NORMAL;
            r.level_limits = level_limit(grade);
            r.is_open_boss = false;
            r.current_floor = 0;
            r.max_viewer_cnt = 1;
        }
        if self.rooms[ri].is_within_leage_time {
            self.rooms[ri].is_crosszone = true;
        }
        self.rooms[ri].area_id = self.world.config.server_id;
        self.rooms[ri].update_room(name, pwd, room_type, time_type, 0);
        self.send(id, &pkt_room_create(&self.rooms[ri]));
        self.add_player_unsafe(ri, id).await;
        self.send_update_current_room(ri);
        self.waiting_send_update_room();
    }

    /// StartGameAction (Match rooms; Freedom/PvE games are created by Game.Logic in Road: not
    /// ported, they answer like a failed start).
    async fn start_game_action(&mut self, ri: usize) {
        if !self.rooms[ri].can_start() {
            return;
        }
        self.rooms[ri].start_with_npc = false;
        self.rooms[ri].pick_up_npc_id = -1;
        let rt = self.rooms[ri].room_type;
        if rt == RT_MATCH {
            self.update_avg_level(ri).await;
            if !self.rooms[ri].is_crosszone && self.rooms[ri].game_style == 0 && self.rooms[ri].host.is_some() {
                self.rooms[ri].pick_up_npc_id = ring::next_room_id();
            }
            // BattleMgr.AddRoom: the first active server
            let server = (0..self.battles.len()).find(|&n| self.battles[n].is_active());
            let added = match server {
                Some(n) => {
                    if self.battle_rooms[n].contains_key(&self.rooms[ri].id) {
                        None
                    } else {
                        self.battle_rooms[n].insert(self.rooms[ri].id, ri);
                        let mut p = crate::fight::add_room_packet(self, ri).await;
                        self.battle_send(n, &mut p);
                        Some(n)
                    }
                }
                None => None,
            };
            match added {
                Some(n) => {
                    self.rooms[ri].battle = Some(n);
                    self.rooms[ri].is_playing = true;
                    self.send_start_pickup(ri);
                }
                None => {
                    let msg = pkt_message(MSG_CHAT_ERROR, &self.tr("StartGameAction.noBattleServe"));
                    self.send_host_then_others(ri, &msg);
                    self.send_cancel_pickup(ri);
                }
            }
        } else if rt == RT_FREEDOM {
            let started = self.start_freedom(ri).await;
            self.start_game_result(ri, started);
        } else if is_pve(rt) || rt == RT_ACADEMY {
            if crate::games::syn_date() < 0 {
                // the game thread is stuck: no update of the waiting room either (C# returns)
                let msg = pkt_message(MSG_CHAT_ERROR, &self.tr("StartGameAction.WaitingPveRestart"));
                for id in self.rooms[ri].players() {
                    self.send(id, &msg);
                }
                return;
            }
            if let Some(why) = pve_not_ported(rt) {
                tracing::warn!("StartGame: room type {rt} ({why}) is not ported: refused");
                self.start_game_result(ri, None);
            } else {
                let started = self.start_pve(ri).await;
                self.start_game_result(ri, started);
            }
        }
        self.send_update_current_room(ri);
    }

    /// StartGameAction's PvE branch: the room's players (GetPlayers) plus the dungeon's ally bots,
    /// UpdatePveRoomTimeMode, then GameMgr.StartPVEGame on the game thread with the room's MapId
    /// (copy id), HardLevel, LevelLimits and currentFloor.
    async fn start_pve(&mut self, ri: usize) -> Option<crate::games::Started> {
        let ids = self.rooms[ri].all_players();
        // ally bots chosen by the owner of a dungeon room (at most 4 on the players' side)
        let fighters = ids.iter().filter(|id| !self.member(**id).is_viewer()).count() as i32;
        let r = &self.rooms[ri];
        let ally = if r.room_type == RT_DUNGEON && r.host.is_some() && fighters > 0 { r.ally_bot_count.min(4 - fighters) } else { 0 };
        let ally_bots = match r.host {
            Some(host) if ally > 0 => Some(crate::games::AllyBots { host, count: ally, names: ring::names(&self.world) }),
            _ => None,
        };
        self.update_pve_room_time_mode(ri);
        let add_room = crate::fight::add_room_packet(self, ri).await;
        let mut specs = Vec::new();
        for id in ids {
            let (Some(gp), Some(client)) = (self.game_player(id), self.client(id)) else {
                tracing::error!("Create game error: player {id} is offline");
                return None;
            };
            specs.push(crate::road_player::Spec { id, team: self.member(id).team, gp, client, world: self.world.clone(), rt: tokio::runtime::Handle::current() });
        }
        let r = &self.rooms[ri];
        let (room_id, copy_id, room_type, game_type, time_type, hard_level, level_limits, current_floor) = (r.id, r.map_id, r.room_type, r.game_type, r.time_mode as i32, r.hard_level, r.level_limits, r.current_floor);
        let (tx, rx) = oneshot::channel();
        crate::games::run(move || {
            let _ = tx.send(crate::games::start_pve(ri, room_id, add_room, specs, ally_bots, copy_id, room_type, game_type, time_type, hard_level, level_limits, current_floor));
        });
        rx.await.ok().flatten()
    }

    /// StartGameMissionAction: `m_room.Game.MissionStart(m_room.Host)`.
    fn start_game_mission(&mut self, ri: usize) {
        match (self.rooms[ri].game, self.rooms[ri].host) {
            (Some(g), Some(host)) if g.local => crate::games::run(move || crate::games::mission_start(g.id, host)),
            // ProxyGame.MissionStart (a Fighting game) is empty; a host-less room cannot send 82
            (Some(_), _) => {}
            // m_room.Game == null: NullReferenceException in the action (logged by RoomMgr)
            (None, _) => tracing::error!("StartGameMissionAction: room {} has no game (NullReferenceException)", self.rooms[ri].id),
        }
    }

    /// StartGameAction.UpdatePveRoomTimeMode.
    fn update_pve_room_time_mode(&mut self, ri: usize) {
        let r = &mut self.rooms[ri];
        match r.hard_level {
            HL_SIMPLE => r.time_mode = 3,
            HL_NORMAL => r.time_mode = 2,
            HL_HARD | HL_TERROR => r.time_mode = 1,
            // Epic, Easy: unchanged
            _ => {}
        }
    }

    /// The Freedom branch: GameMgr.StartPVPGame on the game thread with the room's players.
    async fn start_freedom(&mut self, ri: usize) -> Option<crate::games::Started> {
        let add_room = crate::fight::add_room_packet(self, ri).await;
        let mut specs = Vec::new();
        for id in self.rooms[ri].all_players() {
            let (Some(gp), Some(client)) = (self.game_player(id), self.client(id)) else {
                tracing::error!("Create game error: player {id} is offline");
                return None;
            };
            specs.push(crate::road_player::Spec { id, team: self.member(id).team, gp, client, world: self.world.clone(), rt: tokio::runtime::Handle::current() });
        }
        let r = &self.rooms[ri];
        let (room_id, map, room_type, game_type, time_type) = (r.id, r.map_id, r.room_type, r.game_type, r.time_mode as i32);
        let (tx, rx) = oneshot::channel();
        crate::games::run(move || {
            let _ = tx.send(crate::games::start_freedom(ri, room_id, add_room, specs, map, room_type, game_type, time_type));
        });
        rx.await.ok().flatten()
    }

    /// StartGameAction.StartGame(game).
    fn start_game_result(&mut self, ri: usize, started: Option<crate::games::Started>) {
        if let Some(g) = started {
            self.rooms[ri].is_playing = true;
            self.room_start_game(ri, ProxyGame { id: g.id, server: usize::MAX, room_type: g.room_type, game_type: g.game_type, time_type: g.time_type, local: true });
            return;
        }
        let rt = self.rooms[ri].room_type;
        self.rooms[ri].is_playing = false;
        self.send_player_state(ri);
        // Host.Out.SendMessage(LanguageMgr.GetTranslation(RoomType.ToString())): to the host only
        if let Some(h) = self.rooms[ri].host {
            self.send(h, &pkt_message(MSG_CHAT_ERROR, &self.tr(&room_type_name(rt))));
        }
        let key = if rt == RT_FREEDOM { "StartGameAction.noBattleServe" } else { "Chưa mở hoặc đã đóng！" };
        let msg = pkt_message(MSG_CHAT_ERROR, &self.tr(key));
        self.send_host_then_others(ri, &msg);
        self.send_cancel_pickup(ri);
    }

    // ---------------------------------------------------------------- GAME_ROOM (94)

    async fn game_room(&mut self, id: i32, pkt: &mut Packet) -> anyhow::Result<()> {
        let sub = pkt.read_int()?;
        let room = self.member(id).room;
        match sub {
            // Create
            0 => {
                let room_type = pkt.read_byte()? as i32;
                let time_type = pkt.read_byte()?;
                let name = pkt.read_string()?;
                let pwd = pkt.read_string()?;
                if room_type == RT_WORLDBOSS {
                    // `!WorldOpen || Blood <= 0`: always (see world_boss.rs, nothing opens the world
                    // boss). The open path (GetTimeDelay, WorldbossBood, the 400/406 buffers) needs PvE.
                    if !self.world.boss.closed_for_fight() {
                        tracing::error!("WorldBoss fight rooms are not ported (PvE)");
                        return Ok(());
                    }
                    if let Some(ri) = room {
                        self.remove_player_unsafe(ri, id, false).await;
                    }
                    return Ok(());
                }
                if !self.has_weapon(id).await {
                    self.send(id, &pkt_message(MSG_BIGBUGLE, "Không mang vũ khí, không thể tham gia."));
                    return Ok(());
                }
                self.create_room(id, name, pwd, room_type, time_type).await;
            }
            // Login (runs on the client thread in C#)
            1 => self.room_login(id, pkt).await?,
            // SetupChange
            2 => {
                let Some(ri) = room else { return Ok(()) };
                if self.rooms[ri].host != Some(id) || self.rooms[ri].is_playing {
                    return Ok(());
                }
                let mut map_id = pkt.read_int()?;
                let room_type = pkt.read_byte()? as i32;
                let mut is_open_boss = pkt.read_bool()?;
                let password = pkt.read_string()?;
                let room_name = pkt.read_string()?;
                let time_mode = pkt.read_byte()?;
                let hard_level = pkt.read_byte()? as i32;
                let level_limits = pkt.read_int()?;
                let is_crosszone = pkt.read_bool()?;
                let mut current_floor = 1;
                if map_id == 0 && room_type == RT_LABYRINTH {
                    map_id = 401;
                    // Player.Labyrinth.currentFloor (null before the 131 handler loaded it: NRE)
                    match self.read(id, |d| d.laby.info.as_ref().map(|l| l.current_floor)).await.flatten() {
                        Some(f) => current_floor = f,
                        None => anyhow::bail!("NullReferenceException: Player.Labyrinth (SetupChange)"),
                    }
                }
                if room_type == RT_DUNGEON && map_id != 10000 {
                    let pve = self.world.tables.pve_infos.iter().any(|p| p.0 == map_id);
                    if pve && is_open_boss {
                        // ZoneId 1001-1003 pay for the boss floor; every other zone turns it off
                        is_open_boss = false;
                        self.send(id, &pkt_message(MSG_GM, "Tíng năng này tạm thời đóng, bạn sẽ không bị trừ tiền"));
                    }
                }
                // RoomSetupChangeAction
                let r = &mut self.rooms[ri];
                r.room_type = room_type;
                r.time_mode = time_mode;
                r.hard_level = hard_level;
                r.level_limits = level_limits;
                r.map_id = map_id;
                r.name = room_name;
                r.password = password;
                r.is_crosszone = is_crosszone;
                r.is_open_boss = is_open_boss;
                r.current_floor = current_floor;
                r.pic = String::new();
                self.update_game_style(ri);
                self.rooms[ri].update_room_game_type();
                self.send_room_setup_change(ri);
                self.waiting_send_update_room();
            }
            // Kick
            3 => {
                if let Some(ri) = room {
                    if self.rooms[ri].host == Some(id) {
                        let place = pkt.read_byte()? as usize;
                        self.remove_player_at_unsafe(ri, place).await;
                    }
                }
            }
            // RemovePlayer -> RoomMgr.ExitRoom
            5 => {
                if let Some(ri) = room {
                    self.exit_room_action(ri, id).await;
                }
            }
            // GameChangeTeam
            6 => {
                if let Some(ri) = room {
                    if self.rooms[ri].room_type != 0 {
                        self.switch_team_unsafe(ri, id);
                    }
                }
            }
            // GameStart
            7 => self.game_start(id, pkt).await?,
            // RoomListUpdate
            9 => {
                let num = pkt.read_int()?;
                let num2 = pkt.read_int()?;
                if num == 2 && num2 == -2 {
                    pkt.read_int()?;
                    pkt.read_int()?;
                }
                let list = match num {
                    1 => self.match_rooms(),
                    2 => self.pve_rooms(),
                    _ => Vec::new(),
                };
                self.send(id, &self.list_pkt(&list));
            }
            // UpdatePlaces
            10 => {
                let Some(ri) = room else { return Ok(()) };
                let pos = pkt.read_byte()? as i32;
                let place = pkt.read_int()?;
                let _is_opened = pkt.read_bool()?;
                let place_view = pkt.read_int()?;
                if self.rooms[ri].host == Some(id) {
                    if self.rooms[ri].room_type != RT_FREEDOM && pos >= 8 {
                        return Ok(());
                    }
                    // UpdateRoomPosAction
                    if self.rooms[ri].player_count > 0 && self.update_pos_unsafe(ri, pos, place).await {
                        self.send_update_current_room(ri);
                    }
                } else {
                    if self.rooms[ri].room_type != RT_FREEDOM {
                        return Ok(());
                    }
                    self.switch_to_view(ri, id, place_view);
                }
            }
            // GamePickupCancel
            11 => {
                let Some(ri) = room else { return Ok(()) };
                if let Some(n) = self.rooms[ri].battle {
                    self.battle_remove_room(n, ri);
                    if self.rooms[ri].host != Some(id) {
                        if let Some(h) = self.rooms[ri].host {
                            self.send(h, &pkt_message(MSG_CHAT_ERROR, &self.tr("Game.Server.SceneGames.PairUp.Failed")));
                        }
                        self.pending.push_back(Pending::UpdatePlayerState(id, ri, 0));
                    } else {
                        self.pending.push_back(Pending::UpdatePlayerState(id, ri, 2));
                    }
                } else {
                    self.remove_player_unsafe(ri, id, false).await;
                }
            }
            // GamePickupStyle
            12 => {
                if let Some(ri) = room {
                    let num = pkt.read_int()?;
                    self.rooms[ri].game_style = num;
                    match num {
                        0 => self.rooms[ri].game_type = GT_FREE,
                        1 => self.rooms[ri].game_type = GT_GUILD,
                        _ => {}
                    }
                    let p = pkt_room_type(self.rooms[ri].game_type);
                    self.send(id, &p);
                    self.send_to_all(ri, &p, Some(id));
                }
            }
            // GamePlayerStateChange
            15 => {
                if !self.has_weapon(id).await {
                    self.send(id, &pkt_message(MSG_GM, &self.tr("Game.Server.SceneGames.NoEquip")));
                    return Ok(());
                }
                if let Some(ri) = room {
                    let state = pkt.read_byte()?;
                    let nick = self.game_player(id).and_then(|p| p.nick_name()).unwrap_or_default();
                    tracing::error!("{nick} -> to State {state}");
                    self.pending.push_back(Pending::UpdatePlayerState(id, ri, state));
                }
            }
            other => {
                tracing::error!("LoadCommandHandler code009: {other}");
                println!("______________ERROR______________");
                println!("GameRoomLogicProcessor PackageType {other} not found!");
                println!("_______________END_______________");
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------- SceneChatHandler (19)

    /// SceneChatHandler. It runs here (not on the client thread) because it reads CurrentRoom,
    /// CurrentRoomTeam and the room's game of the sender and of every receiver.
    async fn scene_chat(&mut self, id: i32, pkt: &mut Packet) -> anyhow::Result<()> {
        let b = pkt.read_byte()?;
        let flag = pkt.read_bool()?;
        pkt.read_string()?;
        let text = pkt.read_string()?;
        let Some(me) = self.game_player(id) else { return Ok(()) };
        let mut out = Packet::with_client(19, id);
        out.write_int(self.world.config.server_id); // Player.ZoneId
        out.write_byte(b);
        out.write_bool(flag);
        out.write_string(&me.nick_name().unwrap_or_default());
        out.write_string(&text);
        let mem = self.member(id);
        if let Some(ri) = mem.room {
            if self.rooms[ri].room_type == RT_MATCH {
                if let Some(g) = self.rooms[ri].game {
                    if b != 3 {
                        // BattleServer.Server.SendChatMessage(text, player, flag)
                        let mut f = Packet::with_client(19, g.id);
                        f.write_int(mem.game_player_id);
                        f.write_bool(flag);
                        f.write_string(&text);
                        self.battle_send(g.server, &mut f);
                    } else {
                        self.consortia_chat(id, &me, &mut out).await;
                    }
                    return Ok(());
                }
            }
        }
        match b {
            3 => self.consortia_chat(id, &me, &mut out).await,
            // CurrentMarryRoom / CurrentHotSpringRoom: those rooms are not ported (always null)
            9 | 13 => {}
            _ => {
                if let Some(ri) = mem.room {
                    if flag {
                        for o in self.rooms[ri].places.iter().flatten() {
                            if *o != id && self.member(*o).team == mem.team {
                                self.send(*o, &out);
                            }
                        }
                    } else {
                        self.send_to_all(ri, &out, None);
                    }
                    return Ok(());
                }
                let now = crate::world::now();
                if text == "xoatrangbi" || text == "xoadaocu" {
                    let (bt, place, what) = if text == "xoatrangbi" { (0, 78, "trang bi\u{323}") } else { (1, 47, "đa\u{323}o cu\u{323}") };
                    if let (Some(c), Some(p)) = (self.client(id), self.game_player(id)) {
                        let mut g = p.data.lock().await;
                        if let Some(d) = g.as_mut() {
                            if d.bag(bt).and_then(|x| x.get(place)).is_none() {
                                let m = format!("không ti\u{300}m thâ\u{301}y vâ\u{323}t phâ\u{309}m câ\u{300}n xo\u{301}a ta\u{323}i ô cuô\u{301}i BAG1 {what}");
                                out::send_message(&c, MSG_BIGBUGLE, &m);
                            } else {
                                out::send_message(&c, MSG_BIGBUGLE, "Hủy vật phẩm thành công!");
                                if let Some(x) = d.bag_mut(bt) {
                                    x.remove_at(place);
                                }
                                crate::bag::commit_bag(&self.world, &c, d, bt).await;
                            }
                        }
                    }
                }
                // `else if ((text != "xoatrangbi" || text != "xoadaocu") && ...)` hangs off the
                // xoadaocu test: every other text, xoatrangbi included, gets the 30 s check
                if text != "xoadaocu" && *me.last_chat.lock() + chrono::Duration::seconds(30) > now {
                    self.send(id, &pkt_message(MSG_CHAT_ERROR, &self.tr("SceneChatHandler.Fast")));
                    return Ok(());
                }
                if *me.last_chat.lock() + chrono::Duration::seconds(1) > now && b == 5 {
                    return Ok(());
                }
                if flag {
                    return Ok(());
                }
                *me.last_chat.lock() = now;
                for (pid, c) in self.world.players_snapshot() {
                    // CurrentMarryRoom / CurrentHotSpringRoom are always null here
                    if self.member(pid).room.is_none() && !c.player().map(|p| p.is_black_friend(id)).unwrap_or(false) {
                        c.send(&mut out.clone());
                    }
                }
            }
        }
        Ok(())
    }

    /// SceneChatHandler's consortia branch (type 3).
    async fn consortia_chat(&self, id: i32, me: &GamePlayer, out: &mut Packet) {
        let cid = me.consortia_id();
        if cid == 0 {
            return;
        }
        if self.read(id, |d| d.row.bool("IsBanChat")).await.unwrap_or(false) {
            self.send(id, &pkt_message(MSG_CHAT_ERROR, &self.tr("ConsortiaChatHandler.IsBanChat")));
            return;
        }
        out.write_int(cid);
        for (_, c) in self.world.players_snapshot() {
            if let Some(p) = c.player() {
                if p.consortia_id() == cid && !p.is_black_friend(id) {
                    c.send(&mut out.clone());
                }
            }
        }
    }

    /// GamePlayer.MainWeapon != null.
    async fn has_weapon(&self, id: i32) -> bool {
        self.read(id, |d| d.equip.get(6).is_some()).await.unwrap_or(false)
    }

    /// GameRoom/Handle/Login.cs.
    async fn room_login(&mut self, id: i32, pkt: &mut Packet) -> anyhow::Result<()> {
        let is_invite = pkt.read_bool()?;
        let hall_type = pkt.read_int()?;
        let num = pkt.read_int()?;
        let (mut room_id, mut pwd) = (-1, String::new());
        if num == -1 {
            room_id = pkt.read_int()?;
            pwd = pkt.read_string()?;
        }
        let _ = is_invite;
        let mut flag = true;
        if !self.client(id).map(|c| c.is_connected()).unwrap_or(false) {
            self.send(id, &pkt_login_result(false));
            return Ok(());
        }
        if !self.has_weapon(id).await {
            self.send(id, &pkt_message(MSG_BIGBUGLE, "Không mang vũ khí, không thể tham gia."));
            self.send(id, &pkt_login_result(false));
            return Ok(());
        }
        if let Some(ri) = self.member(id).room {
            self.remove_player_unsafe(ri, id, false).await;
        }
        let target: Option<usize> = if room_id == -1 {
            let grade = self.read(id, |d| d.row.i32("Grade")).await.unwrap_or(0);
            let r = (0..self.rooms.len()).find(|&i| {
                let r = &self.rooms[i];
                r.player_count > 0
                    && r.can_add_player()
                    && !r.need_password()
                    && !r.is_playing
                    && r.room_type != RT_FRESHMAN
                    && if hall_type != 10 { r.room_type == hall_type } else { r.room_type == hall_type && r.level_limits < level_limit(grade) }
            });
            if r.is_none() {
                self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("EnterRoomAction.noroom")));
                self.send(id, &pkt_login_result(false));
            }
            r
        } else {
            if room_id > self.rooms.len() as i32 || room_id <= 0 {
                self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("EnterRoomAction.noexist")));
                self.send(id, &pkt_login_result(false));
                // rooms[m_roomId - 1] throws IndexOutOfRange in C# (caught by the processor)
                return Ok(());
            }
            Some(room_id as usize - 1)
        };
        if let Some(ri) = target {
            if !self.rooms[ri].using {
                self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("EnterRoomAction.noexist")));
                self.send(id, &pkt_login_result(false));
            } else {
                if self.rooms[ri].is_playing {
                    // a ProxyGame room in play (PvE invitations are not ported)
                    self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("EnterRoomAction.start")));
                    flag = false;
                }
                if flag {
                    let r = &self.rooms[ri];
                    if r.player_count == r.places_count {
                        if r.can_add_view_player() {
                            self.waiting_remove(id);
                            self.send(id, &pkt_login_result(true));
                            self.send(id, &pkt_room_create(&self.rooms[ri]));
                            self.add_player_unsafe(ri, id).await;
                            self.send_update_current_room(ri);
                            self.send(id, &pkt_setup_change(&self.rooms[ri]));
                            self.update_player_state(ri, id, 1, false);
                            return Ok(());
                        }
                        self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("Phòng đã đầy!")));
                        flag = false;
                    } else if !r.need_password() || r.password == pwd {
                        if r.game.is_none() {
                            let grade = self.read(id, |d| d.row.i32("Grade")).await.unwrap_or(0);
                            let r = &self.rooms[ri];
                            if r.room_type == RT_DUNGEON && r.level_limits > level_limit(grade) {
                                self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr("EnterRoomAction.level")));
                                flag = false;
                            } else {
                                self.waiting_remove(id);
                                self.send(id, &pkt_login_result(true));
                                self.send(id, &pkt_room_create(&self.rooms[ri]));
                                self.add_player_unsafe(ri, id).await;
                                self.send_update_room_to(id);
                                self.send(id, &pkt_setup_change(&self.rooms[ri]));
                                return Ok(());
                            }
                        } else {
                            flag = false;
                        }
                    } else {
                        let key = if !r.need_password() || !pwd.is_empty() { "EnterRoomAction.passworderror" } else { "EnterRoomAction.EnterPassword" };
                        self.send(id, &pkt_message(MSG_BIGBUGLE, &self.tr(key)));
                        flag = false;
                    }
                }
            }
        }
        if !flag {
            self.send(id, &pkt_login_result(false));
        }
        Ok(())
    }

    /// GameRoom/Handle/GameStart.cs.
    async fn game_start(&mut self, id: i32, pkt: &mut Packet) -> anyhow::Result<()> {
        let Some(ri) = self.member(id).room else { return Ok(()) };
        if self.rooms[ri].host != Some(id) {
            return Ok(());
        }
        if pkt.data_left() >= 4 {
            self.rooms[ri].bot_count = pkt.read_int()?.clamp(0, 4);
        }
        self.rooms[ri].ally_bot_count = if pkt.data_left() >= 4 { pkt.read_int()?.clamp(0, 3) } else { 0 };
        if self.rooms[ri].avg_level == 0 {
            self.update_avg_level(ri).await;
        }
        let players = self.rooms[ri].players();
        for p in &players {
            let (weapon, warrior) = self.read(*p, |d| (d.equip.get(6).is_some(), is_player_warrior(d))).await.unwrap_or((false, false));
            if !weapon {
                self.send(id, &pkt_message(MSG_SYS, "Có thành viên hoặc khán giả không mang vũ khí, không thể bắt đầu!"));
                self.rooms[ri].is_playing = false;
                self.send_cancel_pickup(ri);
                return Ok(());
            }
            if warrior && self.rooms[ri].room_type != RT_FREEDOM {
                self.send(id, &pkt_message(MSG_SYS, "Có thành viên là tài khoản thi đấu, không thể bắt đầu."));
                self.rooms[ri].is_playing = false;
                self.send_cancel_pickup(ri);
                return Ok(());
            }
        }
        // isPassCheckCode / ShowCheckCode (AvgLevel > 14): the captcha is not ported (passes)
        let mut flag = false;
        let rt = self.rooms[ri].room_type;
        let (map_id, hard_level) = (self.rooms[ri].map_id, self.rooms[ri].hard_level);
        if rt == RT_FIGHTLAB {
            let ok = self.read(id, |d| crate::road_player::is_fight_lab_permission(d, map_id, hard_level)).await.unwrap_or(Ok(true));
            if !ok.map_err(anyhow::Error::msg)? {
                self.send(id, &pkt_message(MSG_GM, "Lỗi không thể tham gia."));
                flag = true;
            }
        }
        let dungeon_denied = if rt == RT_DUNGEON {
            let ok = self.read(id, |d| crate::road_player::is_pve_permission(d, map_id, hard_level)).await.unwrap_or(Ok(true));
            !ok.map_err(anyhow::Error::msg)?
        } else {
            false
        };
        if dungeon_denied {
            self.send(id, &pkt_message(MSG_GM, &self.tr("GameStart.Msg1")));
            flag = true;
        } else if self.rooms[ri].map_id == 13 {
            tracing::warn!("GameStart: dungeon tickets (map 13) are not ported");
        }
        if !flag {
            // PetBag.ReduceHunger of each player (not viewers or warrior accounts)
            for pid in self.rooms[ri].players() {
                if self.member(pid).is_viewer() {
                    continue;
                }
                let (Some(gp), Some(c)) = (self.game_player(pid), self.world.client_of(pid)) else { continue };
                let mut g = gp.data.lock().await;
                if let Some(d) = g.as_mut() {
                    if !is_player_warrior(d) {
                        crate::pet::reduce_hunger(&self.world, &c, d);
                    }
                }
            }
            self.start_game_action(ri).await;
        } else {
            self.rooms[ri].is_playing = false;
            self.send_cancel_pickup(ri);
        }
        Ok(())
    }

    // ---------------------------------------------------------------- GAME_CMD (91)

    /// GameDataHandler.
    fn game_data(&mut self, id: i32, mut pkt: Packet) -> anyhow::Result<()> {
        let m = self.member(id);
        let Some(ri) = m.room else { return Ok(()) };
        pkt.param1 = if self.rooms[ri].room_type == RT_MATCH { m.temp_game_id } else { m.game_player_id };
        match self.rooms[ri].game {
            None => {
                let mut c = pkt.clone();
                c.set_offset(ddt_core::packet::HDR_SIZE);
                if c.read_byte()? == 98 {
                    let mut num = c.read_byte()?;
                    if num > 9 {
                        num = 8;
                    }
                    let mut p = Packet::with_client(91, c.param1);
                    p.param1 = c.param1;
                    p.write_byte(98);
                    p.write_bool(true);
                    p.write_byte(num);
                    p.write_int(0);
                    p.write_int(0);
                    p.write_bool(false);
                    self.send(id, &p);
                }
            }
            Some(g) if g.local => {
                crate::games::run(move || crate::games::process_data(g.id, pkt));
            }
            Some(g) => {
                // ProxyGame.ProcessData -> FightServerConnector.SendToGame
                let mut p = send_to_game_packet(g.id, &mut pkt);
                self.battle_send(g.server, &mut p);
            }
        }
        Ok(())
    }

    // ---------------------------------------------------------------- battle servers

    pub fn battle_send(&self, n: usize, p: &mut Packet) {
        if let Some(l) = self.battles.get(n).and_then(|b| b.link.lock().clone()) {
            l.send(p);
        }
    }

    /// BattleServer.RemoveRoom: SendRemoveRoom when the server has the room.
    fn battle_remove_room(&self, n: usize, ri: usize) -> bool {
        let id = self.rooms[ri].id;
        if self.battle_rooms[n].contains_key(&id) {
            let mut p = Packet::new(65);
            p.param1 = id;
            self.battle_send(n, &mut p);
            return true;
        }
        false
    }

    /// BattleServer.method_2: RemoveAllRoom (and every ProxyGame of the link stops).
    fn fight_closed(&mut self, n: usize) {
        let rooms: Vec<usize> = self.battle_rooms[n].drain().map(|(_, ri)| ri).collect();
        for ri in rooms {
            self.remove_all_player(ri);
            self.pending.push_back(Pending::StopProxyGame(ri));
        }
        for ri in 0..self.rooms.len() {
            if self.rooms[ri].game.map(|g| g.server == n).unwrap_or(false) {
                self.game_stopped(ri);
            }
        }
    }

    fn find_room(&self, n: usize, room_id: i32) -> Option<usize> {
        self.battle_rooms[n].get(&room_id).copied()
    }

    /// FightServerConnector.AsynProcessPacket.
    async fn fight_packet(&mut self, n: usize, mut pkg: Packet) -> anyhow::Result<()> {
        match pkg.code {
            // RemoveRoomImp
            65 => {
                if let Some(ri) = self.battle_rooms[n].remove(&pkg.client_id) {
                    if self.rooms[ri].is_playing && self.rooms[ri].game.is_none() {
                        self.pending.push_back(Pending::CancelPickup(n, ri));
                    } else {
                        self.pending.push_back(Pending::StopProxyGame(ri));
                    }
                }
            }
            // HandleStartGame -> StartProxyGameAction
            66 => {
                let room_type = pkg.read_int()?;
                let game_type = pkg.read_int()?;
                let time_type = pkg.read_int()?;
                let g = ProxyGame { id: pkg.param2, server: n, room_type, game_type, time_type, local: false };
                if let Some(ri) = self.find_room(n, pkg.param1) {
                    self.room_start_game(ri, g);
                }
            }
            // HandleSendToRoom
            67 => {
                let inner = read_packet(&mut pkg)?;
                let (except, except_game) = (pkg.param1, pkg.param2);
                if let Some(ri) = self.find_room(n, pkg.client_id) {
                    if except != 0 {
                        if self.client(except).is_some() {
                            if self.member(except).temp_game_id == except_game {
                                self.send_to_all(ri, &inner, Some(except));
                            } else {
                                self.send_to_all(ri, &inner, None);
                            }
                        }
                    } else {
                        self.send_to_all(ri, &inner, None);
                    }
                }
            }
            // HandleStopGame -> StopProxyGameAction, then the room leaves the server
            68 => {
                if let Some(ri) = self.find_room(n, pkg.param1) {
                    self.pending.push_back(Pending::StopProxyGame(ri));
                    self.battle_rooms[n].remove(&pkg.param1);
                }
            }
            // HandleSendToPlayer
            32 => {
                let inner = read_packet(&mut pkg)?;
                self.send(pkg.client_id, &inner);
            }
            // HandleUpdatePlayerGameId
            33 => {
                if self.client(pkg.param1).is_some() {
                    let m = self.member_mut(pkg.param1);
                    m.game_player_id = pkg.param2;
                    m.temp_game_id = pkg.param2;
                }
            }
            // HandleDisconnectPlayer
            34 => {
                if let Some(c) = self.client(pkg.client_id) {
                    c.disconnect();
                }
            }
            // HandleFightNPC -> RingStationMgr.CreateAutoBot
            88 => {
                let room_type = pkg.read_int()?;
                let game_type = pkg.read_int()?;
                let npc_id = pkg.read_int()?;
                let count = pkg.read_int()?;
                if self.client(pkg.param1).is_none() {
                    println!("Create autobot by default");
                } else {
                    let nick = self.game_player(pkg.param1).and_then(|p| p.nick_name()).unwrap_or_default();
                    ring::create_auto_bot(self, pkg.param1, room_type, game_type, npc_id, count).await;
                    println!("Create {count} bot by {nick}");
                }
            }
            19 | 35 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 48 | 49 | 50 | 51 | 52 | 73 | 74 | 75 | 76 | 77 | 84 | 85 | 86 | 89 => {
                crate::fight::player_packet(self, n, pkg).await?;
            }
            code => println!("Not Found PKG {code}"),
        }
        Ok(())
    }

    /// The room a player is in and its game (for the fight handlers).
    pub fn current_game(&self, id: i32) -> Option<ProxyGame> {
        self.member(id).room.and_then(|ri| self.rooms[ri].game)
    }

    pub fn room_players_of(&self, id: i32) -> Vec<i32> {
        self.member(id).room.map(|ri| self.rooms[ri].players()).unwrap_or_default()
    }

    pub fn room(&self, ri: usize) -> &Room {
        &self.rooms[ri]
    }

    pub fn member_of(&self, id: i32) -> Member {
        self.member(id)
    }

    async fn ring_packet(&mut self, pkg: Packet) -> anyhow::Result<()> {
        ring::packet(self, pkg).await
    }
}

/// The bot count and ally bot count, room id and the other BaseRoom members SendAddRoom writes.
impl Room {
    pub fn add_room_header(&self, guild_id: i32, p: &mut Packet) {
        p.write_int(self.id);
        p.write_int(self.room_type);
        p.write_int(self.game_type);
        p.write_int(guild_id);
        p.write_int(self.pick_up_npc_id);
        p.write_bool(self.start_with_npc);
        p.write_bool(false);
        p.write_bool(self.is_crosszone);
        p.write_int(self.bot_count | (self.ally_bot_count << 8));
    }

    pub fn host(&self) -> Option<i32> {
        self.host
    }

    pub fn all_players(&self) -> Vec<i32> {
        self.players()
    }
}

impl Member {
    pub fn is_viewer(&self) -> bool {
        self.is_viewer
    }
}

/// BaseRoom.GetLevelLimit.
fn level_limit(grade: i32) -> i32 {
    if grade <= 10 {
        0
    } else if grade <= 20 {
        1
    } else {
        2
    }
}

/// StartGameAction.IsPVE.
/// The PvE room types whose C# machinery outside PVEGame is not ported yet (the room answers as
/// for a game that failed to start).
fn pve_not_ported(rt: i32) -> Option<&'static str> {
    match rt {
        // UpdatePveResult("worldboss"), WorldbossBood / AllWorldDameBoss (the rooms cannot be
        // created in Rust Road anyway)
        RT_WORLDBOSS => Some("WordBossFight: world boss"),
        // ConsortiaBossMgr
        17 => Some("ConsortiaBoss: consortia boss"),
        _ => None,
    }
}

fn is_pve(rt: i32) -> bool {
    matches!(rt, RT_DUNGEON | RT_FIGHTLAB | RT_FRESHMAN | RT_ACADEMY_DUNGEON | RT_WORLDBOSS | RT_LABYRINTH | 17 | RT_ACTIVITY_DUNGEON | RT_SPECIAL_ACTIVITY_DUNGEON | 40)
}

/// GamePlayer.isPlayerWarrior: Extra coupleBossBoxNum == 9.
pub fn is_player_warrior(d: &PlayerData) -> bool {
    d.extra.row.as_ref().map(|r| r.i32("coupleBossBoxNum") == 9).unwrap_or(false)
}

/// SendBufferList(player, BufferList.GetAllBuffer()) as a packet (every buffer).
fn buffer_list_pkt(d: &PlayerData) -> Packet {
    let list: Vec<&crate::player::Buffer> = d.buffers.iter().collect();
    let mut p = Packet::with_client(186, d.id());
    p.write_int(list.len() as i32);
    for b in list {
        crate::buffer::write_buffer(&mut p, b);
    }
    p
}

/// GSPacketIn.ReadPacket: the rest of the packet as a packet.
pub fn read_packet(pkg: &mut Packet) -> anyhow::Result<Packet> {
    let rest = pkg.read_rest();
    Packet::parse(&rest)
}

/// FightServerConnector.SendToGame: code 2 (client id = game id) wrapping the packet.
pub fn send_to_game_packet(game_id: i32, inner: &mut Packet) -> Packet {
    let mut p = Packet::with_client(2, game_id);
    let b = inner.to_bytes();
    p.write(&b);
    p
}


/// eRoomType.ToString() (aliases share a value; the first declared name is used here).
pub fn room_type_name(rt: i32) -> String {
    match rt {
        0 => "Match",
        1 => "Freedom",
        2 => "Exploration",
        3 => "Boss",
        4 => "Dungeon",
        5 => "FightLab",
        10 => "Freshman",
        11 => "Academy",
        12 => "EliteGameScore",
        13 => "EliteGameChampion",
        14 => "WordBossFight",
        15 => "Labyrinth",
        17 => "ConsortiaBoss",
        18 => "FightGround",
        19 => "ScoreLeage",
        20 => "CoupleBoss",
        21 => "ActivityDungeon",
        22 => "TransnationalFight",
        23 => "SpecialActivityDungeon",
        26 => "CatchBeast",
        27 => "Encounter",
        30 => "FightFootballTime",
        40 => "Christmas",
        n => return n.to_string(),
    }
    .to_string()
}
