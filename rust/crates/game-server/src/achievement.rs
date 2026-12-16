//! Game.Server/Achievement: AchievementMgr (templates), AchievementInventory, BaseUserRecord and
//! the record conditions, plus the 230 handler.
//!
//! | code | C# | here |
//! |---|---|---|
//! | 228 | SendInitAchievements (login, then 229 with every record) | `load` |
//! | 229 | SendUpdateAchievements (one record, on each UpdateUserAchievement change) | `update`, `update_max` |
//! | 230 | AchievementFinishHandler | `finish` |
//! | 231 | SendUpdateAchievementData (login) | `load`, player.rs |
//!
//! AchievementMgr.ItemRecordType is a .NET `Hashtable` of the distinct CondictionTypes: its
//! enumeration order decides the order of the records InitUserRecord adds and the order
//! CreateCondition subscribes the conditions in, so `NetHashtable` replays the .NET 8 bucket
//! layout. The conditions go into the GamePlayer events' shared invocation list
//! (`QuestInventory::subs`, `Sub::Ach`), after the quests of the first LoadFromDatabase.
//!
//! Events raised for the record conditions: PlayerPropertyChanged (OnPropertiesChanged,
//! UpdateFightPower), LevelUp, PlayerAddItem (Gold, GiftToken, RichesRob, Medal), FightAddOffer,
//! FightOneBloodIsWin, GameOver, AfterKillingLiving, ItemStrengthen, AfterUsingItem and
//! PlayerLogin. Not raised because their C# sources are not ported: MissionOver /
//! MissionTurnOver (PvE), PlayerMarry,
//! PlayerDispatches, PlayerSpa, VIPUpgrade (Event_0), AcademyEvent. PlayerQuestFinish is never
//! raised in C# either (QuestBlue / QuestDaily / QuestGoodManCard never count).

use std::collections::HashMap;

use chrono::{Datelike, NaiveDateTime};
use ddt_core::packet::Packet;
use ddt_core::{DbName, R};

use crate::client::ClientHandle;
use crate::player::{rows, PlayerData};
use crate::quest::{Ev, Sub};
use crate::world::{now, World};

/// AchievementInfo (the columns the server uses).
#[derive(Clone, Debug)]
pub struct AchInfo {
    pub id: i32,
    pub need_max_level: i32,
    pub pre_achievement_id: String,
    pub is_other: i32,
    pub end_date: NaiveDateTime,
    pub point: i32,
}

/// AchievementConditionInfo.
#[derive(Clone, Copy, Debug)]
pub struct AchCond {
    pub type_: i32,
    pub para2: i32,
}

/// AchievementMgr.
#[derive(Default)]
pub struct AchMgr {
    pub infos: HashMap<i32, AchInfo>,
    conds: HashMap<i32, Vec<AchCond>>,
    /// Achievement_Goods: (RewardType, RewardPara).
    rewards: HashMap<i32, Vec<(i32, String)>>,
    /// ItemRecordType in its Hashtable enumeration order.
    pub record_types: Vec<i32>,
}

impl AchMgr {
    /// AchievementMgr.Reload: SP_Achievement_All, SP_Achievement_Condition_All,
    /// SP_Achievement_Reward_All (LoadItemRecordTypeInfoDB walks the condition rows in order).
    pub fn from_rows(achs: Vec<R>, conds: Vec<R>, rewards: Vec<R>) -> Self {
        let mut m = AchMgr::default();
        let mut ht = NetHashtable::new();
        for r in &conds {
            ht.add(r.i32("CondictionType"));
        }
        m.record_types = ht.keys();
        for r in &achs {
            let id = r.i32("ID");
            m.infos.entry(id).or_insert(AchInfo {
                id,
                need_max_level: r.i32("NeedMaxLevel"),
                pre_achievement_id: r.str("PreAchievementID"),
                is_other: r.i32("IsOther"),
                end_date: r.dt("EndDate"),
                point: r.i32("AchievementPoint"),
            });
        }
        for id in m.infos.keys() {
            m.conds.insert(
                *id,
                conds.iter().filter(|r| r.i32("AchievementID") == *id).map(|r| AchCond { type_: r.i32("CondictionType"), para2: r.i32("Condiction_Para2") }).collect(),
            );
            m.rewards.insert(*id, rewards.iter().filter(|r| r.i32("AchievementID") == *id).map(|r| (r.i32("RewardType"), r.str("RewardPara"))).collect());
        }
        m
    }

    pub fn conds(&self, id: i32) -> &[AchCond] {
        self.conds.get(&id).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

/// System.Collections.Hashtable (.NET 8) with int keys and no removals: enough of the bucket
/// layout (double hashing, expand to the next prime of twice the size, load factor 0.72) to
/// enumerate the keys in the same order (buckets from the last to the first).
struct NetHashtable {
    buckets: Vec<Option<i32>>,
    coll: Vec<bool>,
    count: usize,
    occupancy: usize,
    loadsize: usize,
}

const PRIMES: [usize; 72] = [
    3, 7, 11, 17, 23, 29, 37, 47, 59, 71, 89, 107, 131, 163, 197, 239, 293, 353, 431, 521, 631, 761, 919, 1103, 1327, 1597, 1931, 2333, 2801, 3371,
    4049, 4861, 5839, 7013, 8419, 10103, 12143, 14591, 17519, 21023, 25229, 30293, 36353, 43627, 52361, 62851, 75431, 90523, 108631, 130363, 156437,
    187751, 225307, 270371, 324449, 389357, 467237, 560689, 672827, 807403, 968897, 1162687, 1395263, 1674319, 2009191, 2411033, 2893249, 3471899,
    4166287, 4999559, 5999471, 7199369,
];

impl NetHashtable {
    fn new() -> Self {
        // Hashtable(): capacity 0 -> InitialSize 3, _loadsize = (int)(0.72f * 3)
        let mut h = NetHashtable { buckets: Vec::new(), coll: Vec::new(), count: 0, occupancy: 0, loadsize: 0 };
        h.buckets = vec![None; 3];
        h.coll = vec![false; 3];
        h.loadsize = Self::load(3);
        h
    }

    fn load(size: usize) -> usize {
        (0.72f32 * size as f32) as usize
    }

    fn get_prime(min: usize) -> usize {
        if let Some(p) = PRIMES.iter().find(|&&p| p >= min) {
            return *p;
        }
        let is_prime = |n: usize| n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0);
        ((min | 1)..).step_by(2).find(|&i| is_prime(i) && (i - 1) % 101 != 0).unwrap_or(min)
    }

    /// Hashtable.putEntry / the probe loop of Insert (no deleted buckets).
    fn put(buckets: &mut [Option<i32>], coll: &mut [bool], occupancy: &mut usize, key: i32) {
        let len = buckets.len() as u32;
        let seed = (key as u32) & 0x7FFF_FFFF;
        let incr = 1 + seed.wrapping_mul(101) % (len - 1);
        let mut b = seed % len;
        loop {
            let i = b as usize;
            if buckets[i].is_none() {
                buckets[i] = Some(key);
                return;
            }
            if !coll[i] {
                coll[i] = true;
                *occupancy += 1;
            }
            b = ((b as u64 + incr as u64) % len as u64) as u32;
        }
    }

    fn rehash(&mut self, size: usize) {
        self.occupancy = 0;
        let mut nb = vec![None; size];
        let mut nc = vec![false; size];
        for k in self.buckets.iter().flatten() {
            Self::put(&mut nb, &mut nc, &mut self.occupancy, *k);
        }
        self.buckets = nb;
        self.coll = nc;
        self.loadsize = Self::load(size);
    }

    /// `if (!ht.Contains(k)) ht.Add(k, k)`.
    fn add(&mut self, key: i32) {
        if self.buckets.iter().any(|b| *b == Some(key)) {
            return;
        }
        if self.count >= self.loadsize {
            let size = Self::get_prime(self.buckets.len() * 2);
            self.rehash(size);
        } else if self.occupancy > self.loadsize && self.count > 100 {
            self.rehash(self.buckets.len());
        }
        Self::put(&mut self.buckets, &mut self.coll, &mut self.occupancy, key);
        self.count += 1;
    }

    /// The enumeration order.
    fn keys(&self) -> Vec<i32> {
        self.buckets.iter().rev().flatten().copied().collect()
    }
}

/// UsersRecordInfo.
#[derive(Clone, Debug)]
pub struct Record {
    pub id: i32,
    pub total: i32,
    pub dirty: bool,
}

/// AchievementDataInfo.
#[derive(Clone, Debug)]
pub struct AchData {
    pub id: i32,
    pub date: NaiveDateTime,
    pub dirty: bool,
}

/// AchievementInventory.
#[derive(Default)]
pub struct AchInventory {
    pub records: Vec<Record>,
    pub data: Vec<AchData>,
    /// GamePlayer.missionPlayed (StartMissionCondition).
    mission_played: i32,
}

/// Whether BaseUserRecord.CreateCondition makes a condition that subscribes to an event (23,
/// PlayerGoodsPresentCondition, never subscribes; 16, 62, 63 and 96+ have no case).
fn has_condition(t: i32) -> bool {
    matches!(t, 1..=15 | 17..=22 | 24..=61 | 64..=95)
}

fn send_records(c: &ClientHandle, pid: i32, code: i16, recs: &[Record]) {
    let mut p = Packet::with_client(code, pid);
    p.write_int(recs.len() as i32);
    for r in recs {
        p.write_int(r.id);
        p.write_int(r.total);
    }
    c.send(&mut p);
}

/// AchievementInventory.LoadFromDatabase.
pub async fn load(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let id = d.id();
    let mut inv = AchInventory {
        records: rows(world, DbName::Player, "SP_Users_Record_All", &[("@UserID", id.into())])
            .await
            .iter()
            .map(|r| Record { id: r.i32("RecordID"), total: r.i32("Total"), dirty: false })
            .collect(),
        data: rows(world, DbName::Player, "SP_Achievement_Data_All", &[("@UserID", id.into())])
            .await
            .iter()
            .map(|r| AchData { id: r.i32("AchievementID"), date: r.dt("CompletedDate"), dirty: false })
            .collect(),
        mission_played: 0,
    };
    // InitUserRecord
    let types = &world.tables.achievements.record_types;
    if inv.records.len() < types.len() {
        for &t in types {
            if !inv.records.iter().any(|r| r.id == t) {
                inv.records.push(Record { id: t, total: 0, dirty: true });
            }
        }
    }
    if !inv.records.is_empty() {
        // SendInitAchievements: 228, then SendUpdateAchievements(list) 229
        send_records(c, id, 228, &inv.records);
        send_records(c, id, 229, &inv.records);
    }
    if !inv.data.is_empty() {
        send_update_achievement_data(c, id, &inv.data);
    }
    d.ach = inv;
    // BaseUserRecord.CreateCondition
    for &t in types {
        if has_condition(t) {
            d.subs.lock().push(Sub::Ach(t));
        }
    }
}

/// SendUpdateAchievementData (231).
pub fn send_update_achievement_data(c: &ClientHandle, pid: i32, list: &[AchData]) {
    let mut p = Packet::with_client(231, pid);
    p.write_int(list.len() as i32);
    for a in list {
        p.write_int(a.id);
        p.write_int(a.date.year());
        p.write_int(a.date.month() as i32);
        p.write_int(a.date.day() as i32);
    }
    c.send(&mut p);
}

/// UpdateUserAchievement(type, value): Total += value, 229 for each matching record.
fn update(c: &ClientHandle, d: &mut PlayerData, t: i32, value: i32) {
    let pid = d.id();
    for r in d.ach.records.iter_mut().filter(|r| r.id == t) {
        r.total = r.total.wrapping_add(value);
        r.dirty = true;
        send_records(c, pid, 229, std::slice::from_ref(r));
    }
}

/// UpdateUserAchievement(type, value, mode): Total = value when it is higher.
fn update_max(c: &ClientHandle, d: &mut PlayerData, t: i32, value: i32) {
    let pid = d.id();
    for r in d.ach.records.iter_mut().filter(|r| r.id == t && r.total < value) {
        r.total = value;
        r.dirty = true;
        send_records(c, pid, 229, std::slice::from_ref(r));
    }
}

/// ChangeColorsCondition: the comma-separated parts that are not "" or "|".
fn color_count(colors: &str) -> i32 {
    colors.split(',').filter(|s| !s.is_empty() && *s != "|").count() as i32
}

const SUPER_WEAPONS: [i32; 70] = [
    70151, 70152, 70153, 70154, 70161, 70162, 70163, 70164, 70171, 70172, 70173, 70174, 70181, 70182, 70183, 70184, 70191, 70192, 70193, 70194, 70201,
    70202, 70203, 70204, 70211, 70212, 70213, 70214, 70221, 70222, 70223, 70224, 70231, 70232, 70233, 70234, 70461, 70462, 70463, 70464, 70471, 70472,
    70473, 70474, 70481, 70482, 70483, 70484, 70691, 70692, 70693, 70694, 71001, 71002, 71003, 71004, 7015, 7016, 7017, 7018, 7019, 7020, 7021, 7022,
    7023, 7046, 7047, 7048, 7069, 7100,
];

/// FightWithWeaponCondition: record type -> the weapon family (base template id).
fn weapon_family(t: i32) -> Option<i32> {
    Some(match t {
        64 => 7023,
        65 => 7016,
        66 => 7017,
        67 => 7015,
        68 => 7019,
        69 => 7022,
        70 => 7020,
        71 => 7021,
        72 => 7018,
        _ => return None,
    })
}

const GT_FREE: i32 = 0;
const GT_GUILD: i32 = 1;
const GT_ALL: i32 = 4;
const GT_DUNGEON: i32 = 7;
const GT_FIGHT_LAB: i32 = 8;
const RT_MATCH: i32 = 0;

/// One record condition's event handler (the BaseUserRecord subclasses).
pub fn on_event(c: &ClientHandle, d: &mut PlayerData, t: i32, ev: &Ev<'_>) {
    let kill = |ids: &[i32]| match *ev {
        Ev::KillingLiving { game_type, type_, id, living, .. } => game_type == GT_DUNGEON && !living && type_ == 2 && ids.contains(&id),
        _ => false,
    };
    let mission = |gt: i32, ids: &[i32]| match *ev {
        Ev::MissionOver { game_type, mission, win } => game_type == gt && win && ids.contains(&mission),
        _ => false,
    };
    match (t, ev) {
        (1 | 2 | 3 | 4 | 9 | 11 | 12 | 13 | 36, Ev::PropertyChanged) => {
            let r = &d.row;
            let v = match t {
                1 => r.i32("Attack"),
                2 => r.i32("Defence"),
                3 => r.i32("Agility"),
                4 => r.i32("Luck"),
                9 => r.i32("FightPower"),
                11 => r.i32("Total"),
                12 => r.i32("Win"),
                13 => r.i32("OnlineTime"),
                _ => color_count(&r.str("Colors")),
            };
            update_max(c, d, t, v);
        }
        (5, _) if kill(&[4008, 4108, 4208, 4308]) => update(c, d, t, 1),
        (7, _) if kill(&[3317]) => update(c, d, t, 1),
        (8, _) if kill(&[4309]) => update(c, d, t, 1),
        (26, _) if kill(&[2003, 2103]) => update(c, d, t, 1),
        (27, _) if kill(&[1003, 1106, 1207, 1308]) => update(c, d, t, 1),
        (31, _) if kill(&[3017, 3117, 3217, 3317]) => update(c, d, t, 1),
        (60, _) if kill(&[1308]) => update(c, d, t, 1),
        (61, _) if kill(&[1303]) => update(c, d, t, 1),
        (79, _) if kill(&[7031, 7131, 7231, 7431]) => update(c, d, t, 1),
        (81, _) if kill(&[6132, 6141, 6232, 6241, 6332, 6341]) => update(c, d, t, 1),
        (89, _) if kill(&[5131, 5231, 5331]) => update(c, d, t, 1),
        (19, Ev::KillingLiving { type_: 1, living: false, .. }) => update(c, d, t, 1),
        (6, _) if mission(GT_DUNGEON, &[4103, 4203, 4303]) => update(c, d, t, 1),
        (28, _) if mission(GT_DUNGEON, &[2002, 2102]) => update(c, d, t, 1),
        (29, _) if mission(GT_DUNGEON, &[1073, 1176, 1277, 1378]) => update(c, d, t, 1),
        (30, _) if mission(GT_DUNGEON, &[3106, 3206, 3306]) => update(c, d, t, 1),
        (52, _) if mission(GT_FIGHT_LAB, &[101, 111, 121]) => update(c, d, t, 1),
        (53, _) if mission(GT_FIGHT_LAB, &[102, 112, 122]) => update(c, d, t, 1),
        (54, _) if mission(GT_FIGHT_LAB, &[103, 113, 123]) => update(c, d, t, 1),
        (55, _) if mission(GT_FIGHT_LAB, &[104, 114, 124]) => update(c, d, t, 1),
        (56, _) if mission(GT_FIGHT_LAB, &[105, 115, 125]) => update(c, d, t, 1),
        (80, _) if mission(GT_DUNGEON, &[7004, 7104, 7204]) => update(c, d, t, 1),
        (82, _) if mission(GT_DUNGEON, &[6104, 6204, 6304]) => update(c, d, t, 1),
        (90, _) if mission(GT_DUNGEON, &[5104, 5204, 5304]) => update(c, d, t, 1),
        (94, _) if mission(GT_FIGHT_LAB, &[101, 111, 121]) => update_max(c, d, t, 5),
        // StartMissionCondition
        (88, Ev::MissionTurnOver { room_type, .. }) => {
            if *room_type != 10 && *room_type != 5 {
                d.ach.mission_played += 1;
                if d.ach.mission_played == 2 {
                    update(c, d, t, 1);
                }
            }
        }
        (10, Ev::LevelUp { level }) => update_max(c, d, t, *level),
        (14, Ev::GameOver { game_type: GT_FREE, win: true, .. }) => update(c, d, t, 1),
        (15, Ev::GameOver { game_type: GT_GUILD, win: true, .. }) => update(c, d, t, 1),
        (17, Ev::GameOver { game_type: GT_GUILD, win: true, span: true, .. }) => update(c, d, t, 1),
        (73, Ev::GameOver { game_type: GT_FREE, win: true, span: true, .. }) => update(c, d, t, 1),
        (51, Ev::GameOver { game_type: GT_FREE | GT_GUILD, win: true, couple: true, .. }) => update(c, d, t, 1),
        (64..=72, Ev::GameOver { game_type: GT_FREE | GT_GUILD | GT_ALL, win: true, .. }) => {
            // m_player.MainWeapon (equip slot 6)
            let Some(w) = d.equip.get(6).map(|i| i.template_id) else { return };
            let Some(base) = weapon_family(t) else { return };
            if w == base || (w / 10 == base && (1..=4).contains(&(w % 10))) {
                update(c, d, t, 1);
            }
        }
        (18, Ev::PlayerMarry) | (20, Ev::PlayerDispatches) | (37, Ev::PlayerLogin) => update(c, d, t, 1),
        (24, Ev::AddItem { kind: "RichesOffer", value })
        | (25, Ev::AddItem { kind: "RichesRob", value })
        | (38, Ev::AddItem { kind: "Gold", value })
        | (39, Ev::AddItem { kind: "GiftToken", value })
        | (40, Ev::AddItem { kind: "Medal", value })
        | (50, Ev::FightAddOffer { offer: value })
        | (33, Ev::PlayerSpa { minutes: value }) => update(c, d, t, *value),
        (32 | 57, Ev::ItemStrengthen { level, .. }) => update_max(c, d, t, *level),
        (34 | 35 | 42 | 43 | 44 | 45 | 46 | 47 | 48 | 49 | 58, Ev::UsingItem { template_id }) => {
            let hit = match t {
                34 => *template_id == 10020,
                35 => *template_id == 10022,
                42 => *template_id == 17002,
                43 => [311000, 311999, 312000, 312999, 313000, 313999].contains(template_id),
                44 => *template_id == 11994,
                45 => [21002, 21006, 11463, 11528, 11539, 11540, 11542, 11549, 200337, 170145].contains(template_id),
                46 => *template_id == 11100,
                47 => *template_id == 11102,
                48 => *template_id == 11101,
                49 => *template_id == 11103,
                _ => SUPER_WEAPONS.contains(template_id),
            };
            if hit {
                update(c, d, t, 1);
            }
        }
        (41, Ev::FightOneBloodIsWin { room_type: RT_MATCH, win: true }) => update(c, d, t, 1),
        (74, Ev::VipUpgrade { level }) => update_max(c, d, t, *level),
        // MissionEquipCard*Condition: every card of the set in slots 0-3 (SuitCardEquip(0, 4, ..)
        // excludes slot 4) and MissionEquipCard (the number of equipped cards) 3/6/9/12 -> 1-4
        (83..=87 | 91 | 92 | 93 | 95, Ev::EquipCard) => {
            let set: &[i32] = match t {
                83 => &[314101, 314102, 314103],
                84 => &[314107, 314106, 314105, 314104],
                85 => &[314112, 314111, 314110, 314109, 314108],
                86 => &[314116, 314115, 314114, 314113],
                87 => &[314120, 314119, 314118, 314117],
                91 => &[314125, 314124, 314123, 314122, 314121],
                92 => &[314129, 314128, 314127, 314126],
                93 => &[314134, 314133, 314132, 314131, 314130],
                _ => &[314139, 314138, 314137, 314136, 314135],
            };
            if set.iter().all(|&x| d.card_bag.suit_card_equip(x)) {
                let p = match d.card_bag.mission_equip_card() {
                    3 => 1,
                    6 => 2,
                    9 => 3,
                    12 => 4,
                    _ => return,
                };
                update_max(c, d, t, p);
            }
        }
        (75, Ev::Academy { type_: 1 }) | (76, Ev::Academy { type_: 2 }) | (77, Ev::Academy { type_: 0 }) | (78, Ev::Academy { type_: 3 }) => {
            update_max(c, d, t, 1)
        }
        _ => {}
    }
}

/// Raises an event only the record conditions listen to (no quest condition handles it), for
/// the callers without a `World`.
pub fn fire_local(c: &ClientHandle, d: &mut PlayerData, ev: Ev<'_>) {
    let subs = d.subs.lock().clone();
    for s in subs {
        if let Sub::Ach(t) = s {
            on_event(c, d, t, &ev);
        }
    }
}

/// AchievementInventory.SaveToDatabase.
pub async fn save(world: &World, d: &mut PlayerData) {
    let uid = d.id();
    for r in d.ach.records.iter_mut().filter(|r| r.dirty) {
        let res = world
            .db
            .call(DbName::Player, "SP_Users_Record_Add", &[("@UserID", uid.into()), ("@RecordID", r.id.into()), ("@Total", r.total.into())])
            .await;
        match res {
            Ok(_) => r.dirty = false,
            Err(e) => tracing::error!("UpdateDbUserRecord: {e:#}"),
        }
    }
    for a in d.ach.data.iter_mut().filter(|a| a.dirty) {
        let res = world
            .db
            .call(
                DbName::Player,
                "SP_Achievement_Data_Add",
                &[("@UserID", uid.into()), ("@AchievementID", a.id.into()), ("@IsComplete", true.into()), ("@CompletedDate", a.date.into())],
            )
            .await;
        match res {
            Ok(_) => a.dirty = false,
            Err(e) => tracing::error!("UpdateDbAchievementDataInfo: {e:#}"),
        }
    }
}

/// PlayerRank.AddAchievementRank(name).
fn add_achievement_rank(world: &World, c: &ClientHandle, d: &mut PlayerData, name: &str) {
    // NewTitleMgr.FindNewTitleByName: case-insensitive equality (the first in id order)
    let lower = name.to_lowercase();
    let Some((&tid, t)) = world.tables.new_titles.iter().filter(|(_, t)| t.name.to_lowercase() == lower).min_by_key(|(id, _)| **id) else {
        return;
    };
    let n = now();
    let uid = d.id();
    // GetSingleRank(name): the first valid rank whose name contains it
    match d.ranks.iter_mut().find(|r| r.name.contains(name) && r.is_valid()) {
        Some(r) => {
            r.is_exit = true;
            r.end_date = n;
            r.dirty = true;
        }
        None => d.ranks.push(crate::player::UserRank {
            id: 0,
            user_id: uid,
            new_title_id: tid,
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
        }),
    }
    crate::out::send_user_ranks(c, uid, &d.ranks);
}

/// AchievementFinishHandler (230). Like C#, it trusts the client: no CanCompleted check; an
/// unknown id throws in AddAchievementData (nothing sent).
pub async fn finish(world: &World, c: &ClientHandle, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let uid = d.id();
    let done = rows(world, DbName::Player, "SP_Achievement_Data_Single", &[("@UserID", uid.into()), ("@AchievementID", num.into())]).await;
    if !done.is_empty() {
        return Ok(());
    }
    let Some(info) = world.tables.achievements.infos.get(&num).cloned() else {
        tracing::debug!("AchievementFinish {num}: unknown achievement");
        return Ok(());
    };
    let n = now();
    let mut p = Packet::with_client(230, uid);
    p.write_int(num);
    p.write_int(n.year());
    p.write_int(n.month() as i32);
    p.write_int(n.day() as i32);
    // AddAchievementData
    if !d.ach.data.iter().any(|a| a.id == info.id) {
        d.ach.data.push(AchData { id: info.id, date: n, dirty: true });
    }
    // SendReward
    if let Some(rw) = world.tables.achievements.rewards.get(&info.id).cloned() {
        for (ty, para) in rw {
            if ty == 1 {
                add_achievement_rank(world, c, d, &para);
            }
        }
    }
    if info.point > 0 {
        // AddAchievementPoint
        d.row.set("AchievementPoint", d.row.i32("AchievementPoint") + info.point);
        crate::props::on_properties_changed(c, d);
    }
    crate::quest::fire(world, c, d, Ev::AchievementQuest);
    save(world, d).await;
    c.send(&mut p);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashtable_small_int_keys_enumerate_descending() {
        // the 90 CondictionTypes of the game DB: every key < the final 197 buckets, no collision
        let mut ht = NetHashtable::new();
        let keys: Vec<i32> = (1..=101).filter(|k| ![12, 16, 17, 18, 20, 43, 44, 46, 49, 57, 63].contains(k)).collect();
        for &k in &keys {
            ht.add(k);
        }
        assert_eq!(ht.buckets.len(), 197);
        let mut want = keys.clone();
        want.sort_by(|a, b| b.cmp(a));
        assert_eq!(ht.keys(), want);
    }

    #[test]
    fn hashtable_collisions_probe_with_double_hashing() {
        // 3 buckets: 0 -> bucket 0, 3 -> bucket 0 taken, incr = 1 + 303 % 2 = 2 -> bucket 2
        let mut ht = NetHashtable::new();
        ht.add(0);
        ht.add(3);
        assert_eq!(ht.buckets, vec![Some(0), None, Some(3)]);
        assert_eq!(ht.keys(), vec![3, 0]);
        // third key: count 2 >= loadsize 2 -> expand to 7 (rehash walks buckets 0..)
        ht.add(1);
        assert_eq!(ht.buckets.len(), 7);
        assert_eq!(ht.keys(), vec![3, 1, 0]);
    }

    #[test]
    fn colors() {
        assert_eq!(color_count(",,,,,,,,,,,,,,,"), 0);
        assert_eq!(color_count("|,#fff|,,|"), 1);
    }
}
