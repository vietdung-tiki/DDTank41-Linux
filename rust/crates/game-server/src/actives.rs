//! PlayerActives (Game.Server/GameUtils/PlayerActives.cs): the player's ActiveSystemInfo
//! (Sys_Active_System_Data), the chicken box (New_ChickenBox_Data), the lucky star and the
//! chick activation data, with ChickenBoxHandler (87) and ActivityPackageHandler (84).
//! Labyrinth: not ported.

use std::sync::Arc;

use chrono::{Datelike, Duration, NaiveDateTime};
use ddt_core::packet::Packet;
use ddt_core::{DbName, P, R};

use crate::bag::tr;
use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::out;
use crate::player::{rows, PlayerData};
use crate::world::{now, World};

/// eEventType.CHICKEN_BOX / LUCKY_STAR.
const CHICKEN_BOX: i32 = 3;
const LUCKY_STAR: i32 = 2;
const CHIKEN_BOX_COUNT: usize = 18;
const LUCKY_START_BOX_COUNT: usize = 14;
const FREE_FLUSH_TIME: i32 = 120;
const FLUSH_COINS: i32 = 15;
const DEFAULT_COINS: i32 = 500;
pub const COIN_TEMPLATE_ID: i32 = 201193;
/// EquipType.LUCKYSTAR_ID.
const LUCKYSTAR_ID: i32 = 201192;

/// EventAwardInfo (SP_EventAwardItem_All).
#[derive(Debug, Clone)]
pub struct EventAward {
    pub template_id: i32,
    pub count: i32,
    pub valid_date: i32,
    pub is_binds: bool,
    pub strengthen_level: i32,
    pub random: i32,
}

impl EventAward {
    pub fn from_row(r: &R) -> Self {
        EventAward {
            template_id: r.i32("TemplateID"),
            count: r.i32("Count"),
            valid_date: r.i32("ValidDate"),
            is_binds: r.bool("IsBinds"),
            strengthen_level: r.i32("StrengthenLevel"),
            random: r.i32("Random"),
        }
    }
}

/// LuckyStartToptenAwardInfo (SP_LuckyStart_Topten_Award_All).
#[derive(Debug, Clone)]
pub struct ToptenAward {
    pub id: i32,
    pub type_: i32,
    pub template_id: i32,
    pub validate: i32,
    pub count: i32,
    pub strengthen_level: i32,
    pub compose: [i32; 4],
    pub is_binds: bool,
}

impl ToptenAward {
    pub fn from_row(r: &R) -> Self {
        ToptenAward {
            id: r.i32("ID"),
            type_: r.i32("Type"),
            template_id: r.i32("TemplateID"),
            validate: r.i32("Validate"),
            count: r.i32("Count"),
            strengthen_level: r.i32("StrengthenLevel"),
            compose: [r.i32("AttackCompose"), r.i32("DefendCompose"), r.i32("AgilityCompose"), r.i32("LuckCompose")],
            is_binds: r.bool("IsBind"),
        }
    }
}

/// ActivitySystemItemInfo (SP_ActivitySystemItem_All).
#[derive(Debug, Clone)]
pub struct ActivityItem {
    pub quality: i32,
    pub template_id: i32,
    pub count: i32,
    pub valid_date: i32,
    pub is_bind: bool,
    pub strength_level: i32,
    pub compose: [i32; 4],
}

impl ActivityItem {
    pub fn from_row(r: &R) -> Self {
        ActivityItem {
            quality: r.i32("Quality"),
            template_id: r.i32("TemplateID"),
            count: r.i32("Count"),
            valid_date: r.i32("ValidDate"),
            is_bind: r.bool("IsBind"),
            strength_level: r.i32("StrengthLevel"),
            compose: [r.i32("AttackCompose"), r.i32("DefendCompose"), r.i32("AgilityCompose"), r.i32("LuckCompose")],
        }
    }
}

/// NewChickenBoxItemInfo (a DataObject: every setter marks it dirty, so new and loaded items are
/// dirty; only AddNewChickenBox clears it).
#[derive(Debug, Clone, Default)]
pub struct BoxItem {
    pub id: i32,
    pub user_id: i32,
    pub template_id: i32,
    pub count: i32,
    pub valid_date: i32,
    pub strengthen_level: i32,
    pub compose: [i32; 4],
    pub position: i32,
    pub is_selected: bool,
    pub is_seeded: bool,
    pub is_binds: bool,
    pub quality: i32,
    pub random: i32,
    pub dirty: bool,
}

impl BoxItem {
    /// TemplateID, StrengthenLevel, Count, ValidDate, the four composes.
    fn write_head(&self, p: &mut Packet) {
        p.write_int(self.template_id);
        p.write_int(self.strengthen_level);
        p.write_int(self.count);
        p.write_int(self.valid_date);
        for v in self.compose {
            p.write_int(v);
        }
    }

    /// write_head, Position, IsSelected, IsSeeded, IsBinds.
    fn write_full(&self, p: &mut Packet) {
        self.write_head(p);
        p.write_int(self.position);
        p.write_bool(self.is_selected);
        p.write_bool(self.is_seeded);
        p.write_bool(self.is_binds);
    }

    fn params(&self) -> Vec<(&'static str, P)> {
        vec![
            ("@ID", self.id.into()),
            ("@UserID", self.user_id.into()),
            ("@TemplateID", self.template_id.into()),
            ("@Count", self.count.into()),
            ("@ValidDate", self.valid_date.into()),
            ("@StrengthenLevel", self.strengthen_level.into()),
            ("@AttackCompose", self.compose[0].into()),
            ("@DefendCompose", self.compose[1].into()),
            ("@AgilityCompose", self.compose[2].into()),
            ("@LuckCompose", self.compose[3].into()),
            ("@Position", self.position.into()),
            ("@IsSelected", self.is_selected.into()),
            ("@IsSeeded", self.is_seeded.into()),
            ("@IsBinds", self.is_binds.into()),
        ]
    }
}

/// The PlayerActives state besides Info.
#[derive(Debug, Clone, Default)]
pub struct Actives {
    /// m_ChickenBoxRewards (None until EnterChickenBox).
    pub chicken: Option<Vec<BoxItem>>,
    /// m_RemoveChickenBoxRewards (Position -1: SP_UpdateNewChickenBox deletes them).
    pub chicken_removed: Vec<BoxItem>,
    /// m_LuckyStartRewards (None until ENTER_GAME).
    pub lucky: Option<Vec<BoxItem>>,
    /// m_award: the last START_TURN award.
    pub award: Option<BoxItem>,
    /// LuckyStartStartTurn (set when the player logs in).
    pub lucky_start_turn: NaiveDateTime,
}

#[derive(Debug, Clone)]
pub struct ActiveSystemInfo {
    pub id: i32,
    pub user_id: i32,
    pub can_eagle_eye_counts: i32,
    pub can_open_counts: i32,
    pub is_show_all: bool,
    pub last_flush_time: NaiveDateTime,
    pub chick_active_data: String,
    pub luckystar_coins: i32,
    pub active_money: i32,
    /// DataObject.IsDirty: every setter sets it (so a loaded info is dirty too); only
    /// AddActiveSystem clears it.
    pub dirty: bool,
}

/// PlayerActives.LoadFromDatabase: GetSingleActiveSystem, or CreateActiveSystemInfo.
pub async fn load(world: &World, d: &mut PlayerData) {
    let id = d.id();
    d.active = Some(match rows(world, DbName::Player, "SP_GetSingleActiveSystem", &[("@UserID", id.into())]).await.into_iter().next() {
        Some(r) => ActiveSystemInfo {
            id: r.i32("ID"),
            user_id: r.i32("UserID"),
            can_eagle_eye_counts: r.i32("canEagleEyeCounts"),
            can_open_counts: r.i32("canOpenCounts"),
            is_show_all: r.bool("isShowAll"),
            last_flush_time: r.dt("lastFlushTime"),
            chick_active_data: if r.is_null("ChickActiveData") { String::new() } else { r.str("ChickActiveData") },
            luckystar_coins: r.i32("LuckystarCoins"),
            active_money: r.i32("ActiveMoney"),
            dirty: true,
        },
        None => ActiveSystemInfo {
            id: 0,
            user_id: id,
            can_eagle_eye_counts: 5,
            can_open_counts: 5,
            is_show_all: true,
            last_flush_time: now(),
            chick_active_data: "0".into(),
            luckystar_coins: 500,
            active_money: 0,
            dirty: true,
        },
    });
}

/// PlayerActives.SaveToDatabase: UpdateActiveSystem (SP_Active_System_Data_Update) when the info
/// has an ID, else AddActiveSystem (SP_ActiveSystem_Add: the new ID back, dirty cleared).
pub async fn save(world: &World, d: &mut PlayerData) {
    save_info(world, d).await;
    // the chicken box: dirty rewards added (ID back, dirty cleared) or updated, then the removed
    // ones (C# never empties that list, so it re-deletes them on every save: same DB result).
    if let Some(list) = d.actv.chicken.as_mut() {
        for it in list.iter_mut().filter(|it| it.dirty) {
            if it.id > 0 {
                crate::save::call(world, "SP_UpdateNewChickenBox", &it.params()).await;
            } else if let Some(res) = crate::save::call(world, "SP_NewChickenBox_Add", &it.params()).await {
                if let Some(v) = res.outs.get("id").and_then(ddt_core::db::value_i64) {
                    it.id = v as i32;
                }
                it.dirty = false;
            }
        }
    }
    for it in std::mem::take(&mut d.actv.chicken_removed) {
        crate::save::call(world, "SP_UpdateNewChickenBox", &it.params()).await;
    }
}

async fn save_info(world: &World, d: &mut PlayerData) {
    let Some(a) = d.active.as_mut() else { return };
    if !a.dirty {
        return;
    }
    if a.id > 0 {
        crate::save::call(
            world,
            "SP_Active_System_Data_Update",
            &[
                ("@ID", a.id.into()),
                ("@UserID", a.user_id.into()),
                ("@canOpenCounts", a.can_open_counts.into()),
                ("@canEagleEyeCounts", a.can_eagle_eye_counts.into()),
                ("@lastFlushTime", a.last_flush_time.into()),
                ("@isShowAll", a.is_show_all.into()),
                ("@ChickActiveData", a.chick_active_data.clone().into()),
                ("@LuckystarCoins", a.luckystar_coins.into()),
                ("@ActiveMoney", a.active_money.into()),
            ],
        )
        .await;
    } else if let Some(res) = crate::save::call(
        world,
        "SP_ActiveSystem_Add",
        &[
            ("@ID", a.id.into()),
            ("@UserID", a.user_id.into()),
            ("@canEagleEyeCounts", a.can_eagle_eye_counts.into()),
            ("@canOpenCounts", a.can_open_counts.into()),
            ("@isShowAll", a.is_show_all.into()),
            ("@lastFlushTime", a.last_flush_time.into()),
            ("@ChickActiveData", a.chick_active_data.clone().into()),
            ("@LuckystarCoins", a.luckystar_coins.into()),
            ("@ActiveMoney", a.active_money.into()),
        ],
    )
    .await
    {
        if let Some(v) = res.outs.get("id").and_then(ddt_core::db::value_i64) {
            a.id = v as i32;
        }
        a.dirty = false;
    }
}

// ---- GamePlayer helpers ----

/// GamePlayer.SendHideMessage: SendMessage with type 3.
fn send_hide_message(c: &ClientHandle, msg: &str) {
    out::send_message(c, 3, msg);
}

/// GamePlayer.SendInsufficientMoney(type): 88 [byte type, false].
pub fn send_insufficient_money(c: &ClientHandle, id: i32, type_: u8) {
    let mut p = Packet::with_client(88, id);
    p.write_byte(type_);
    p.write_bool(false);
    c.send(&mut p);
}

/// AbstractPacketLib.SendAcademySystemNotice(text, isAlert): 141 [byte 17, text, isAlert].
fn send_academy_system_notice(c: &ClientHandle, text: &str, is_alert: bool) {
    let mut p = Packet::new(141);
    p.write_byte(17);
    p.write_string(text);
    p.write_bool(is_alert);
    c.send(&mut p);
}

/// GamePlayer.MoneyDirect(value, false, false): RemoveMoney + AddLog + UpdateProperties when
/// Money + MoneyLock cover it, else SendInsufficientMoney(0).
pub async fn money_direct(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, value: i32) -> bool {
    if value < 0 {
        return false;
    }
    if d.row.i32("Money") as i64 + d.row.i32("MoneyLock") as i64 >= value as i64 {
        crate::shop::remove_money(world, c, d, value).await;
        let log = format!("Tài khoản {}sử dụng {}xu ở tài khoản{}", d.row.str("UserName"), value, d.row.str("NickName"));
        crate::shop::add_log(world, d, "RemoveMoney", &log).await;
        crate::props::on_properties_changed(c, d);
        return true;
    }
    send_insufficient_money(c, d.id(), 0);
    false
}

fn is_active_money(world: &World) -> bool {
    world.prop("IsActiveMoney").map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(false)
}

/// GamePlayer.AddActiveMoney.
fn add_active_money(world: &World, c: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value <= 0 || !is_active_money(world) {
        return 0;
    }
    let Some(a) = d.active.as_mut() else { return 0 };
    a.active_money = a.active_money.wrapping_add(value);
    if a.active_money == i32::MIN {
        a.active_money = i32::MAX;
        out::send_message(c, 0, &tr(world, "GamePlayer.Msg9", &[]));
    } else {
        let total = a.active_money;
        send_hide_message(c, &tr(world, "GamePlayer.Msg1", &[&value, &total]));
    }
    value
}

/// Fisher-Yates over World::rng (ThreadSafeRandom.Shuffer / ShufferStatic).
fn shuffle<T>(world: &World, v: &mut [T]) {
    for i in (1..v.len()).rev() {
        let j = world.rand(i as i32 + 1) as usize;
        v.swap(i, j);
    }
}

fn prop_ints(world: &World, name: &str) -> Vec<i32> {
    world.prop(name).unwrap_or("").split(',').map(|v| v.trim().parse().unwrap_or(0)).collect()
}

// ---- EventAwardMgr ----

/// EventAwardMgr.GetNewChickenBoxAward / GetLuckyStartAward: one row among those whose Random
/// reaches a random bar (Random.Next(max Random)). None when the type has no rows (C# throws).
fn pick_award(world: &World, type_: i32, lucky: bool) -> Option<BoxItem> {
    let source = world.tables.event_awards.get(&type_)?;
    let max = source.iter().map(|s| s.random).max()?;
    let bar = world.rand(max.max(0));
    let round: Vec<&EventAward> = source.iter().filter(|s| s.random >= bar).collect();
    if round.is_empty() {
        return None;
    }
    let a = round[world.rand_range(0, round.len() as i32) as usize];
    Some(BoxItem {
        template_id: a.template_id,
        is_binds: a.is_binds,
        valid_date: a.valid_date,
        count: a.count,
        strengthen_level: a.strengthen_level,
        quality: world.template(a.template_id).map(|t| t.quality).unwrap_or(2),
        is_selected: lucky,
        is_seeded: lucky,
        random: if lucky { a.random } else { 0 },
        dirty: true,
        ..Default::default()
    })
}

/// PlayerActives.CreateChickenBoxAward / CreateLuckyStartAward: `count` awards of distinct
/// templates, positions 0.. (C# loops forever when the table has too few templates).
fn create_awards(world: &World, count: usize, type_: i32, lucky: bool) -> Vec<BoxItem> {
    let mut list: Vec<BoxItem> = Vec::new();
    let mut tries = 0;
    while list.len() < count && tries < 100_000 {
        tries += 1;
        if let Some(mut it) = pick_award(world, type_, lucky) {
            if !list.iter().any(|x| x.template_id == it.template_id) {
                it.position = list.len() as i32;
                list.push(it);
            }
        }
    }
    list
}

// ---- chicken box ----

/// PlayerActives.PayFlushView.
fn pay_flush_view(world: &World, d: &mut PlayerData) {
    let id = d.id();
    if let Some(a) = d.active.as_mut() {
        a.last_flush_time = now();
        a.is_show_all = true;
        a.can_open_counts = 5;
        a.can_eagle_eye_counts = 5;
        a.dirty = true;
    }
    // RemoveChickenBoxRewards
    if let Some(list) = d.actv.chicken.take() {
        for mut it in list.into_iter().filter(|it| it.id > 0) {
            it.position = -1;
            d.actv.chicken_removed.push(it);
        }
    }
    let mut list = create_awards(world, CHIKEN_BOX_COUNT, CHICKEN_BOX, false);
    for it in list.iter_mut() {
        it.user_id = id;
    }
    d.actv.chicken = Some(list);
}

/// PlayerActives.EnterChickenBox -> LoadChickenBox (SP_GetSingleNewChickenBox; PayFlushView when
/// the player has none).
async fn enter_chicken_box(world: &World, d: &mut PlayerData) {
    if d.actv.chicken.is_some() {
        return;
    }
    let list: Vec<BoxItem> = rows(world, DbName::Player, "SP_GetSingleNewChickenBox", &[("@UserID", d.id().into())])
        .await
        .iter()
        .map(|r| BoxItem {
            id: r.i32("ID"),
            user_id: r.i32("UserID"),
            template_id: r.i32("TemplateID"),
            count: r.i32("Count"),
            valid_date: r.i32("ValidDate"),
            strengthen_level: r.i32("StrengthenLevel"),
            compose: [r.i32("AttackCompose"), r.i32("DefendCompose"), r.i32("AgilityCompose"), r.i32("LuckCompose")],
            position: r.i32("Position"),
            is_selected: r.bool("IsSelected"),
            is_seeded: r.bool("IsSeeded"),
            is_binds: r.bool("IsBinds"),
            dirty: true,
            ..Default::default()
        })
        .collect();
    let empty = list.is_empty();
    d.actv.chicken = Some(list);
    if empty {
        pay_flush_view(world, d);
    }
}

/// PlayerActives.IsFreeFlushTime: less than freeFlushTime minutes since lastFlushTime.
fn is_free_flush_time(d: &PlayerData) -> bool {
    let Some(a) = d.active.as_ref() else { return false };
    let elapsed = (now() - a.last_flush_time).num_milliseconds() as f64 / 60000.0;
    FREE_FLUSH_TIME as f64 - elapsed > 0.0
}

/// PlayerActives.SendChickenBoxItemList: 87 [3, lastFlushTime, freeFlushTime, 0, 0, 0,
/// isShowAll, n, items].
fn send_chicken_box_item_list(c: &ClientHandle, d: &PlayerData) {
    let Some(a) = d.active.as_ref() else { return };
    let empty = Vec::new();
    let list = d.actv.chicken.as_ref().unwrap_or(&empty);
    let mut p = Packet::new(87);
    p.write_int(3);
    p.write_datetime(&a.last_flush_time);
    p.write_int(FREE_FLUSH_TIME);
    p.write_int(0); // freeRefreshBoxCount
    p.write_int(0); // freeEyeCount
    p.write_int(0); // freeOpenCardCount
    p.write_bool(a.is_show_all);
    p.write_int(list.len() as i32);
    for it in list {
        it.write_full(&mut p);
    }
    c.send(&mut p);
}

/// PlayerActives.RandomPosition: shuffle the rewards, keeping the position sequence.
fn random_position(world: &World, d: &mut PlayerData) {
    let Some(list) = d.actv.chicken.as_mut() else { return };
    let positions: Vec<i32> = list.iter().map(|x| x.position).collect();
    shuffle(world, list);
    for (it, pos) in list.iter_mut().zip(positions) {
        it.position = pos;
        it.dirty = true;
    }
}

// ---- lucky star ----

/// PlayerActives.CreateLuckyStartAward: 14 awards, the first replaced by the coin, shuffled.
fn create_lucky_start_award(world: &World, d: &mut PlayerData) {
    let mut list = create_awards(world, LUCKY_START_BOX_COUNT, LUCKY_STAR, true);
    let coin = BoxItem { template_id: COIN_TEMPLATE_ID, count: 1, is_binds: true, quality: 1, dirty: true, ..Default::default() };
    if list.is_empty() {
        list.push(coin);
    } else {
        list[0] = coin;
    }
    shuffle(world, &mut list);
    d.actv.lucky = Some(list);
}

/// SendLuckStarAllGoodsInfo: 87 [21, coins, begin, end, minUseNum, n, items + Quality].
fn send_luck_star_all_goods_info(world: &World, c: &ClientHandle, d: &PlayerData) {
    let mut p = Packet::with_client(87, d.id());
    p.write_int(21);
    p.write_int(d.active.as_ref().map(|a| a.luckystar_coins).unwrap_or(0));
    let dt = |n: &str| world.prop_date(n).unwrap_or_else(ddt_core::netfmt::dt_min);
    p.write_datetime(&dt("LuckStarActivityBeginDate"));
    p.write_datetime(&dt("LuckStarActivityEndDate"));
    p.write_int(world.prop_i32("MinUseNum"));
    let empty = Vec::new();
    let list = d.actv.lucky.as_ref().unwrap_or(&empty);
    p.write_int(list.len() as i32);
    for it in list {
        it.write_head(&mut p);
        p.write_bool(it.is_binds);
        p.write_int(it.quality);
    }
    c.send(&mut p);
}

/// SendLuckStarRewardRank: 87 [27, n, top ten awards].
fn send_luck_star_reward_rank(world: &World, c: &ClientHandle, id: i32) {
    let mut p = Packet::with_client(87, id);
    p.write_int(27);
    p.write_int(world.tables.lucky_topten.len() as i32);
    for a in &world.tables.lucky_topten {
        p.write_int(a.template_id);
        p.write_int(a.strengthen_level);
        p.write_int(a.count);
        p.write_int(a.validate);
        for v in a.compose {
            p.write_int(v);
        }
        p.write_bool(a.is_binds);
        p.write_int(a.type_);
    }
    c.send(&mut p);
}

/// SendLuckStarRewardRecord: 87 [22, n, (TemplateID, Count, nickName)].
fn send_luck_star_reward_record(world: &World, c: &ClientHandle, id: i32) {
    let records = world.luck_star_records.lock().clone();
    let mut p = Packet::with_client(87, id);
    p.write_int(22);
    p.write_int(records.len() as i32);
    for (tid, count, nick) in &records {
        p.write_int(*tid);
        p.write_int(*count);
        p.write_string(nick);
    }
    c.send(&mut p);
}

/// The weighted pick of PlayerActives.GetAward over `list` (Random ranges in order).
fn weighted<'a>(world: &World, list: &[&'a BoxItem]) -> Option<&'a BoxItem> {
    let max: i32 = list.iter().map(|x| x.random).sum();
    let v = world.rand(max.max(0));
    let mut start = 0;
    for it in list {
        let end = start + it.random;
        if v >= start && end > v {
            return Some(*it);
        }
        start = end;
    }
    None
}

/// PlayerActives.GetAward: a random fallback, then the Random-weighted pick; the coin is
/// re-drawn among the others unless Random.Next(100) <= 3.
fn get_award(world: &World, list: &[BoxItem]) -> Option<BoxItem> {
    if list.is_empty() {
        return None;
    }
    let mut award = &list[world.rand(list.len() as i32 - 1) as usize];
    let all: Vec<&BoxItem> = list.iter().collect();
    if let Some(a) = weighted(world, &all) {
        award = a;
    }
    if award.template_id == COIN_TEMPLATE_ID && world.rand(100) > 3 {
        let temps: Vec<&BoxItem> = list.iter().filter(|x| x.template_id != COIN_TEMPLATE_ID).collect();
        if let Some(a) = weighted(world, &temps) {
            award = a;
        }
    }
    Some(award.clone())
}

/// PlayerActives.SendLuckStarTurnGoodsInfo: draw, coins += 15, 87 [23, coins, award], the coin
/// pays out the pot (ActiveMoney, or Money when IsActiveMoney is off) and resets it; then
/// ActiveSystemMgr.UpdateLuckStarRewardRecord (+ Center 90/4, which the Center ignores).
async fn send_luck_star_turn_goods_info(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) {
    let Some(award) = d.actv.lucky.as_ref().and_then(|l| get_award(world, l)) else { return };
    d.actv.award = Some(award.clone());
    let coins = match d.active.as_mut() {
        Some(a) => {
            a.luckystar_coins += FLUSH_COINS;
            a.dirty = true;
            a.luckystar_coins
        }
        None => return,
    };
    let mut p = Packet::with_client(87, d.id());
    p.write_int(23);
    p.write_int(coins);
    award.write_head(&mut p);
    p.write_bool(award.is_binds);
    c.send(&mut p);
    if award.template_id == COIN_TEMPLATE_ID {
        if is_active_money(world) {
            add_active_money(world, c, d, coins);
        } else {
            crate::mail::add_money(world, c, d, coins).await;
        }
        if let Some(a) = d.active.as_mut() {
            a.luckystar_coins = DEFAULT_COINS;
        }
    }
    {
        let mut rec = world.luck_star_records.lock();
        if rec.len() > 10 {
            rec.clear();
        }
        rec.push((award.template_id, award.count, d.row.str("NickName")));
    }
    let mut p = Packet::new(90);
    p.write_byte(4);
    p.write_int(d.id());
    p.write_string(&d.row.str("NickName"));
    p.write_int(award.template_id);
    p.write_int(award.count);
    p.write_int(d.row.i32("typeVIP"));
    world.send_center(&mut p);
}

/// ChickenBoxHandler (87).
pub async fn chicken_box(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    if d.active.is_none() {
        return Ok(());
    }
    let cmd = pkg.read_int()?;
    let id = d.id();
    match cmd {
        // TAKEOVERCARD
        13 => {
            let position = pkg.read_int()?;
            if d.row.bool("HasBagPassword") && d.row.bool("IsLocked") {
                out::send_message(c, 0, &tr(world, "Bag.Locked", &[]));
                return Ok(());
            }
            let mut counts = d.active.as_ref().map(|a| a.can_open_counts).unwrap_or(0);
            if counts <= 0 {
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg9", &[]));
                return Ok(());
            }
            let idx = d.actv.chicken.as_ref().and_then(|l| l.iter().position(|x| x.position == position && !x.is_selected));
            let Some(idx) = idx else {
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg1", &[]));
                return Ok(());
            };
            if let Some(it) = d.actv.chicken.as_mut().map(|l| &mut l[idx]) {
                it.is_binds = true;
                it.is_selected = true;
                it.dirty = true;
            }
            let prices = prop_ints(world, "NewChickenOpenCardPrice");
            counts = counts.min(prices.len() as i32);
            let need = prices.get((counts - 1).max(0) as usize).copied().unwrap_or(0);
            if !money_direct(world, c, d, need).await {
                return Ok(());
            }
            let item = d.actv.chicken.as_ref().map(|l| l[idx].clone()).unwrap_or_default();
            let mut p = Packet::new(87);
            p.write_int(4);
            item.write_full(&mut p);
            p.write_int(0); // freeOpenCardCount
            c.send(&mut p);
            let Some(t) = world.template(item.template_id) else { return Ok(()) };
            let mut award = ItemInfo::create_from_template(t, 1, 105);
            award.is_binds = item.is_binds;
            award.valid_date = item.valid_date;
            let bt = crate::bag::template_bag_type(t.category_id);
            crate::mail::add_template_named(world, c, d, award, bt, "OtherTypeGet", &tr(world, "ChickenBoxHandler.Msg7", &[])).await;
            out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg8", &[&t.name, &item.count]));
            if let Some(a) = d.active.as_mut() {
                a.can_open_counts -= 1;
                if a.can_open_counts == 0 {
                    let mut p = Packet::new(87);
                    p.write_int(6);
                    c.send(&mut p);
                }
            }
        }
        // USEEAGLEEYE
        11 => {
            let position = pkg.read_int()?;
            let mut counts = d.active.as_ref().map(|a| a.can_eagle_eye_counts).unwrap_or(0);
            if counts <= 0 {
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg2", &[]));
                return Ok(());
            }
            let idx = d.actv.chicken.as_ref().and_then(|l| l.iter().position(|x| x.position == position && !x.is_seeded));
            let Some(idx) = idx else {
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg1", &[]));
                return Ok(());
            };
            let prices = prop_ints(world, "NewChickenEagleEyePrice");
            counts = counts.min(prices.len() as i32);
            let need = prices.get((counts - 1).max(0) as usize).copied().unwrap_or(0);
            if !money_direct(world, c, d, need).await {
                return Ok(());
            }
            let item = match d.actv.chicken.as_mut().map(|l| &mut l[idx]) {
                Some(it) => {
                    it.is_seeded = true;
                    it.dirty = true;
                    it.clone()
                }
                None => return Ok(()),
            };
            let mut p = Packet::new(87);
            p.write_int(7);
            item.write_full(&mut p);
            p.write_int(0); // freeEyeCount
            c.send(&mut p);
            if let Some(a) = d.active.as_mut() {
                a.can_eagle_eye_counts -= 1;
            }
        }
        // FLUSHCHICKENVIEW
        14 => {
            if is_free_flush_time(d) {
                if money_direct(world, c, d, world.prop_i32("NewChickenFlushPrice")).await {
                    pay_flush_view(world, d);
                    send_chicken_box_item_list(c, d);
                    out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg3", &[]));
                }
            } else {
                pay_flush_view(world, d);
                send_chicken_box_item_list(c, d);
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg4", &[]));
            }
        }
        // AllITEMSHOW
        12 => {
            send_chicken_box_item_list(c, d);
            pay_flush_view(world, d);
        }
        // CLICKSTARTBNT
        15 => {
            if let Some(a) = d.active.as_mut() {
                a.is_show_all = false;
            }
            random_position(world, d);
            let mut p = Packet::new(87);
            p.write_int(5);
            p.write_bool(true);
            c.send(&mut p);
        }
        // ENTERCHICKENVIEW
        10 => {
            enter_chicken_box(world, d).await;
            send_chicken_box_item_list(c, d);
        }
        // ENTER_GAME
        31 => {
            let money = 2500;
            if d.row.i32("Money") < money {
                send_academy_system_notice(c, &format!("Cần {money} xu để sử dụng tính năng!"), true);
                return Ok(());
            }
            out::send_message(c, 0, &format!("Đã trừ {money} xu khi bắt đầu mở tính năng!"));
            crate::shop::remove_money(world, c, d, money).await;
            crate::save::update_player(world, d).await;
            create_lucky_start_award(world, d);
            send_luck_star_all_goods_info(world, c, d);
            send_luck_star_reward_rank(world, c, id);
            send_luck_star_reward_record(world, c, id);
        }
        // CLOSE_GAME
        32 => {}
        // START_TURN (one turn per 7 s)
        33 => {
            if d.actv.lucky_start_turn + Duration::seconds(7) > now() {
                out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg6", &[]));
                return Ok(());
            }
            if let Some(t) = world.template(LUCKYSTAR_ID) {
                let bt = crate::bag::template_bag_type(t.category_id);
                if d.bag(bt).map(|b| b.item_count(LUCKYSTAR_ID) > 0).unwrap_or(false) {
                    if let Some(b) = d.bag_mut(bt) {
                        b.remove_template(LUCKYSTAR_ID, 1);
                    }
                    crate::bag::commit_bag(world, c, d, bt).await;
                    // ChangeLuckyStartAwardPlace (C# throws when ENTER_GAME never ran)
                    let Some(mut list) = d.actv.lucky.take() else { return Ok(()) };
                    shuffle(world, &mut list);
                    d.actv.lucky = Some(list);
                    send_luck_star_turn_goods_info(world, c, d).await;
                } else {
                    out::send_message(c, 0, &tr(world, "ChickenBoxHandler.Msg5", &[&t.name]));
                }
            }
            d.actv.lucky_start_turn = now();
        }
        // TURN_COMPLETE: SendUpdateReward, then the award (C# compares the template's
        // CategoryID, not its TemplateID, with the coin id, so the coin is given as an item too;
        // and nothing stops a client from repeating it).
        34 => {
            let Some(award) = d.actv.award.clone() else { return Ok(()) };
            if award.template_id != COIN_TEMPLATE_ID {
                let mut p = Packet::with_client(87, id);
                p.write_int(24);
                p.write_int(award.template_id);
                p.write_int(award.count);
                p.write_string(&d.row.str("NickName"));
                c.send(&mut p);
            }
            if let Some(t) = world.template(award.template_id) {
                if t.category_id != COIN_TEMPLATE_ID {
                    let item = ItemInfo::create_from_template(t, award.count, 105);
                    let bt = crate::bag::template_bag_type(t.category_id);
                    crate::mail::add_template_named(world, c, d, item, bt, "OtherTypeGet", &tr(world, "ChickenBoxHandler.Msg10", &[])).await;
                }
            }
        }
        _ => tracing::debug!("NewChickenBoxPackageType.{cmd}"),
    }
    Ok(())
}

// ---- chick activation (UserChickActiveInfo in ChickActiveData) ----

#[derive(Debug, Clone)]
struct ChickData {
    is_key_opened: i32,
    key_opened_type: i32,
    key_opened_time: NaiveDateTime,
    every_day: NaiveDateTime,
    weekly: NaiveDateTime,
    after_three_days: NaiveDateTime,
    current_lv_award: i32,
}

/// DateTime.ToShortDateString (invariant culture).
fn short_date(d: &NaiveDateTime) -> String {
    d.format("%m/%d/%Y").to_string()
}

fn midnight(d: NaiveDateTime) -> NaiveDateTime {
    d.date().and_hms_opt(0, 0, 0).unwrap()
}

/// UserChickActiveInfo.StartOfWeek(dt, Saturday).
fn start_of_saturday_week(dt: NaiveDateTime) -> NaiveDateTime {
    let diff = (dt.weekday().num_days_from_sunday() as i64 - 6).rem_euclid(7);
    midnight(dt - Duration::days(diff))
}

/// UserChickActiveInfo.OnThreeDay: Friday, Saturday or Sunday.
fn on_three_day(dt: NaiveDateTime) -> bool {
    matches!(dt.weekday(), chrono::Weekday::Fri | chrono::Weekday::Sat | chrono::Weekday::Sun)
}

/// PlayerActives.GetChickActiveData ("0" becomes DefaultChickActiveData first). None when a
/// field does not parse (C# throws).
fn get_chick_data(d: &mut PlayerData) -> Option<ChickData> {
    let a = d.active.as_mut()?;
    if a.chick_active_data == "0" {
        let n = now();
        let day = short_date(&n);
        a.chick_active_data = format!("0,0,{},{day},{day},{day},0", ddt_core::netfmt::dt_str(&n));
        a.dirty = true;
    }
    let f: Vec<&str> = a.chick_active_data.split(',').collect();
    if f.len() < 7 {
        return None;
    }
    let date = |s: &str| ddt_core::db::parse_net_date(s);
    Some(ChickData {
        is_key_opened: f[0].trim().parse().ok()?,
        key_opened_type: f[1].trim().parse().ok()?,
        key_opened_time: date(f[2])?,
        every_day: date(f[3])?,
        weekly: date(f[4])?,
        after_three_days: date(f[5])?,
        current_lv_award: f[6].trim().parse().ok()?,
    })
}

/// PlayerActives.SaveChickActiveData.
fn save_chick_data(d: &mut PlayerData, c: &ChickData) {
    if let Some(a) = d.active.as_mut() {
        a.chick_active_data = format!(
            "{},{},{},{},{},{},{}",
            c.is_key_opened,
            c.key_opened_type,
            ddt_core::netfmt::dt_str(&c.key_opened_time),
            short_date(&c.every_day),
            short_date(&c.weekly),
            short_date(&c.after_three_days),
            c.current_lv_award
        );
        a.dirty = true;
    }
}

/// The chick activation state after [2, sub]: the LOGIN (QUERY) and UPDATE packets.
fn write_chick_state(p: &mut Packet, ch: &ChickData) {
    let n = now();
    p.write_int(ch.is_key_opened);
    p.write_int(1);
    p.write_datetime(&ch.key_opened_time);
    p.write_int(ch.key_opened_type);
    let daily_open = ch.every_day.day() < n.day();
    for wd in [chrono::Weekday::Mon, chrono::Weekday::Tue, chrono::Weekday::Wed, chrono::Weekday::Thu, chrono::Weekday::Fri, chrono::Weekday::Sat, chrono::Weekday::Sun] {
        p.write_int(if daily_open && n.weekday() == wd { 0 } else { 1 });
    }
    let three = ch.after_three_days.day() < n.day() && on_three_day(n);
    for _ in 0..3 {
        p.write_int(if three { 0 } else { 1 });
    }
    let weekly = ch.weekly < start_of_saturday_week(n) && n.weekday() == chrono::Weekday::Sat;
    p.write_int(if weekly { 0 } else { 1 });
    p.write_int(ch.current_lv_award);
}

/// PlayerActives.SendUpdateChickActivation: 84 [2, 2, state].
fn send_update_chick_activation(c: &ClientHandle, d: &mut PlayerData) {
    let Some(ch) = get_chick_data(d) else { return };
    let mut p = Packet::new(84);
    p.write_int(2);
    p.write_int(2);
    write_chick_state(&mut p, &ch);
    c.send(&mut p);
}

/// ActivityPackageHandler (84): only CHICKACTIVATION (2) is live in the C# code.
pub async fn activity_package(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    if d.active.is_none() {
        return Ok(());
    }
    let cmd = pkg.read_int()?;
    if cmd != 2 {
        return Ok(());
    }
    let Some(mut ch) = get_chick_data(d) else { return Ok(()) };
    let type_ = pkg.read_int()?;
    match type_ {
        // QUERY
        3 => {
            let mut p = Packet::with_client(84, d.id());
            p.write_int(2);
            p.write_int(1);
            write_chick_state(&mut p, &ch);
            c.send(&mut p);
        }
        // OPENKEY
        1 => {
            let code = pkg.read_string()?;
            if code.chars().count() == 14 && ch.is_key_opened == 0 {
                let res = world.db.call(DbName::Player, "SP_Active_ChickCode", &[("@UserID", d.id().into()), ("@ActiveCode", code.into())]).await;
                let result = match res {
                    Ok(r) => r.ret().unwrap_or(3),
                    Err(e) => {
                        tracing::error!("SP_Active_ChickCode: {e:#}");
                        3
                    }
                };
                match result {
                    0 => {
                        // UserChickActiveInfo.Active
                        let n = now();
                        ch.is_key_opened = 1;
                        ch.key_opened_type = if d.row.i32("Grade") > 15 { 2 } else { 1 };
                        ch.key_opened_time = n;
                        ch.every_day = n - Duration::days(1);
                        ch.after_three_days = n - Duration::days(1);
                        ch.weekly = start_of_saturday_week(n) - Duration::days(7);
                        save_chick_data(d, &ch);
                        send_update_chick_activation(c, d);
                        out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.Success", &[]));
                    }
                    1 => out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.NotExit", &[])),
                    2 => out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.IsUsed", &[])),
                    _ => {}
                }
            }
        }
        // GETAWARD
        2 => {
            let award_type = pkg.read_int()?;
            let award_index = pkg.read_int()?;
            let n = now();
            if !(ch.is_key_opened == 1 && (ch.key_opened_time + Duration::days(60)).date() >= n.date()) {
                out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.NotActive", &[]));
                return Ok(());
            }
            const GRADE_VAL: [i32; 10] = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512];
            const LEVEL_NEED: [i32; 10] = [5, 10, 25, 30, 40, 45, 48, 50, 55, 60];
            const QUALITY: [i32; 10] = [10001, 10002, 10003, 10004, 10005, 10006, 10007, 10000, 10009, 10010];
            let vip2 = ch.key_opened_type == 2;
            let (quality, title, msg) = if award_type <= 7 && ch.every_day.day() < n.day() {
                ch.every_day = n;
                (if vip2 { 101 } else { 1 }, tr(world, "ActivityPackageHandler.ChickActivation.DaylyAward.Title", &[]), tr(world, "ActivityPackageHandler.ChickActivation.DaylyAward.Msg", &[]))
            } else if award_type <= 10 && ch.after_three_days.day() < n.day() && on_three_day(n) {
                ch.after_three_days = n;
                (if vip2 { 102 } else { 2 }, tr(world, "ActivityPackageHandler.ChickActivation.WeekenAward.Title", &[]), tr(world, "ActivityPackageHandler.ChickActivation.WeekenAward.Msg", &[]))
            } else if award_type == 11 && ch.weekly < start_of_saturday_week(n) && n.weekday() == chrono::Weekday::Sat {
                ch.weekly = start_of_saturday_week(n);
                (if vip2 { 103 } else { 3 }, tr(world, "ActivityPackageHandler.ChickActivation.WeeklyAward.Title", &[]), tr(world, "ActivityPackageHandler.ChickActivation.WeeklyAward.Msg", &[]))
            } else if award_type == 12 {
                // C# indexes the arrays first: an index outside 1..=10 throws
                let Some(k) = usize::try_from(award_index - 1).ok().filter(|k| *k < 10) else { return Ok(()) };
                if GRADE_VAL[k] > ch.current_lv_award && d.row.i32("Grade") >= LEVEL_NEED[k] && ch.key_opened_type == 1 {
                    ch.current_lv_award += GRADE_VAL[k];
                    let lv = LEVEL_NEED[k];
                    (QUALITY[k], tr(world, "ActivityPackageHandler.ChickActivation.LevelAward.Title", &[&lv]), tr(world, "ActivityPackageHandler.ChickActivation.LevelAward.Msg", &[&lv]))
                } else {
                    out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.NotFoundAward", &[]));
                    return Ok(());
                }
            } else {
                out::send_message(c, 0, &tr(world, "ActivityPackageHandler.ChickActivation.NotFoundAward", &[]));
                return Ok(());
            };
            // ActiveMgr.FindChickActivePakage(quality): ActivityType 40 rows of that Quality
            let my_sex = if d.row.bool("Sex") { 1 } else { 2 };
            let mut awards = Vec::new();
            for info in world.tables.activity_items.get(&40).into_iter().flatten().filter(|x| x.quality == quality) {
                let Some(t) = world.template(info.template_id) else { continue };
                if t.need_sex != 0 && t.need_sex != my_sex {
                    continue;
                }
                let mut item = ItemInfo::create_from_template(t, info.count, 102);
                item.count = info.count;
                item.is_binds = info.is_bind;
                item.valid_date = info.valid_date;
                item.strengthen_level = info.strength_level;
                item.attack_compose = info.compose[0];
                item.defend_compose = info.compose[1];
                item.agility_compose = info.compose[2];
                item.luck_compose = info.compose[3];
                awards.push(item);
            }
            if !awards.is_empty() {
                crate::mail::world_send_items_to_mail(world, awards, d.id(), &d.row.str("NickName"), &title, None).await;
                crate::mail::send_mail_response(world, d.id(), crate::mail::MAIL_RESP_RECEIVER);
            }
            save_chick_data(d, &ch);
            send_update_chick_activation(c, d);
            out::send_message(c, 0, &msg);
        }
        _ => tracing::debug!("ChickActivationType.{type_}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    #[test]
    fn saturday_week() {
        // 2026-12-16 is a Wednesday: the week started on Saturday 12-12
        assert_eq!(start_of_saturday_week(dt("2026-12-16 10:20:30")), dt("2026-12-12 00:00:00"));
        assert_eq!(start_of_saturday_week(dt("2026-12-19 23:00:00")), dt("2026-12-19 00:00:00"));
        assert_eq!(start_of_saturday_week(dt("2026-12-18 01:00:00")), dt("2026-12-12 00:00:00"));
        assert!(on_three_day(dt("2026-12-18 01:00:00")));
        assert!(!on_three_day(dt("2026-12-17 01:00:00")));
    }
}
