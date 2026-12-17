//! Game.Server/GamePlayer.cs: the state GamePlayer.LoadFromDatabase reads (PlayerCharacter = the
//! SP_Users_SingleByUserID row, changed in place like the C# setters), the packets
//! LoadFromDatabase and Login send to put the client in the hall, and Quit. Property recompute is
//! in `props.rs`, the database writes in `save.rs`.

use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{Arc, Weak};

use chrono::{Datelike, Duration, NaiveDateTime};
use ddt_core::{DbName, R};
use parking_lot::Mutex;

use crate::client::ClientHandle;
use crate::item::{Inventory, ItemInfo};
use crate::world::{now, World};
use crate::{out, props, save};

/// UserMatchInfo (PlayerBattle.MatchInfo).
#[derive(Debug, Clone, Default)]
pub struct MatchInfo {
    pub id: i32,
    pub daily_score: i32,
    pub daily_win_count: i32,
    pub daily_game_count: i32,
    pub daily_league_first: bool,
    pub daily_league_last_score: i32,
    pub weekly_score: i32,
    pub weekly_game_count: i32,
    pub weekly_ranking: i32,
    pub add_day_prestge: i32,
    pub total_prestige: i32,
    pub rest_count: i32,
    pub league_grade: i32,
    pub league_items_get: i32,
    pub weekly_win_count: i32,
    pub dirty: bool,
}

/// TexpInfo (PlayerInfo.Texp).
#[derive(Debug, Clone, Default)]
pub struct Texp {
    pub att: i32,
    pub def: i32,
    pub hp: i32,
    pub luk: i32,
    pub spd: i32,
    pub texp_count: i32,
    pub texp_task_count: i32,
    pub texp_task_date: NaiveDateTime,
}

/// UsersExtraInfo (PlayerExtra.Info). `row` keeps the columns Rust does not use, for
/// UpdateUserExtra.
#[derive(Debug, Clone, Default)]
pub struct Extra {
    pub row: Option<R>,
    pub user_id: i32,
    pub last_time_hot_spring: NaiveDateTime,
    pub last_free_time_hot_spring: NaiveDateTime,
    pub min_hot_spring: i32,
    pub free_send_mail_count: i32,
    pub left_routte_count: i32,
    pub left_routte_rate: f32,
    pub dirty: bool,
}

/// UserRankInfo (PlayerRank).
#[derive(Debug, Clone)]
pub struct UserRank {
    pub id: i32,
    pub user_id: i32,
    pub new_title_id: i32,
    pub name: String,
    pub attack: i32,
    pub defence: i32,
    pub luck: i32,
    pub agility: i32,
    pub hp: i32,
    pub damage: i32,
    pub guard: i32,
    pub begin_date: NaiveDateTime,
    pub end_date: NaiveDateTime,
    pub validate: i32,
    pub is_exit: bool,
    pub dirty: bool,
}

impl UserRank {
    /// UserRankInfo.IsValidRank.
    pub fn is_valid(&self) -> bool {
        self.validate <= 0 || self.begin_date + Duration::days(self.validate as i64) > now()
    }
}

#[derive(Debug, Clone)]
pub struct Buffer {
    pub type_: i32,
    pub is_exist: bool,
    pub begin_date: NaiveDateTime,
    pub valid_date: i32,
    pub value: i32,
    pub valid_count: i32,
    pub template_id: i32,
    pub data: String,
}

/// EventRewardProcessInfo (PlayerExtra.m_eventInfo).
#[derive(Debug, Clone, Copy)]
pub struct EventProcess {
    pub active_type: i32,
    pub conditions: i32,
    pub award_got: i32,
}

/// What LoadFromDatabase leaves in the GamePlayer (PlayerCharacter + inventories + sub-objects).
pub struct PlayerData {
    /// PlayerInfo: the SP_Users_SingleByUserID row; setters change it in place (`R::set`).
    pub row: R,
    pub match_info: MatchInfo,
    pub texp: Texp,
    pub extra: Extra,
    pub equip: Inventory,
    pub prop: Inventory,
    pub consortia_bag: Inventory,
    pub bank: Inventory,
    pub store: Inventory,
    pub farm: Inventory,
    pub fight: Inventory,
    /// TempBag (4) and CaddyBag (5): not saved, empty at login.
    pub temp: Inventory,
    pub caddy: Inventory,
    /// GamePlayer.TempProperties["temp_place_{ItemID}"]: the equip slot an item left for the store.
    pub temp_places: std::collections::HashMap<i32, i32>,
    /// GamePlayer.CountFunction2 (isPassCheckCode).
    pub count_function2: i32,
    pub ranks: Vec<UserRank>,
    /// PlayerRank.m_removeRank (saved with IsExit = false).
    pub removed_ranks: Vec<UserRank>,
    pub ach: crate::achievement::AchInventory,
    pub buffers: Vec<Buffer>,
    /// The rest of BufferList's state (buffer.rs).
    pub buf: crate::buffer::BufState,
    pub event_process: Vec<EventProcess>,
    pub weakless: Vec<u8>,
    pub vip_next_level_days_needed: i32,
    /// PetInventory (with EatPets and GamePlayer.Pet).
    pub pets: crate::pet::PetBag,
    /// PlayerFarm (the farm bag 13 is `farm`).
    pub farmland: crate::farm::PlayerFarm,
    /// GamePlayer.HoGiap: the pet equips' moe guard of the last UpdatePlayerProperties.
    pub ho_giap: i32,
    /// GamePlayer.m_showPP (PlayerProp.ViewCurrent sends 167 once it is set).
    pub show_pp: bool,
    /// GamePlayer.m_MainWeapon / m_currentSecondWeapon: ItemID of the item last seen in slots 6/15.
    pub main_weapon: Option<i32>,
    pub second_weapon: Option<i32>,
    /// PlayerProp.Current["Texp"] (attack, defence, agility, luck, hp).
    pub prop_texp: [i32; 5],
    /// CardInventory (capacity 100, begin slot 5; 0-4 equipped).
    pub card_bag: crate::card::CardBag,
    /// QuestInventory.
    pub quests: crate::quest::QuestInventory,
    /// The GamePlayer events' invocation list (quest and achievement conditions), shared with
    /// `quests`.
    pub subs: crate::quest::Subs,
    /// GamePlayer.LastDrillUpTime (QuestFinishHandler's 1 s throttle).
    pub last_drill_up_time: NaiveDateTime,
    /// GamePlayer.LastOpenCard (the award handlers' throttle).
    pub last_open_card: NaiveDateTime,
    /// PlayerActives.Info (None until LoadFromDatabase).
    pub active: Option<crate::actives::ActiveSystemInfo>,
    /// PlayerActives' chicken box / lucky star state.
    pub actv: crate::actives::Actives,
    /// GamePlayer.TimeCheckHack (unix seconds): set at load and login, by each good 300.
    pub time_check_hack: i64,
    /// GamePlayer.userLabyrinthInfo and the clean-out timer.
    pub laby: crate::labyrinth::LabyState,
    /// PlayerInfo._antiAddiction / _antiDate, shared with GamePlayer for the ping.
    pub anti: Arc<AntiAddiction>,
}

/// PlayerInfo.AntiAddiction: the setter stores the value and _antiDate = DateTime.Now; the getter
/// adds the whole minutes since _antiDate.
#[derive(Debug, Default)]
pub struct AntiAddiction {
    value: AtomicI32,
    date_ms: AtomicI64,
}

impl AntiAddiction {
    pub fn new(value: i32) -> Self {
        let a = AntiAddiction::default();
        a.set(value);
        a
    }

    pub fn set(&self, value: i32) {
        self.value.store(value, Ordering::Relaxed);
        self.date_ms.store(ticks_ms(), Ordering::Relaxed);
    }

    pub fn get(&self) -> i32 {
        // (int)TimeSpan.TotalMinutes truncates toward zero
        let minutes = (ticks_ms() - self.date_ms.load(Ordering::Relaxed)) / 60_000;
        self.value.load(Ordering::Relaxed).wrapping_add(minutes as i32)
    }
}

impl PlayerData {
    pub fn id(&self) -> i32 {
        self.row.i32("UserID")
    }

    /// All the bags (PlayerData field order).
    pub fn bags(&self) -> impl Iterator<Item = &Inventory> {
        [&self.equip, &self.prop, &self.consortia_bag, &self.bank, &self.store, &self.farm, &self.fight, &self.temp, &self.caddy].into_iter()
    }

    /// GamePlayer.GetInventory(eBageType); None for the bags not ported (logged).
    pub fn bag_mut(&mut self, bag_type: i32) -> Option<&mut Inventory> {
        Some(match bag_type {
            0 => &mut self.equip,
            1 => &mut self.prop,
            3 => &mut self.fight,
            4 => &mut self.temp,
            5 => &mut self.caddy,
            11 => &mut self.consortia_bag,
            12 => &mut self.store,
            13 => &mut self.farm,
            51 => &mut self.bank,
            _ => {
                tracing::error!("Did not support this type bag: {bag_type} PlayerID: {}", self.id());
                return None;
            }
        })
    }

    pub fn bag(&self, bag_type: i32) -> Option<&Inventory> {
        Some(match bag_type {
            0 => &self.equip,
            1 => &self.prop,
            3 => &self.fight,
            4 => &self.temp,
            5 => &self.caddy,
            11 => &self.consortia_bag,
            12 => &self.store,
            13 => &self.farm,
            51 => &self.bank,
            _ => return None,
        })
    }

    /// Moves a bag out (an empty one of the same type stays), so two bags can be changed at once.
    pub fn take_bag(&mut self, bag_type: i32) -> Option<Inventory> {
        let b = self.bag_mut(bag_type)?;
        let empty = Inventory::with(b.bag_type, 0, 0, false, false);
        Some(std::mem::replace(b, empty))
    }

    pub fn put_bag(&mut self, bag: Inventory) {
        if let Some(b) = self.bag_mut(bag.bag_type) {
            *b = bag;
        }
    }

    /// GamePlayer.GetMedalNum.
    pub fn medal_num(&self) -> i32 {
        let mut n = self.prop.item_count(11408);
        if self.row.bool("IsConsortia") {
            n += self.consortia_bag.item_count(11408);
        }
        n + self.bank.item_count(11408)
    }

    /// PlayerExtra.GetEventProcess (created with zeros when missing).
    pub(crate) fn event_process(&mut self, active_type: i32) -> &mut EventProcess {
        if let Some(i) = self.event_process.iter().position(|e| e.active_type == active_type) {
            return &mut self.event_process[i];
        }
        self.event_process.push(EventProcess { active_type, conditions: 0, award_got: 0 });
        self.event_process.last_mut().unwrap()
    }
}

pub struct GamePlayer {
    pub id: i32,
    pub account: String,
    pub version: i32,
    pub client: Weak<ClientHandle>,
    pub data: tokio::sync::Mutex<Option<PlayerData>>,
    pub ping_start: AtomicI64,
    pub ping_time: AtomicI64,
    /// PlayerState (ePlayerState: 1 Online/Manual, 2 Away), set by UserEnterSceneHandler.
    pub player_state: AtomicI32,
    /// Copies of PlayerCharacter members read from sync code (logs, ping, Center).
    nick: Mutex<Option<String>>,
    consortia: AtomicI32,
    anti_addiction: Mutex<Arc<AntiAddiction>>,
    /// typeVIP / VIPLevel copies (WorldMgr.ChangePlayerState writes the receiver's VIP fields).
    type_vip: AtomicI32,
    vip_level: AtomicI32,
    /// GamePlayer._friends: friend id -> Relation (0 friend, 1 black list), SP_Users_Friends_All at load.
    pub friends: Mutex<std::collections::HashMap<i32, i32>>,
    /// GamePlayer.LastChatTime (DateTime.Today at construction).
    pub last_chat: Mutex<NaiveDateTime>,
    /// PlayerFarm.Status (m_farmstatus): 0 out, 1 in the own farm, the own id in a friend's.
    pub farm_status: AtomicI32,
    /// GamePlayer.ViFarms: ids of the players that entered this player's farm.
    pub vi_farms: Mutex<Vec<i32>>,
}

fn ticks_ms() -> i64 {
    chrono::Local::now().timestamp_millis()
}

impl GamePlayer {
    pub fn new(id: i32, account: String, version: i32, client: Weak<ClientHandle>) -> Self {
        GamePlayer {
            id,
            account,
            version,
            client,
            data: tokio::sync::Mutex::new(None),
            ping_start: AtomicI64::new(0),
            ping_time: AtomicI64::new(0),
            player_state: AtomicI32::new(1),
            nick: Mutex::new(None),
            consortia: AtomicI32::new(0),
            anti_addiction: Mutex::new(Arc::new(AntiAddiction::default())),
            type_vip: AtomicI32::new(0),
            vip_level: AtomicI32::new(0),
            friends: Mutex::new(Default::default()),
            last_chat: Mutex::new(now().date().and_hms_opt(0, 0, 0).unwrap_or_default()),
            farm_status: AtomicI32::new(0),
            vi_farms: Mutex::new(Vec::new()),
        }
    }

    /// GamePlayer.ViFarmsAdd.
    pub fn vi_farms_add(&self, id: i32) {
        let mut v = self.vi_farms.lock();
        if !v.contains(&id) {
            v.push(id);
        }
    }

    pub fn nick_name(&self) -> Option<String> {
        self.nick.lock().clone()
    }

    pub fn consortia_id(&self) -> i32 {
        self.consortia.load(Ordering::Relaxed)
    }

    pub fn type_vip(&self) -> i32 {
        self.type_vip.load(Ordering::Relaxed)
    }

    pub fn vip_level(&self) -> i32 {
        self.vip_level.load(Ordering::Relaxed)
    }

    /// GamePlayer.IsBlackFriend.
    pub fn is_black_friend(&self, id: i32) -> bool {
        self.friends.lock().get(&id) == Some(&1)
    }

    pub fn set_consortia_id(&self, id: i32) {
        self.consortia.store(id, Ordering::Relaxed);
    }

    pub fn cache(&self, d: &PlayerData) {
        *self.nick.lock() = Some(d.row.str("NickName"));
        self.consortia.store(d.row.i32("ConsortiaID"), Ordering::Relaxed);
        self.type_vip.store(d.row.i32("typeVIP"), Ordering::Relaxed);
        self.vip_level.store(d.row.i32("VIPLevel"), Ordering::Relaxed);
        *self.anti_addiction.lock() = d.anti.clone();
    }

    pub fn ping_answered(&self) {
        self.ping_time.store(ticks_ms() - self.ping_start.load(Ordering::Relaxed), Ordering::Relaxed);
    }

    /// GameServer.PingCheck: SendPingTime.
    pub fn send_ping(&self) {
        if let Some(c) = self.client.upgrade() {
            self.ping_start.store(ticks_ms(), Ordering::Relaxed);
            let anti = self.anti_addiction.lock().get();
            out::send_ping_time(&c, anti);
        }
    }

    /// GamePlayer.SavePlayerInfo + SaveIntoDatabase (GameServer.SaveTimerProc).
    pub async fn save(&self, world: &World) {
        let mut g = self.data.lock().await;
        if let Some(d) = g.as_mut() {
            save::save_into_database(world, d).await;
            self.cache(d);
        }
    }

    /// GamePlayer.Quit: leave the waiting room, State = 0, SaveIntoDatabase, then
    /// WorldMgr.RemovePlayer (Center hears SendUserOffline).
    pub async fn quit(&self, world: &World) {
        // CurrentRoom.RemovePlayerUnsafe or WaitingRoom.RemovePlayer
        crate::rooms::quit(self.id).await;
        // ConsortiaTaskMgr.RemovePlayer (not ported), LittleGameWorldMgr.RemovePlayer
        crate::little_game::quit(world, self.id);
        // RoomMgr.WorldBossRoom.RemovePlayer
        crate::world_boss::quit(world, self.id).await;
        {
            let mut g = self.data.lock().await;
            if let Some(d) = g.as_mut() {
                if d.row.i32("Grade") == 1 {
                    // Level 1: a 7008 weapon is put in slot 6 (ItemInfo.CreateFromTemplate): not ported
                    tracing::warn!("Quit: the grade-1 weapon gift is not ported");
                }
                d.row.set("State", 0);
                save::save_into_database(world, d).await;
            }
        }
        world.remove_player(self.id, self.consortia_id());
    }
}

// ------------------------------------------------------------------------------- loaders

pub async fn rows(world: &World, db: DbName, proc_: &str, params: &[(&str, ddt_core::P)]) -> Vec<R> {
    match world.db.call(db, proc_, params).await {
        Ok(r) => r.into_rows(),
        Err(e) => {
            tracing::error!("{proc_}: {e:#}");
            Vec::new()
        }
    }
}

/// PlayerBussiness.GetUserBagByType + PlayerInventory.LoadFromDatabase (AddItemTo each row).
async fn load_bag(world: &World, bag: &mut Inventory, user_id: i32) {
    bag.user_id = user_id;
    for r in rows(world, DbName::Player, "SP_Users_BagByType", &[("@UserID", user_id.into()), ("@BagType", bag.bag_type.into())]).await {
        let item = ItemInfo::from_row(&r, world.template(r.i32("TemplateID")));
        let place = item.place;
        if is_wrong_place(&item) && place < 31 && bag.bag_type == 0 {
            // C# MoveItem(item.Place, FindFirstEmptySlot(31), count) on a slot the item was never
            // added to: the equip MoveItem returns false (empty source), so the item is left out
            // of the bag for this session (its row is untouched)
            if bag.find_first_empty_slot(31) == -1 {
                tracing::warn!("IsWrongPlace item {} with a full bag: GamePlayer.AddTemplate not ported", item.item_id);
            }
            continue;
        }
        bag.add_item_to(item, place);
    }
}

/// PlayerInventory.IsWrongPlace.
pub fn is_wrong_place(item: &ItemInfo) -> bool {
    match item.template.map(|t| t.category_id) {
        Some(7) | Some(27) => item.place != 6,
        Some(17) | Some(31) => item.place != 15,
        _ => false,
    }
}

/// Bussiness Base64.decodeToByteArray (byte i of group g lands at 4g+i; the 4th byte stays 0).
pub fn base64_decode(s: &str) -> Vec<u8> {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
    let b = s.as_bytes();
    let mut out = vec![0u8; b.len()];
    let mut q = [0u8; 4];
    let mut i = 0;
    while i < b.len() {
        for k in 0..4 {
            if i + k < b.len() {
                q[k] = CHARS.iter().position(|&c| c == b[i + k]).map(|p| p as u8).unwrap_or(255);
            }
        }
        let t = [
            q[0].wrapping_shl(2).wrapping_add((q[1] & 0x30) >> 4),
            ((q[1] & 0xF) << 4).wrapping_add((q[2] & 0x3C) >> 2),
            ((q[2] & 3) << 6).wrapping_add(q[3]),
        ];
        for k in 0..3 {
            if q[k + 1] == 64 {
                break;
            }
            if i + k < out.len() {
                out[i + k] = t[k];
            }
        }
        i += 4;
    }
    out
}

/// Bussiness Base64.encodeByteArray: 4 output chars per 4 input bytes (bytes i..i+2 of each
/// group of 4), cut to `len - 1` chars plus "=" (so the text keeps the array's length).
pub fn base64_encode(w: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
    let mut out = String::new();
    let mut i = 0;
    while i < w.len() {
        let mut d = [0u8; 3];
        for (k, slot) in d.iter_mut().enumerate().take(w.len().min(3)) {
            if k + i >= w.len() {
                break;
            }
            *slot = w[k + i];
        }
        let e = [(d[0] & 0xFC) >> 2, ((d[0] & 3) << 4) | (d[1] >> 4), ((d[1] & 0xF) << 2) | (d[2] >> 6), d[2] & 0x3F];
        for c in e {
            out.push(CHARS[c as usize] as char);
        }
        i += 4;
    }
    out.truncate(w.len().saturating_sub(1));
    out + "="
}

/// PlayerInfo.openFunction.
pub fn open_function(w: &mut [u8], step: i32) {
    let n = step - 1;
    let (index, bit) = ((n / 8) as usize, n % 8);
    if !w.is_empty() {
        if index < w.len() {
            w[index] |= 1 << bit;
        } else {
            tracing::error!("openFunction({step}): index {index} outside weaklessGuildProgress ({})", w.len());
        }
    }
}

/// GamePlayer.UpdateWeaklessGuildProgress: PlayerInfo.CheckLevelFunction + GAIN_ADDONE/OLD_PLAYER.
pub fn update_weakless(w: &mut [u8], grade: i32, is_old_player: bool) {
    const BY_GRADE: &[(i32, &[i32])] = &[
        (1, &[1, 95]),
        (2, &[18, 17, 7, 97, 99]),
        (3, &[19]),
        (4, &[3, 13, 27, 20]),
        (5, &[60, 14, 21]),
        (6, &[62, 15, 22, 33]),
        (7, &[64, 16, 32]),
        (8, &[66, 9]),
        (9, &[35]),
        (11, &[36, 76]),
        (12, &[77, 79]),
        (13, &[80, 82]),
        (14, &[83, 85]),
    ];
    for (above, steps) in BY_GRADE {
        if grade > *above {
            for s in *steps {
                open_function(w, *s);
            }
        }
    }
    if grade == 1 {
        open_function(w, 2); // GAIN_ADDONE
    }
    if is_old_player {
        open_function(w, 950); // OLD_PLAYER
    }
}

/// PlayerInfo.GetVIPNextLevelDaysNeeded.
pub fn vip_next_level_days_needed(level: i32, exp: i32) -> i32 {
    const T: [i32; 9] = [0, 100, 250, 550, 1250, 2200, 3100, 4100, 5650];
    if level != 0 && exp > 0 && level <= 8 {
        (T[level as usize] - exp) / 10
    } else {
        0
    }
}

fn match_from(r: &R) -> MatchInfo {
    MatchInfo {
        id: r.i32("ID"),
        daily_score: r.i32("dailyScore"),
        daily_win_count: r.i32("dailyWinCount"),
        daily_game_count: r.i32("dailyGameCount"),
        daily_league_first: r.bool("DailyLeagueFirst"),
        daily_league_last_score: r.i32("DailyLeagueLastScore"),
        weekly_score: r.i32("weeklyScore"),
        weekly_game_count: r.i32("weeklyGameCount"),
        weekly_ranking: r.i32("weeklyRanking"),
        add_day_prestge: r.i32("addDayPrestge"),
        total_prestige: r.i32("totalPrestige"),
        rest_count: r.i32("restCount"),
        league_grade: r.i32("leagueGrade"),
        league_items_get: r.i32("leagueItemsGet"),
        weekly_win_count: r.i32("WeeklyWinCount"),
        dirty: false,
    }
}

/// PlayerBattle.LoadFromDatabase (CreateInfo when there is no row; weeklyRanking = RankMgr rank).
async fn load_battle(world: &World, id: i32) -> MatchInfo {
    let mut m = match rows(world, DbName::Player, "SP_GetSingleUserMatchInfo", &[("@UserID", id.into())]).await.first() {
        Some(r) => match_from(r),
        None => MatchInfo { daily_league_first: true, weekly_ranking: 1000, rest_count: 30, dirty: true, ..Default::default() },
    };
    // RankMgr.FindRank: 1-based position in SP_UserMatch_All_DESC (C# reads a snapshot refreshed hourly)
    m.weekly_ranking = rows(world, DbName::Player, "SP_UserMatch_All_DESC", &[]).await.iter().position(|r| r.i32("UserID") == id).map(|p| p as i32 + 1).unwrap_or(0);
    m.dirty = true;
    m
}

/// PlayerRank.AddNewRank(id, days): a new title (or the existing one gets IsExit and EndDate),
/// then SendUserRanks.
fn add_new_rank(world: &World, c: &ClientHandle, d: &mut PlayerData, title: i32, days: i32) {
    let Some(t) = world.tables.new_titles.get(&title) else { return };
    let n = now();
    let id = d.id();
    match d.ranks.iter_mut().find(|r| r.new_title_id == title) {
        Some(r) => {
            r.is_exit = true;
            r.end_date = n + Duration::days(days as i64);
            r.dirty = true;
        }
        None => d.ranks.push(UserRank {
            id: 0,
            user_id: id,
            new_title_id: title,
            name: t.name.clone(),
            attack: 0,
            defence: 0,
            luck: 0,
            agility: 0,
            hp: 0,
            damage: 0,
            guard: 0,
            begin_date: n,
            end_date: n + Duration::days(days as i64),
            validate: days,
            is_exit: true,
            dirty: true,
        }),
    }
    out::send_user_ranks(c, id, &d.ranks);
}

/// PlayerRank.LoadFromDatabase: valid ranks are kept, the others removed (IsExit = false); then
/// the RankMgr date titles and the VIP titles; UpdateCurrentRank.
async fn load_ranks(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let id = d.id();
    let list = rows(world, DbName::Player, "SP_GetSingleUserRank", &[("@UserID", id.into())]).await;
    if list.is_empty() {
        // CreateRank: title 614 (ID 0: inserted on save)
        if let Some(t) = world.tables.new_titles.get(&614) {
            let n = now();
            d.ranks.push(UserRank {
                id: 0,
                user_id: id,
                new_title_id: 614,
                name: t.name.clone(),
                attack: 0,
                defence: 0,
                luck: 0,
                agility: 0,
                hp: 0,
                damage: 0,
                guard: 0,
                begin_date: n,
                end_date: n,
                validate: 0,
                is_exit: true,
                dirty: true,
            });
        }
    }
    for r in &list {
        let rank = UserRank {
            id: r.i32("ID"),
            user_id: r.i32("UserID"),
            new_title_id: r.i32("NewTitleID"),
            name: r.str("UserRank"),
            attack: r.i32("Attack"),
            defence: r.i32("Defence"),
            luck: r.i32("Luck"),
            agility: r.i32("Agility"),
            hp: r.i32("HP"),
            damage: r.i32("Damage"),
            guard: r.i32("Guard"),
            begin_date: r.dt("BeginDate"),
            end_date: r.dt("EndDate"),
            validate: r.i32("Validate"),
            is_exit: r.bool("IsExit"),
            // InitUserRank leaves the info clean
            dirty: false,
        };
        if rank.is_valid() {
            d.ranks.push(rank);
        } else {
            // RemoveRank only removes what is in m_rank: a rank that was never added stays as is
        }
    }
    let rd = world.rank_dates.lock().get(&id).copied();
    if let Some(rd) = rd {
        match rd.fight_power {
            1 => {
                add_new_rank(world, c, d, 602, 1);
                add_new_rank(world, c, d, 688, 1);
            }
            2 => add_new_rank(world, c, d, 689, 1),
            3 => add_new_rank(world, c, d, 690, 1),
            _ => {}
        }
        match rd.consortia_fight_power {
            1 => add_new_rank(world, c, d, 827, 1),
            2 => add_new_rank(world, c, d, 828, 1),
            3 => add_new_rank(world, c, d, 829, 1),
            _ => {}
        }
    }
    // !IsVIPExpire: the VIP titles
    if d.row.dt("VIPExpireDay").date() >= now().date() {
        let vip = d.row.i32("VIPLevel");
        for (lv, title) in [(5, 1035), (6, 1036), (7, 1037), (8, 1038)] {
            if vip >= lv {
                add_new_rank(world, c, d, title, 1);
            }
        }
    }
    // UpdateCurrentRank: the honorId title, when it is no longer valid, clears honorId/Honor
    let honor_id = d.row.i32("honorId");
    if let Some(i) = d.ranks.iter().position(|r| r.new_title_id == honor_id) {
        if !d.ranks[i].is_valid() {
            d.row.set("honorId", 0);
            d.row.set("Honor", "");
            let mut r = d.ranks.remove(i);
            r.is_exit = false;
            d.removed_ranks.push(r);
        }
    }
}

/// PlayerExtra.UpdateEventCondition(activeType, value): Conditions = max(Conditions, value), saved
/// (SP_UpdateUsersEventProcess) and sent (258).
pub async fn update_event_condition(world: &World, c: &ClientHandle, d: &mut PlayerData, active_type: i32, value: i32) {
    update_event_condition_ex(world, c, d, active_type, value, false, 0).await;
}

/// PlayerExtra.UpdateEventCondition(activeType, value, isPlus: true, 0).
pub async fn update_event_condition_plus(world: &World, c: &ClientHandle, d: &mut PlayerData, active_type: i32, value: i32) {
    update_event_condition_ex(world, c, d, active_type, value, true, 0).await;
}

/// PlayerExtra.UpdateEventCondition(activeType, value, isPlus, awardGot): Conditions += value when
/// isPlus, AwardGot = awardGot when not 0, Conditions at least value; saved, then
/// SendOpenNoviceActive.
pub async fn update_event_condition_ex(world: &World, c: &ClientHandle, d: &mut PlayerData, active_type: i32, value: i32, is_plus: bool, award_got: i32) {
    let id = d.id();
    let e = d.event_process(active_type);
    if is_plus {
        e.conditions += value;
    }
    if award_got != 0 {
        e.award_got = award_got;
    }
    if e.conditions < value {
        e.conditions = value;
    }
    let e = *e;
    save::update_users_event_process(world, id, &e).await;
    out::send_open_novice_active(world, c, active_type, e.conditions, e.award_got);
}

/// GamePlayer.LoadFromDatabase (+ the UpdateItemForUser loads it calls), C# order.
async fn load_from_database(world: &World, player: &GamePlayer, client: &Arc<ClientHandle>) -> Option<PlayerData> {
    let id = player.id;
    let row = match rows(world, DbName::Player, "SP_Users_SingleByUserID", &[("@UserID", id.into())]).await.into_iter().next() {
        Some(r) => r,
        None => {
            out::send_kitoff(client, &world.lang.t("UserLoginHandler.Forbid", &[]));
            client.disconnect();
            return None;
        }
    };
    let today = now().date();
    let match_info = load_battle(world, id).await;
    let texp = match rows(world, DbName::Player, "SP_Get_UserTexp_By_ID", &[("@UserID", id.into())]).await.first() {
        Some(r) => Texp {
            att: r.i32("attTexpExp"),
            def: r.i32("defTexpExp"),
            hp: r.i32("hpTexpExp"),
            luk: r.i32("lukTexpExp"),
            spd: r.i32("spdTexpExp"),
            texp_count: r.i32("texpCount"),
            texp_task_count: r.i32("texpTaskCount"),
            texp_task_date: r.dt("texpTaskDate"),
        },
        None => Texp::default(),
    };
    let mut d = PlayerData {
        match_info,
        texp,
        extra: Extra::default(),
        // GamePlayer constructor: capacity, type, beginSlot, autoStack, saveTodb
        equip: Inventory::with(0, 127, 31, true, true),
        prop: Inventory::with(1, 96, 0, true, true),
        consortia_bag: Inventory::with(11, 100, 0, true, true),
        bank: Inventory::with(51, 198, 0, true, true),
        store: Inventory::with(12, 20, 0, true, true),
        farm: Inventory::with(13, 30, 0, true, true),
        fight: Inventory::with(3, 3, 0, false, false),
        temp: Inventory::with(4, 60, 0, true, false),
        caddy: Inventory::with(5, 30, 0, true, false),
        temp_places: Default::default(),
        count_function2: 0,
        ranks: Vec::new(),
        removed_ranks: Vec::new(),
        ach: Default::default(),
        buffers: Vec::new(),
        buf: Default::default(),
        event_process: Vec::new(),
        weakless: base64_decode(&row.str("WeaklessGuildProgressStr")),
        vip_next_level_days_needed: 0,
        pets: crate::pet::PetBag::new(),
        farmland: crate::farm::PlayerFarm::new(),
        ho_giap: 0,
        show_pp: false,
        main_weapon: None,
        second_weapon: None,
        prop_texp: [0; 5],
        card_bag: Default::default(),
        quests: Default::default(),
        subs: Default::default(),
        last_drill_up_time: ddt_core::netfmt::dt_min(),
        last_open_card: ddt_core::netfmt::dt_min(),
        active: None,
        actv: crate::actives::Actives { lucky_start_turn: now(), ..Default::default() },
        time_check_hack: crate::misc::unix_now(),
        laby: crate::labyrinth::LabyState::new(world),
        // PlayerBussiness: AntiAddiction = (int)reader["AntiAddiction"] (the setter)
        anti: Arc::new(AntiAddiction::new(row.i32("AntiAddiction"))),
        row,
    };
    d.quests.subs = d.subs.clone();
    // m_battle.UpdateLeagueGrade (saved at once)
    let grade = d.row.i32("Grade");
    if grade < 30 {
        d.match_info.league_grade = 20;
    } else if grade < 40 {
        d.match_info.league_grade = 30;
    } else if grade <= 50 {
        d.match_info.league_grade = 40;
    }
    save::save_match_info(world, &mut d).await;
    // Texp.IsValidadteTexp: a task date before today resets the count
    if d.texp.texp_task_date.date() < today {
        d.texp.texp_count = 0;
    }
    // Out.SendUpdateInventorySlot(FightBag, [0, 1, 2])
    out::send_update_inventory_slot(client, id, &d.fight, &[0, 1, 2]);
    update_weakless(&mut d.weakless, grade, d.row.bool("IsOldPlayer"));
    let w = base64_encode(&d.weakless);
    d.row.set("WeaklessGuildProgressStr", w);
    // UpdateItemForUser: m_battle again (same row), then the bags in C# order, each one
    // GRID_GOODS of the slots it filled; the equip bag's commit runs UpdatePlayerProperties
    d.match_info = {
        let mut m = load_battle(world, id).await;
        m.league_grade = d.match_info.league_grade;
        m
    };
    load_bag(world, &mut d.equip, id).await;
    commit_equip(world, client, &mut d).await;
    load_bag(world, &mut d.prop, id).await;
    commit(client, id, &mut d.prop);
    load_bag(world, &mut d.consortia_bag, id).await;
    commit(client, id, &mut d.consortia_bag);
    load_bag(world, &mut d.bank, id).await;
    commit(client, id, &mut d.bank);
    load_bag(world, &mut d.store, id).await;
    commit(client, id, &mut d.store);
    // CardInventory.LoadFromDatabase (one 216 with every card)
    crate::card::load(world, client, &mut d).await;
    // QuestInventory.LoadFromDatabase (SendUpdateQuests 178 when the player has quests)
    crate::quest::load(world, client, &mut d).await;
    // AchievementInventory.LoadFromDatabase (228/229/231); EventLiveInventory: not ported.
    crate::achievement::load(world, client, &mut d).await;
    // BufferList.LoadFromDatabase (185 + 129/26 when a buffer starts or expires)
    crate::buffer::load(world, client, &mut d).await;
    let n = now();
    load_ranks(world, client, &mut d).await;
    let left_max = world.prop_i32("LeftRouterMaxDay");
    d.extra = match rows(world, DbName::Player, "SP_GetSingleUsersExtra", &[("@UserID", id.into())]).await.into_iter().next() {
        Some(r) => Extra {
            user_id: r.i32("UserID"),
            last_time_hot_spring: r.dt("LastTimeHotSpring"),
            last_free_time_hot_spring: r.dt("LastFreeTimeHotSpring"),
            min_hot_spring: r.i32("MinHotSpring"),
            free_send_mail_count: r.i32("FreeSendMailCount"),
            left_routte_count: if r.is_null("LeftRoutteCount") { left_max } else { r.i32("LeftRoutteCount") },
            left_routte_rate: if r.is_null("LeftRoutteRate") { 0.0 } else { r.str("LeftRoutteRate").trim().parse().unwrap_or(0.0) },
            row: Some(r),
            dirty: false,
        },
        // CreateUserExtra (its setters make it dirty)
        None => Extra {
            row: None,
            user_id: id,
            last_time_hot_spring: n,
            last_free_time_hot_spring: n,
            min_hot_spring: 60,
            free_send_mail_count: 0,
            left_routte_count: left_max,
            left_routte_rate: 0.0,
            dirty: true,
        },
    };
    d.event_process = rows(world, DbName::Player, "SP_Get_User_EventProcess", &[("@UserID", id.into())])
        .await
        .iter()
        .map(|r| EventProcess { active_type: r.i32("ActiveType"), conditions: r.i32("Conditions"), award_got: r.i32("AwardGot") })
        .collect();
    // PetInventory.LoadFromDatabase (one 68/1 with every pet)
    crate::pet::load(world, client, &mut d).await;
    load_bag(world, &mut d.farm, id).await;
    commit(client, id, &mut d.farm);
    // PlayerActives.LoadFromDatabase
    crate::actives::load(world, &mut d).await;
    // PlayerAvatarCollection: not loaded (phase 5)
    crate::quest::skip_fight_prop_quests(world, client, &mut d).await;
    // ChecVipkExpireDay
    if d.row.dt("VIPExpireDay").date() < today {
        d.row.set("CanTakeVipReward", false);
        d.row.set("typeVIP", 0);
    } else {
        let can = d.row.dt("LastVIPPackTime") < today.and_hms_opt(0, 0, 0).unwrap();
        d.row.set("CanTakeVipReward", can);
    }
    // UpdateLevel: GRADE_UP_ACTIVE condition (258), Level = LevelMgr.GetLevel(GP)
    let level = world.tables.level_of(d.row.i32("GP"));
    if level != d.row.i32("Grade") {
        // GamePlayer.Level's setter (daily record, level gifts...) is not ported
        tracing::warn!("UpdateLevel: grade {} -> {level} (level-up rewards not ported)", d.row.i32("Grade"));
        update_event_condition(world, client, &mut d, 1, level).await;
        d.row.set("Grade", level);
        crate::achievement::fire_local(client, &mut d, crate::quest::Ev::LevelUp { level });
    }
    update_event_condition(world, client, &mut d, 1, level).await;
    // OnLevelUp(Level)
    crate::achievement::fire_local(client, &mut d, crate::quest::Ev::LevelUp { level });
    let max = world.tables.max_level();
    if level == max {
        if let Some(l) = world.tables.levels.get(&max) {
            d.row.set("GP", l.0);
        }
    }
    // UpdatePet(m_petBag.GetPetIsEquip())
    d.pets.update_active();
    // CheckNewDay
    if d.row.dt("NewDay").date() < today {
        new_day(world, client, &mut d).await;
    }
    // grade > 19: LoadGemStone (phase 5)
    load_pve_permission(world, client, &mut d);
    // _friends = GetFriendsIDAll (SP_Users_Friends_All; a later row of the same friend wins)
    {
        let list = rows(world, DbName::Player, "SP_Users_Friends_All", &[("@UserID", id.into())]).await;
        let mut f = player.friends.lock();
        f.clear();
        for r in list {
            f.insert(r.i32("FriendID"), r.i32("Relation"));
        }
    }
    d.row.set("State", 1);
    crate::store::clear_store_bag(world, client, &mut d).await;
    // ClearCaddyBag: the caddy bag is not loaded (phase 5)
    d.vip_next_level_days_needed = vip_next_level_days_needed(d.row.i32("VIPLevel"), d.row.i32("VIPExp"));
    // totemId > TotemMgr.MaxTotem() is clamped
    let max_totem = world.tables.totems.keys().copied().max().unwrap_or(0);
    if d.row.i32("totemId") > max_totem {
        d.row.set("totemId", max_totem);
    }
    // UpdateUserTexpInfo, UpdatePlayer, UpdateUserMatchInfo: before LoadRepute, which ranks the
    // FightPower saved by UpdatePlayer
    save::update_texp(world, &d).await;
    save::update_player(world, &mut d).await;
    save::save_match_info(world, &mut d).await;
    // LoadMedals / LoadRepute
    let medal = d.medal_num();
    d.row.set("Medal", medal);
    let repute = rows(world, DbName::Player, "SP_User_Repute", &[("@UserID", id.into())]).await.first().map(|r| r.i32("RowNumber")).unwrap_or(0);
    d.row.set("Repute", repute);
    // SaveIntoDatabase (writes the player row again, with Repute)
    save::save_into_database(world, &mut d).await;
    Some(d)
}

/// LoadFromDatabase's CheckNewDay branch.
async fn new_day(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) {
    // QuestInventory.Restart + LoadFromDatabase again (the quests are in the list twice, their
    // triggers too, as in C#), OnPlayerLogin
    crate::quest::restart(world, client, d).await;
    crate::quest::load(world, client, d).await;
    crate::quest::fire(world, client, d, crate::quest::Ev::PlayerLogin);
    let n = now();
    d.row.set("NewDay", n);
    d.row.set("BoxGetDate", n);
    d.row.set("Score", 0);
    // m_battle.Reset (saved at once)
    let m = &mut d.match_info;
    m.daily_score = 0;
    m.daily_win_count = 0;
    m.daily_game_count = 0;
    m.add_day_prestge = 0;
    m.rest_count = 30;
    m.league_items_get = 0;
    m.dirty = true;
    save::save_match_info(world, d).await;
    let e = &mut d.extra;
    e.min_hot_spring = 60;
    e.last_free_time_hot_spring = n;
    e.free_send_mail_count = 0;
    e.left_routte_count = world.prop_i32("LeftRouterMaxDay");
    e.left_routte_rate = 0.0;
    e.dirty = true;
    // ResetNoviceEvent: RECHANGE_MONEY (4), USE_MONEY (3); on Monday also 6 and 5
    let mut reset = vec![4, 3];
    if n.weekday() == chrono::Weekday::Mon {
        reset.extend([6, 5]);
    }
    let id = d.id();
    for t in reset {
        let e = d.event_process(t);
        e.award_got = 0;
        e.conditions = 0;
        let e = *e;
        save::update_users_event_process(world, id, &e).await;
    }
    d.row.set("MaxBuyHonor", 0);
    // Farm.ResetFarmProp: a no-op here, the farm is loaded later (LoadFarmLand); the daily
    // isArrange / buyExpRemainNum reset never happens (CSHARP_BUGS_TODO)
    // AccumulativeUpdate
    let days = d.row.i32("accumulativeLoginDays");
    if days < 7 {
        d.row.set("accumulativeLoginDays", if days == 0 { 1 } else { days + 1 });
    }
    // ChangeDailyExpVip: VIP exp per day (ShopMgr VIP card) is not ported; nothing changes for a
    // player without VIP exp
    if d.row.i32("VIPLevel") < 9 && (d.row.i32("typeVIP") > 0 || d.row.i32("VIPExp") > 0) {
        tracing::warn!("ChangeDailyExpVip not ported (player {id})");
    }
    let _ = client;
}

/// GamePlayer.LoadPvePermission: SetPvePermission for each PveInfo below the grade; every success
/// (also the Easy level that keeps '1') fires OnPropertiesChanged (38 + 67).
fn load_pve_permission(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    const CHARS: [char; 4] = ['1', '3', '7', 'F'];
    let stored = d.row.str("PvePermission");
    let mut perm: Vec<char> = if stored.is_empty() { vec!['1'; 50] } else { stored.chars().collect() };
    let grade = d.row.i32("Grade");
    for &(pid, limit) in &world.tables.pve_infos {
        if grade > limit {
            let level: usize = if matches!(pid, 1 | 2 | 7 | 12 | 13) { 0 } else { 1 };
            let need = CHARS[if level == 0 { 0 } else { level - 1 }];
            if pid > 0 && pid as usize <= perm.len() && perm[pid as usize - 1] == need {
                perm[pid as usize - 1] = CHARS[level];
                d.row.set("PvePermission", perm.iter().collect::<String>());
                props::on_properties_changed(c, d);
            }
        }
    }
}

/// PlayerInventory.CommitChanges -> UpdateChangedPlaces: one GRID_GOODS of the changed places.
pub fn commit(client: &Arc<ClientHandle>, id: i32, bag: &mut Inventory) {
    if !bag.changed.is_empty() {
        let places = std::mem::take(&mut bag.changed);
        out::send_update_inventory_slot(client, id, bag, &places);
    }
}

/// PlayerEquipInventory.UpdateChangedPlaces: the first changed equip slot (< 31) gets IsBinds and,
/// when unused, IsUsed + BeginDate = now; the GRID_GOODS; then UpdatePlayerProperties when an
/// equip slot changed.
pub async fn commit_equip(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) {
    let first = d.equip.changed.iter().copied().find(|s| (0..31).contains(s));
    if let Some(slot) = first {
        if let Some(item) = d.equip.items[slot as usize].as_mut() {
            item.is_binds = true;
            if !item.is_used {
                item.is_used = true;
                item.begin_date = now();
            }
            item.dirty = true;
        }
    }
    let id = d.id();
    commit(client, id, &mut d.equip);
    if first.is_some() {
        props::update_player_properties(world, client, d).await;
    }
}

/// GamePlayer.Login: WorldMgr.AddPlayer, LoadFromDatabase, then the hall packets. Returns the
/// consortia id for SendUserOnline, None when the login failed.
pub async fn login(world: &Arc<World>, client: &Arc<ClientHandle>, player: &Arc<GamePlayer>) -> Option<i32> {
    if !world.add_player(player.id, client.clone()) {
        return None;
    }
    let mut guard = player.data.lock().await;
    let Some(mut d) = load_from_database(world, player, client).await else {
        world.remove_player(player.id, 0);
        return None;
    };
    // Login: BoxGetDate not today resets the box counters
    if d.row.dt("BoxGetDate").date() != now().date() {
        d.row.set("AlreadyGetBox", 0);
        d.row.set("BoxProgression", 0);
    }
    let consortia = d.row.i32("ConsortiaID");
    out::send_login_success(world, client, &d);
    if world.little.is_open() {
        crate::little_game::send_little_game_actived(world, client);
    }
    out::send_update_public_player(client, &d);
    out::send_weakless_guild_progress(client, d.id(), &d.weakless);
    // ProcessConsortiaAndPet: processors only
    out::send_date_time(client);
    out::send_daily_award(client, &d);
    // LoadMarryMessage: marriage messages (phase 4); m_playerProp.ViewCurrent (ShowPP still false:
    // nothing sent), then m_showPP = true
    d.show_pp = true;
    out::send_user_ranks(client, player.id, &d.ranks);
    // UpdateHonor (honorId != 0): phase 5
    if d.row.i32("honorId") != 0 {
        tracing::warn!("Login: UpdateHonor({}) not ported", d.row.i32("honorId"));
    }
    crate::farm::load(world, &mut d).await;
    out::send_open_vip(client, &d);
    props::update_player_properties(world, client, &mut d).await;
    // PetBag.UpdateEatPets
    crate::pet::send_eat_pets_info(client, d.id(), &d.pets.eat);
    // Actives.SendEvent: chicken box / lucky star activities when open
    if world.prop_date("NewChickenEndTime").map(|e| now().date() < e.date()).unwrap_or(false) {
        out::send_chicken_box_open(world, client, d.id());
    }
    if world.prop_date("LuckStarActivityEndDate").map(|e| now().date() < e.date()).unwrap_or(false) {
        out::send_luck_star_open(client, d.id());
    }
    out::send_enthrall_light(client);
    out::send_avatar_collect(client);
    out::send_edictum_version(world, client);
    out::send_buffer_list(client, player.id, &d.buffers);
    crate::achievement::send_update_achievement_data(client, player.id, &d.ach.data);
    d.time_check_hack = crate::misc::unix_now();
    // OpenAllNoviceActive (reads SP_Get_User_EventProcess again)
    for r in rows(world, DbName::Player, "SP_Get_User_EventProcess", &[("@UserID", player.id.into())]).await {
        out::send_open_novice_active(world, client, r.i32("ActiveType"), r.i32("Conditions"), r.i32("AwardGot"));
    }
    // grade >= 30: SendPlayerFigSpiritinit (gem stones): phase 5
    out::send_update_first_recharge(client, d.row.bool("IsRecharged"), d.row.bool("IsGetAward"));
    // ChargeToUser, ConsortiaTaskMgr.AddPlayer: not ported
    crate::world_boss::send_open_login(world, client);
    if world.prop_date("LeftRouterEndDate").map(|t| t > now()).unwrap_or(false) {
        out::send_left_roulete_open(world, client, &d.extra);
    }
    // ActiveSystemMgr.IsLeagueOpen is false until the league event starts: type 2
    out::send_league_notice(client, player.id, d.match_info.rest_count, 30, 2);
    out::send_guild_member_week_open_close(client, d.extra.user_id);
    out::send_necklace_strength(client, &d);
    player.cache(&d);
    *guard = Some(d);
    Some(consortia)
}

#[cfg(test)]
mod tests {
    #[test]
    fn weakless_base64_round_trip() {
        // rstestc1's WeaklessGuildProgressStr as the C# Road saved it
        let s = "//G/XfAhQgIABQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        let mut w = super::base64_decode(s);
        assert_eq!(super::base64_encode(&w), s);
        super::update_weakless(&mut w, 10, false);
        assert_eq!(super::base64_encode(&w), s);
    }

    #[test]
    fn chicken_end_time_parses() {
        let d = ddt_core::db::parse_net_date("2050/12/25 0:00:00").unwrap();
        assert_eq!(d.to_string(), "2050-12-25 00:00:00");
    }
}
