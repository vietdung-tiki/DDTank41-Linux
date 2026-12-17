//! Game.Server/Quests: QuestMgr (templates), QuestInventory, BaseQuest and the conditions, plus
//! the quest packet handlers.
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 176 | QuestAddHandler | `add` (QuestInventory.AddQuest(info)) |
//! | 177 | QuestRemoveHandler | `remove` (QuestInventory.RemoveQuest) |
//! | 179 | QuestFinishHandler | `finish` (1 s throttle, QuestInventory.Finish, QUEST_FINISH back) |
//! | 181 | QuestCheckHandler | `check` (ClientModifyCondition.Value) |
//!
//! The conditions subscribe to GamePlayer events the way the C# delegates do: `subs` is the
//! invocation list of every event in subscription order (AddTrigger appends one entry per
//! condition, RemoveTrigger removes the last matching one), so a quest whose triggers are added
//! twice (AddToPlayer of a quest already in the list, the second LoadFromDatabase of a new day)
//! counts an event twice, as in C#. Every `Value` assignment goes through `set_value`
//! (BaseCondition.Value's setter -> BaseQuest.Update -> OnQuestsChanged), which sends 178 at once
//! outside Begin/CommitChanges.
//!
//! Events raised from the ported code: GameOver / GameOver2v2 / GameMarryTeam and
//! AfterKillingLiving (fight.rs), ItemStrengthen / ItemCompose / ItemFusion (store.rs), Paid
//! (shop.rs), NewGearEvent (bag.rs), AfterUsingItem (fight props, bugles), PlayerLogin (new day).
//! MissionOver / MissionTurnOver come from RoadPlayer.on_mission_over (PvE games run by Road).
//! Not raised (their C# sources are not ported): GameKillDrop (PvE), ItemMelt, ItemInsert, EnterHotSpring, AcademyEvent, MoneyCharge and the farm
//! events (AdoptPet is raised by pet.rs). The achievement record conditions (achievement.rs) share the invocation list.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDateTime;
use ddt_core::packet::Packet;
use ddt_core::{DbName, P, R};

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::{open_function, rows, PlayerData};
use crate::world::{now, World};
use crate::{bag, out};

/// ePackageType.QUEST_UPDATE / QUEST_FINISH.
const QUEST_UPDATE: i16 = 178;
const QUEST_FINISH: i16 = 179;

/// QuestInfo (SP_Quest_All).
#[derive(Clone, Debug)]
pub struct QuestInfo {
    pub id: i32,
    pub need_min_level: i32,
    pub need_max_level: i32,
    pub pre_quest_id: String,
    pub is_other: i32,
    pub can_repeat: bool,
    pub repeat_interval: i32,
    pub repeat_max: i32,
    pub reward_gp: i32,
    pub reward_gold: i32,
    pub reward_gift_token: i32,
    pub reward_offer: i32,
    pub reward_riches: i32,
    pub reward_buff_id: i32,
    pub reward_buff_date: i32,
    pub reward_money: i32,
    pub rands: f64,
    pub rand_double: i32,
    pub time_mode: bool,
    pub start_date: NaiveDateTime,
    pub end_date: NaiveDateTime,
    pub not_must_count: i32,
}

/// QuestConditionInfo (SP_Quest_Condiction_All).
#[derive(Clone, Debug)]
pub struct QuestCond {
    pub condiction_id: i32,
    pub type_: i32,
    pub para1: i32,
    pub para2: i32,
    pub optional: bool,
}

/// QuestAwardInfo (SP_Quest_Goods_All).
#[derive(Clone, Debug)]
pub struct QuestAward {
    pub reward_item_id: i32,
    pub is_select: bool,
    pub valid: i32,
    pub count: i32,
    pub strengthen_level: i32,
    pub attack_compose: i32,
    pub defend_compose: i32,
    pub agility_compose: i32,
    pub luck_compose: i32,
    pub is_count: bool,
}

/// QuestMgr: the quests by ID (first row of an ID wins) in SP order, their conditions and goods
/// (lists in SP order; a quest without any has an empty list).
#[derive(Default)]
pub struct QuestMgr {
    pub infos: HashMap<i32, QuestInfo>,
    pub order: Vec<i32>,
    pub conds: HashMap<i32, Vec<QuestCond>>,
    pub goods: HashMap<i32, Vec<QuestAward>>,
}

impl QuestMgr {
    pub fn from_rows(quests: Vec<R>, conds: Vec<R>, goods: Vec<R>) -> QuestMgr {
        let mut m = QuestMgr::default();
        for r in quests {
            let id = r.i32("ID");
            if m.infos.contains_key(&id) {
                continue;
            }
            m.order.push(id);
            m.infos.insert(
                id,
                QuestInfo {
                    id,
                    need_min_level: r.i32("NeedMinLevel"),
                    need_max_level: r.i32("NeedMaxLevel"),
                    pre_quest_id: r.str("PreQuestID"),
                    is_other: r.i32("IsOther"),
                    can_repeat: r.bool("CanRepeat"),
                    repeat_interval: r.i32("RepeatInterval"),
                    repeat_max: r.i32("RepeatMax"),
                    reward_gp: r.i32("RewardGP"),
                    reward_gold: r.i32("RewardGold"),
                    reward_gift_token: r.i32("RewardGiftToken"),
                    reward_offer: r.i32("RewardOffer"),
                    reward_riches: r.i32("RewardRiches"),
                    reward_buff_id: r.i32("RewardBuffID"),
                    reward_buff_date: r.i32("RewardBuffDate"),
                    reward_money: r.i32("RewardMoney"),
                    rands: r.f64("Rands"),
                    rand_double: r.i32("RandDouble"),
                    time_mode: r.bool("TimeMode"),
                    start_date: r.dt("StartDate"),
                    end_date: r.dt("EndDate"),
                    not_must_count: r.i32("NotMustCount"),
                },
            );
        }
        for &id in &m.order {
            m.conds.insert(id, Vec::new());
            m.goods.insert(id, Vec::new());
        }
        for r in conds {
            if let Some(l) = m.conds.get_mut(&r.i32("QuestID")) {
                l.push(QuestCond {
                    condiction_id: r.i32("CondictionID"),
                    type_: r.i32("CondictionType"),
                    para1: r.i32("Para1"),
                    para2: r.i32("Para2"),
                    optional: r.bool("isOpitional"),
                });
            }
        }
        for r in goods {
            if let Some(l) = m.goods.get_mut(&r.i32("QuestID")) {
                l.push(QuestAward {
                    reward_item_id: r.i32("RewardItemID"),
                    is_select: r.bool("IsSelect"),
                    valid: r.i32("RewardItemValid"),
                    count: r.i32("RewardItemCount"),
                    strengthen_level: r.i32("StrengthenLevel"),
                    attack_compose: r.i32("AttackCompose"),
                    defend_compose: r.i32("DefendCompose"),
                    agility_compose: r.i32("AgilityCompose"),
                    luck_compose: r.i32("LuckCompose"),
                    is_count: r.bool("IsCount"),
                });
            }
        }
        m
    }

    fn conds(&self, id: i32) -> &[QuestCond] {
        self.conds.get(&id).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

/// QuestDataInfo (a questdata row). `dirty` is DataObject.IsDirty.
#[derive(Clone, Debug)]
pub struct QuestData {
    pub quest_id: i32,
    pub user_id: i32,
    pub completed_date: NaiveDateTime,
    pub is_complete: bool,
    pub cond: [i32; 4],
    pub is_exist: bool,
    pub rand_double: i32,
    pub repeat_finish: i32,
    pub dirty: bool,
}

impl QuestData {
    fn new() -> QuestData {
        QuestData {
            quest_id: 0,
            user_id: 0,
            completed_date: ddt_core::netfmt::dt_min(),
            is_complete: false,
            cond: [0; 4],
            is_exist: false,
            rand_double: 0,
            repeat_finish: 0,
            dirty: false,
        }
    }

    fn from_row(r: &R) -> QuestData {
        QuestData {
            quest_id: r.i32("QuestID"),
            user_id: r.i32("UserId"),
            completed_date: r.dt("CompletedDate"),
            is_complete: r.bool("IsComplete"),
            cond: [r.i32("Condition1"), r.i32("Condition2"), r.i32("Condition3"), r.i32("Condition4")],
            is_exist: r.bool("IsExist"),
            rand_double: r.i32("RandDobule"),
            repeat_finish: r.i32("RepeatFinish"),
            dirty: false,
        }
    }
}

/// BaseQuest: the data and one value per condition (QuestMgr.GetQuestCondiction order).
#[derive(Clone, Debug)]
pub struct Quest {
    key: u64,
    pub id: i32,
    pub data: QuestData,
    pub values: Vec<i32>,
    /// m_player != null (AddToPlayer .. RemoveFromPlayer).
    has_player: bool,
    old_finish_date: NaiveDateTime,
}

/// QuestInventory.
#[derive(Default)]
pub struct QuestInventory {
    /// m_states: the finished-quest bits (PlayerInfo.QuestSite, 200 zero bytes when empty).
    pub states: Vec<u8>,
    list: Vec<Quest>,
    clear_list: Vec<Quest>,
    /// Quests SaveToDatabase dropped from the clear list: m_changedQuests still holds them in C#
    /// (Finish saves, then OnQuestsChanged sends the finished quest), so 178 can still send them.
    retired: Vec<Quest>,
    /// m_datas: the QuestIDs of the loaded rows (Restart walks them).
    datas: Vec<i32>,
    changed: Vec<u64>,
    change_count: i32,
    /// The GamePlayer events' invocation list, shared with the achievement conditions
    /// (BaseUserRecord.CreateCondition subscribes between the first and the second
    /// LoadFromDatabase of a new day, so the order is interleaved as in C#).
    /// Shared with `PlayerData::subs`: the handlers that move the inventory out of the player
    /// (`std::mem::take`) keep the same list, so events raised meanwhile still reach the
    /// achievement conditions.
    pub(crate) subs: Subs,
    next_key: u64,
}

/// The GamePlayer events' shared invocation list.
pub type Subs = Arc<parking_lot::Mutex<Vec<Sub>>>;

/// One delegate of a GamePlayer event: a quest condition (quest key, condition index) or an
/// achievement record condition (record type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sub {
    Quest(u64, usize),
    Ach(i32),
}

/// A GamePlayer event a condition listens to.
#[derive(Clone, Copy, Debug)]
pub enum Ev<'a> {
    /// GameOver(game, isWin, ...): RoomType, GameType, GuildWarRules.Counts(game).
    GameOver { room_type: i32, game_type: i32, win: bool, guild_counts: bool, span: bool, couple: bool },
    /// GameOver2v2(isWin) (playerCount == 4).
    GameOver2v2 { win: bool },
    /// GameMarryTeam(game, isWin, ...) (isCouple).
    MarryTeam { room_type: i32, win: bool },
    /// AfterKillingLiving(game, type, id, isLiving, ...).
    KillingLiving { room_type: i32, game_type: i32, guild_counts: bool, type_: i32, id: i32, living: bool },
    MissionOver { game_type: i32, mission: i32, win: bool },
    MissionTurnOver { room_type: i32, mission: i32, turn: i32 },
    ItemStrengthen { category: i32, level: i32 },
    ItemCompose { template_id: i32 },
    ItemFusion { fusion_type: i32 },
    ItemMelt { category: i32 },
    ItemInsert,
    UsingItem { template_id: i32 },
    /// AdoptPetEvent (AdoptPet handler).
    AdoptPet,
    /// CropPrimaryEvent (PlayerFarm.GainField).
    CropPrimary,
    /// SeedFoodPetEvent (GrowFields).
    SeedFoodPet,
    Paid { money: i32, gold: i32, offer: i32, gift_token: i32, pet_score: i32, goods: &'a str },
    NewGear { category: i32 },
    PlayerLogin,
    EnterHotSpring,
    AchievementQuest,
    Academy { type_: i32 },
    MoneyCharge { money: i32 },
    // Achievement-only events (no quest condition listens to them):
    /// PlayerPropertyChanged(PlayerInfo) (OnPropertiesChanged, UpdateFightPower).
    PropertyChanged,
    /// LevelUp(player): the new Level.
    LevelUp { level: i32 },
    /// PlayerAddItem(type, value): "Gold", "GiftToken", "RichesRob", "Medal".
    AddItem { kind: &'a str, value: i32 },
    FightAddOffer { offer: i32 },
    FightOneBloodIsWin { room_type: i32, win: bool },
    PlayerMarry,
    PlayerDispatches,
    PlayerSpa { minutes: i32 },
    VipUpgrade { level: i32 },
    /// EquipCardEvent (CardDataHandler: a card equipped or an equipped card levelled).
    EquipCard,
}

/// The world, the client and the player id a QuestInventory method may send to.
pub struct Ctx<'a> {
    pub world: &'a World,
    pub c: &'a ClientHandle,
    pub pid: i32,
}

fn room_match(p1: i32, room_type: i32) -> bool {
    match room_type {
        0 => p1 == 0 || p1 == -1,
        1 => p1 == 1 || p1 == -1,
        2 => p1 == 2 || p1 == -1,
        4 => p1 == 4 || p1 == -1,
        _ => false,
    }
}

fn game_match(p1: i32, game_type: i32, guild_counts: bool) -> bool {
    match game_type {
        0 => p1 == 0 || p1 == -1 || (p1 == 1 && guild_counts),
        1 => p1 == 1 || p1 == -1,
        2 => p1 == 2 || p1 == -1,
        3 => p1 == 6 || p1 == -1,
        4 => p1 == 4 || p1 == -1,
        5 => p1 == 5 || p1 == -1,
        7 => p1 == 7 || p1 == -1,
        _ => false,
    }
}

/// MarryCondition / FightWifeHusbandCondition's room switch (Freshman: Value > Para2).
fn marry_dec(c: &QuestCond, room_type: i32, v: i32) -> bool {
    let p1 = c.para1;
    match room_type {
        0 => (p1 == 0 || p1 == -1) && v > 0,
        1 => (p1 == 1 || p1 == -1) && v > 0,
        2 => (p1 == 2 || p1 == -1) && v > 0,
        3 => (p1 == 3 || p1 == -1) && v > 0,
        4 => (p1 == 4 || p1 == -1) && v > 0,
        10 => (p1 == 2 || p1 == -1) && v > c.para2,
        _ => false,
    }
}

/// The values a condition's event handler assigns to Value, in order (each one a setter call).
fn on_event(c: &QuestCond, value: i32, ev: &Ev) -> Vec<i32> {
    let mut out = Vec::new();
    let mut v = value;
    fn set(n: i32, v: &mut i32, out: &mut Vec<i32>) {
        *v = n;
        out.push(n);
    }
    let (p1, p2) = (c.para1, c.para2);
    match (c.type_, *ev) {
        // GameKillByRoomCondition
        (4, Ev::KillingLiving { room_type, type_, living, .. }) => {
            if living || type_ != 1 {
                return out;
            }
            if room_match(p1, room_type) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // GameFightByRoomCondition / GameOverByRoomCondition (wins)
        (5, Ev::GameOver { room_type, .. }) | (6, Ev::GameOver { room_type, win: true, .. }) => {
            if room_match(p1, room_type) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // GameCopyOverCondition / GameCopyPassCondition
        (7, Ev::MissionOver { mission, .. }) => {
            if (mission == p1 || p1 == -1) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        (8, Ev::MissionOver { mission, win, .. }) => {
            if win && mission == p1 && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        // ItemStrengthenCondition
        (9, Ev::ItemStrengthen { category, level }) => {
            if p1 == category && p2 <= level {
                set(0, &mut v, &mut out);
            }
        }
        // ShopCondition
        (10, Ev::Paid { money, gold, offer, gift_token, pet_score, goods }) => {
            for (want, paid) in [(-1, money), (-2, gold), (-3, offer), (-4, gift_token), (-8, pet_score)] {
                if p1 == want && paid > 0 {
                    set(v.wrapping_sub(paid), &mut v, &mut out);
                }
            }
            let s = p1.to_string();
            for g in goods.split(',') {
                if g == s {
                    set(v - 1, &mut v, &mut out);
                }
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        (11, Ev::ItemFusion { fusion_type }) => {
            if fusion_type == p1 && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        (12, Ev::ItemMelt { category }) => {
            if category == p1 {
                set(0, &mut v, &mut out);
            }
        }
        // GameMonsterCondition
        (13, Ev::KillingLiving { id, living, .. }) => {
            if id == p1 && !living {
                set(v - 1, &mut v, &mut out);
            }
        }
        (19, Ev::ItemCompose { template_id }) => {
            if template_id == p1 && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        // GameMissionOverCondition (MissionTurnOver: wins only)
        (21, Ev::MissionTurnOver { mission, turn, .. }) => {
            if (mission == p1 || p1 == -1) && turn <= p2 && v > 0 {
                set(0, &mut v, &mut out);
            }
        }
        // GameKillByGameCondition
        (22, Ev::KillingLiving { game_type, guild_counts, type_, living, .. }) => {
            if living || type_ != 1 {
                return out;
            }
            if game_match(p1, game_type, guild_counts) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // GameFightByGameCondition (23 and 31)
        (23 | 31, Ev::GameOver { room_type, game_type, guild_counts, .. }) => {
            if room_type == 1 && p1 == 2 && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if game_match(p1, game_type, guild_counts) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // GameOverByGameCondition (wins)
        (24, Ev::GameOver { game_type, guild_counts, win: true, .. }) => {
            if game_match(p1, game_type, guild_counts) && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        (25, Ev::ItemInsert) => {
            if v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        // MarryCondition / FightWifeHusbandCondition (wins)
        (26, Ev::MarryTeam { room_type, .. }) | (28, Ev::MarryTeam { room_type, win: true }) => {
            if marry_dec(c, room_type, v) {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // EnterSpaCondition, AchievementCondition, LoginMissionPurpleCondition
        (27, Ev::EnterHotSpring) | (29, Ev::AchievementQuest) | (43, Ev::PlayerLogin) => set(v - 1, &mut v, &mut out),
        // GameFight2v2Condition (30 and 34)
        (30 | 34, Ev::GameOver2v2 { win }) => {
            if p1 != 1 || win {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // AcademyEventCondition (35: type 1, 40: type 0)
        (35 | 40, Ev::Academy { type_ }) => {
            let check = if c.type_ == 35 { 1 } else { 0 };
            if type_ == check && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
            if v < 0 {
                set(0, &mut v, &mut out);
            }
        }
        // CashCondition
        (38, Ev::MoneyCharge { money }) => {
            set(v.wrapping_sub(money), &mut v, &mut out);
            if p2 <= money {
                set(0, &mut v, &mut out);
            }
        }
        // NewGearCondition
        (39, Ev::NewGear { category }) => {
            if (category == p1 || category == p2) && v >= p2 {
                set(v - 1, &mut v, &mut out);
            }
        }
        // UsingItemCondition
        (3, Ev::UsingItem { template_id }) => {
            if template_id == p1 && v > 0 {
                set(v - 1, &mut v, &mut out);
            }
        }
        // AdoptPetCondition, CropPrimaryCondition, SeedFoodPetCondition
        (48, Ev::AdoptPet) | (49, Ev::CropPrimary) | (51, Ev::SeedFoodPet) => {
            if v < p2 {
                set(v + 1, &mut v, &mut out);
            }
        }
        _ => {}
    }
    out
}

/// GamePlayer.GetItemCount: prop + equip + consortia + bank bags, from their BeginSlot.
pub fn player_item_count(d: &PlayerData, template_id: i32) -> i32 {
    d.prop.item_count_from_begin(template_id) + d.equip.item_count_from_begin(template_id) + d.consortia_bag.item_count_from_begin(template_id) + d.bank.item_count_from_begin(template_id)
}

/// GamePlayer.RemoveTemplate(templateId, count): equip, prop, consortia then bank bag.
pub fn player_remove_template(world: &World, d: &mut PlayerData, template_id: i32, mut count: i32) -> bool {
    let counts = [
        (0, d.equip.item_count_from_begin(template_id)),
        (1, d.prop.item_count_from_begin(template_id)),
        (11, d.consortia_bag.item_count_from_begin(template_id)),
        (51, d.bank.item_count_from_begin(template_id)),
    ];
    let total: i32 = counts.iter().map(|x| x.1).sum();
    let not_equip: i32 = counts[1..].iter().map(|x| x.1).sum();
    if template_id == 11408 && count <= not_equip {
        // m_character.medal -= count; UpdateProperties
        tracing::warn!("RemoveTemplate 11408: medal update not ported");
    }
    if world.template(template_id).is_none() || total < count {
        return false;
    }
    for (bt, have) in counts {
        if have > 0 && count > 0 {
            let n = if have > count { count } else { have };
            if d.bag_mut(bt).map(|b| b.remove_template(template_id, n)).unwrap_or(false) {
                count = if count >= have { count - have } else { 0 };
            }
        }
    }
    if count == 0 {
        return true;
    }
    tracing::error!("Item Remover Error：PlayerId {} Remover TemplateId{template_id} Is Not Zero!", d.id());
    false
}

/// QuestInventory.UnlockFightProp: the WeaklessGuildProgress step (and gifts) of a fight item.
fn fight_prop_step(template_id: i32) -> Option<i32> {
    Some(match template_id {
        10001 => 51, // PICK_TWO_TWENTY
        10003 => 12, // POP_WIN
        10004 => 57, // FIFTY_OPEN
        10005 => 56, // FORTY_OPEN
        10006 => 55, // THIRTY_OPEN
        10007 => 52, // POP_TWO_TWENTY
        10008 => 5,  // GAIN_TEN_PERSENT
        10024 => 10, // PICK_ONE
        10025 => 11, // PLANE_OPEN
        _ => return None,
    })
}

fn prop_bool(world: &World, name: &str) -> bool {
    world.prop(name).map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(false)
}

/// GamePlayer.AddGift.
async fn add_gift(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, gift: &str) {
    let test_active = prop_bool(world, "TestActive");
    let mut list = Vec::new();
    let template = |prop: &str| -> Option<(i32, i32)> {
        let v = world.prop(prop)?.to_string();
        let mut it = v.split('|');
        Some((it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?))
    };
    match gift {
        "MONEY" => {
            if test_active {
                crate::mail::add_money(world, c, d, world.prop_i32("FreeMoney")).await;
            }
        }
        "SMALL_EXP" | "BIG_EXP" | "PET_EXP" => {
            let name = match gift {
                "SMALL_EXP" => "FreeExp",
                "BIG_EXP" => "BigExp",
                _ => "PetExp",
            };
            if let Some((id, count)) = template(name) {
                if let Some(t) = world.template(id) {
                    if gift == "SMALL_EXP" || test_active {
                        list.push(ItemInfo::create_from_template(t, count, 102));
                    }
                }
            }
        }
        _ => {}
    }
    for mut item in list {
        item.is_binds = true;
        let bt = item.template.map(|t| bag::template_bag_type(t.category_id)).unwrap_or(0);
        crate::mail::add_template_item_view(world, c, d, item, bt, "dungeonTypeGet").await;
    }
}

/// QuestInventory.UnlockFightProp.
async fn unlock_fight_prop(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, template_id: i32) -> bool {
    let Some(step) = fight_prop_step(template_id) else { return false };
    open_function(&mut d.weakless, step);
    match template_id {
        10004 => {
            add_gift(world, c, d, "MONEY").await;
            add_gift(world, c, d, "BIG_EXP").await;
            add_gift(world, c, d, "PET_EXP").await;
        }
        10007 => add_gift(world, c, d, "SMALL_EXP").await,
        _ => {}
    }
    true
}

impl QuestInventory {
    fn get(&mut self, key: u64) -> Option<&mut Quest> {
        self.list.iter_mut().chain(self.clear_list.iter_mut()).chain(self.retired.iter_mut()).find(|q| q.key == key)
    }

    fn get_ref(&self, key: u64) -> Option<&Quest> {
        self.list.iter().chain(self.clear_list.iter()).chain(self.retired.iter()).find(|q| q.key == key)
    }

    /// FindQuest: the first quest of the list with that ID.
    pub fn find(&self, id: i32) -> Option<u64> {
        self.list.iter().find(|q| q.id == id).map(|q| q.key)
    }

    /// new BaseQuest(info, data): QuestID set (dirty), one value per condition.
    fn new_quest(&mut self, world: &World, id: i32, mut data: QuestData) -> Quest {
        data.quest_id = id;
        data.dirty = true;
        let values = (0..world.tables.quests.conds(id).len()).map(|i| data.cond.get(i).copied().unwrap_or(0)).collect();
        self.next_key += 1;
        Quest { key: self.next_key, id, data, values, has_player: false, old_finish_date: ddt_core::netfmt::dt_min() }
    }

    fn is_quest_finish(&self, id: i32) -> bool {
        if id > self.states.len() as i32 * 8 || id < 1 {
            return false;
        }
        let i = (id - 1) as usize;
        self.states[i / 8] & (1 << (i % 8)) != 0
    }

    fn set_quest_finish(&mut self, id: i32) -> bool {
        if id > self.states.len() as i32 * 8 || id < 1 {
            return false;
        }
        let i = (id - 1) as usize;
        self.states[i / 8] |= 1 << (i % 8);
        true
    }

    fn begin(&mut self) {
        self.change_count += 1;
    }

    fn commit(&mut self, cx: &Ctx<'_>) {
        self.change_count -= 1;
        if self.change_count < 0 {
            tracing::error!("Inventory changes counter is bellow zero (forgot to use BeginChanges?)!");
            self.change_count = 0;
        }
        if self.change_count <= 0 && !self.changed.is_empty() {
            self.update_changed(cx);
        }
    }

    /// OnQuestsChanged.
    fn on_changed(&mut self, cx: &Ctx<'_>, key: u64) {
        if !self.changed.contains(&key) {
            self.changed.push(key);
        }
        if self.change_count <= 0 && !self.changed.is_empty() {
            self.update_changed(cx);
        }
    }

    /// UpdateChangedQuests: SendUpdateQuests (178).
    fn update_changed(&mut self, cx: &Ctx<'_>) {
        let keys = std::mem::take(&mut self.changed);
        let quests: Vec<&Quest> = keys.iter().filter_map(|&k| self.get_ref(k)).collect();
        let mut p = Packet::with_client(QUEST_UPDATE, cx.pid);
        p.write_int(quests.len() as i32);
        for q in &quests {
            let d = &q.data;
            p.write_int(d.quest_id);
            p.write_bool(d.is_complete);
            for v in d.cond {
                p.write_int(v);
            }
            p.write_datetime(&d.completed_date.date().and_hms_opt(0, 0, 0).unwrap());
            p.write_int(d.repeat_finish);
            p.write_int(d.rand_double);
            p.write_bool(d.is_exist);
        }
        p.write(&self.states);
        cx.c.send(&mut p);
        self.retired.clear();
    }

    /// BaseQuest.SaveData.
    fn save_data(q: &mut Quest) {
        for (i, &v) in q.values.iter().enumerate().take(4) {
            if q.data.cond[i] != v {
                q.data.cond[i] = v;
                q.data.dirty = true;
            }
        }
    }

    /// BaseQuest.Update.
    fn quest_update(&mut self, cx: &Ctx<'_>, key: u64) {
        let Some(q) = self.get(key) else { return };
        Self::save_data(q);
        if q.data.dirty && q.has_player {
            self.on_changed(cx, key);
        }
    }

    /// BaseCondition.Value's setter.
    fn set_value(&mut self, cx: &Ctx<'_>, key: u64, ci: usize, v: i32) {
        let Some(q) = self.get(key) else { return };
        if q.values.get(ci) != Some(&v) {
            if let Some(x) = q.values.get_mut(ci) {
                *x = v;
            }
            self.quest_update(cx, key);
        }
    }

    /// BaseQuest.AddTrigger (FriendFarmCondition sets Value = Para2).
    fn add_trigger(&mut self, cx: &Ctx<'_>, key: u64) {
        let Some(id) = self.get_ref(key).map(|q| q.id) else { return };
        let conds = cx.world.tables.quests.conds(id);
        for (ci, c) in conds.iter().enumerate() {
            self.subs.lock().push(Sub::Quest(key, ci));
            if c.type_ == 47 {
                self.set_value(cx, key, ci, c.para2);
            }
        }
    }

    /// BaseQuest.RemveTrigger: `-=` removes the last matching delegate.
    fn remove_trigger(&mut self, world: &World, key: u64) {
        let Some(id) = self.get_ref(key).map(|q| q.id) else { return };
        for ci in 0..world.tables.quests.conds(id).len() {
            let mut subs = self.subs.lock();
            if let Some(i) = subs.iter().rposition(|&s| s == Sub::Quest(key, ci)) {
                subs.remove(i);
            }
        }
    }

    /// BaseQuest.AddToPlayer.
    fn add_to_player(&mut self, cx: &Ctx<'_>, key: u64) {
        let Some(q) = self.get(key) else { return };
        q.has_player = true;
        if !q.data.is_complete {
            self.add_trigger(cx, key);
        }
    }

    /// BaseQuest.CheckRepeat.
    fn check_repeat(info: &QuestInfo, q: &mut Quest) {
        let days = (now().date() - q.data.completed_date.date()).num_days();
        if days >= info.repeat_interval as i64 && info.can_repeat && info.repeat_interval > 0 {
            q.data.repeat_finish = info.repeat_max;
            q.data.dirty = true;
        }
    }

    /// BaseCondition.Reset for every condition (ClientModifyCondition: Value = 1).
    fn reset_conditions(&mut self, cx: &Ctx<'_>, key: u64) {
        let Some(id) = self.get_ref(key).map(|q| q.id) else { return };
        for (ci, c) in cx.world.tables.quests.conds(id).iter().enumerate() {
            if c.type_ == 20 {
                self.set_value(cx, key, ci, 1);
            } else if let Some(q) = self.get(key) {
                q.values[ci] = c.para2;
            }
        }
    }

    /// BaseQuest.Reset(player, rand).
    fn reset(&mut self, cx: &Ctx<'_>, key: u64, rand: i32) {
        let Some(q) = self.get(key) else { return };
        let Some(info) = cx.world.tables.quests.infos.get(&q.id) else { return };
        q.data.quest_id = info.id;
        q.data.user_id = cx.pid;
        q.data.is_complete = false;
        q.data.is_exist = true;
        q.data.dirty = true;
        if q.data.completed_date == ddt_core::netfmt::dt_min() {
            q.data.completed_date = now();
        }
        Self::check_repeat(info, q);
        q.data.rand_double = rand;
        // !CanRepeat || FindQuest(ID).Data != null: the quest is in the list on every path here
        self.reset_conditions(cx, key);
        if let Some(q) = self.get(key) {
            Self::save_data(q);
        }
    }

    /// AddQuest(BaseQuest).
    fn add_quest_obj(&mut self, cx: &Ctx<'_>, mut q: Quest) {
        let key = q.key;
        if let Some(info) = cx.world.tables.quests.infos.get(&q.id) {
            Self::check_repeat(info, &mut q);
        }
        self.list.push(q);
        self.on_changed(cx, key);
        self.add_to_player(cx, key);
    }

    /// One quest condition's handler for an event.
    fn fire_one(&mut self, cx: &Ctx<'_>, key: u64, ci: usize, ev: &Ev<'_>) {
        let Some(q) = self.get_ref(key) else { return };
        let Some(c) = cx.world.tables.quests.conds(q.id).get(ci) else { return };
        let Some(&v) = q.values.get(ci) else { return };
        for n in on_event(c, v, ev) {
            self.set_value(cx, key, ci, n);
        }
    }

    /// BaseCondition.IsCompleted.
    async fn cond_completed(&mut self, cx: &Ctx<'_>, d: &PlayerData, key: u64, ci: usize) -> bool {
        let Some(q) = self.get_ref(key) else { return false };
        let Some(c) = cx.world.tables.quests.conds(q.id).get(ci).cloned() else { return false };
        let v = q.values[ci];
        let (p1, p2) = (c.para1, c.para2);
        let owns = |ok: bool, me: &mut Self| {
            if ok {
                me.set_value(cx, key, ci, 0);
            }
            ok
        };
        match c.type_ {
            1 => owns(d.row.i32("Grade") >= p2, self),
            2 => d.equip.item_count(p1) >= p2,
            9 | 16 => true,
            14 | 15 => owns(player_item_count(d, p1) >= p2, self),
            17 => owns(d.row.bool("IsMarried"), self),
            18 => {
                let num = match p1 {
                    1 => Some(d.row.i32("RichesOffer") + d.row.i32("RichesRob")),
                    0 | 2 | 3 | 4 => {
                        let r = rows(cx.world, DbName::Player, "SP_Consortia_Single", &[("@ID", d.row.i32("ConsortiaID").into())]).await;
                        let col = match p1 {
                            0 => "Count",
                            2 => "SmithLevel",
                            3 => "ShopLevel",
                            _ => "StoreLevel",
                        };
                        // GetConsortiaSingle returns null without a guild: C# throws (the claim fails)
                        r.first().map(|r| r.i32(col))
                    }
                    _ => Some(0),
                };
                match num {
                    Some(n) => owns(n >= p2, self),
                    None => false,
                }
            }
            43 => d.row.i32("typeVIP") == 2,
            47..=51 => v >= p2,
            3..=8 | 10..=13 | 19..=40 | 42 | 44..=46 | 52 | 54 => v <= 0,
            _ => false,
        }
    }

    /// BaseQuest.CanCompleted (quest 70 counts every condition as met).
    async fn can_completed(&mut self, cx: &Ctx<'_>, d: &PlayerData, key: u64) -> bool {
        let Some(q) = self.get_ref(key) else { return false };
        if q.data.is_complete {
            return false;
        }
        let (id, qid) = (q.id, q.data.quest_id);
        let Some(info) = cx.world.tables.quests.infos.get(&id) else { return false };
        let mut num = info.not_must_count;
        for (ci, c) in cx.world.tables.quests.conds(id).iter().enumerate() {
            if !self.cond_completed(cx, d, key, ci).await && qid != 70 {
                if !c.optional {
                    return false;
                }
            } else {
                num -= 1;
            }
        }
        num <= 0
    }

    /// BaseCondition.Finish (TurnPropertyCondition takes the items).
    fn cond_finish(world: &World, d: &mut PlayerData, c: &QuestCond) -> bool {
        if c.type_ == 15 {
            return player_remove_template(world, d, c.para1, c.para2);
        }
        true
    }

    /// BaseQuest.Finish.
    async fn quest_finish(&mut self, cx: &Ctx<'_>, d: &mut PlayerData, key: u64) -> bool {
        if !self.can_completed(cx, d, key).await {
            return false;
        }
        let Some(id) = self.get_ref(key).map(|q| q.id) else { return false };
        let Some(info) = cx.world.tables.quests.infos.get(&id) else { return false };
        let mut need = info.not_must_count;
        for (ci, c) in cx.world.tables.quests.conds(id).iter().enumerate() {
            if c.optional {
                if need <= 0 || !self.cond_completed(cx, d, key, ci).await {
                    continue;
                }
                if !Self::cond_finish(cx.world, d, c) {
                    return false;
                }
                need -= 1;
            } else if !Self::cond_finish(cx.world, d, c) {
                return false;
            }
        }
        if need > 0 {
            return false;
        }
        if !info.can_repeat {
            if let Some(q) = self.get(key) {
                q.data.is_complete = true;
                q.data.dirty = true;
            }
            self.remove_trigger(cx.world, key);
        }
        if let Some(q) = self.get(key) {
            q.old_finish_date = q.data.completed_date;
            q.data.completed_date = now();
            q.data.dirty = true;
        }
        true
    }

    /// BaseQuest.CancelFinish (TurnPropertyCondition gives the items back).
    async fn cancel_finish(&mut self, cx: &Ctx<'_>, ca: &Arc<ClientHandle>, d: &mut PlayerData, key: u64) {
        let Some(q) = self.get(key) else { return };
        q.data.is_complete = false;
        q.data.completed_date = q.old_finish_date;
        q.data.dirty = true;
        let id = q.id;
        for c in cx.world.tables.quests.conds(id) {
            if c.type_ == 15 {
                if let Some(t) = cx.world.template(c.para1) {
                    let item = ItemInfo::create_from_template(t, c.para2, 117);
                    crate::mail::add_template_item_view(cx.world, ca, d, item, 4, "OtherTypeGet").await;
                }
            }
        }
    }

    /// RemoveQuest.
    fn remove_quest(&mut self, cx: &Ctx<'_>, key: u64) -> bool {
        let Some(q) = self.get_ref(key) else { return false };
        let Some(info) = cx.world.tables.quests.infos.get(&q.id) else { return false };
        if !info.can_repeat {
            let Some(i) = self.list.iter().position(|q| q.key == key) else { return false };
            let q = self.list.remove(i);
            let complete = q.data.is_complete;
            self.clear_list.push(q);
            // RemoveFromPlayer
            if !complete {
                self.remove_trigger(cx.world, key);
            }
            if let Some(q) = self.get(key) {
                q.has_player = false;
            }
            self.on_changed(cx, key);
            return true;
        }
        let mut rand = 1;
        if (cx.world.rand(1000000) as f64) <= info.rands {
            rand = info.rand_double;
        }
        self.reset(cx, key, rand);
        if let Some(q) = self.get(key) {
            q.data.repeat_finish -= 1;
            if q.data.repeat_finish <= 0 {
                q.data.is_complete = true;
            }
            q.data.dirty = true;
            Self::save_data(q);
        }
        self.on_changed(cx, key);
        true
    }

    /// AddQuest(info, out msg): the checks overwrite msg, any message refuses the quest.
    async fn add_quest(&mut self, cx: &Ctx<'_>, d: &PlayerData, id: i32) -> Result<(), String> {
        let Some(info) = cx.world.tables.quests.infos.get(&id) else { return Err("Game.Server.Quests.NoQuest".into()) };
        let mut msg = "";
        let n = now();
        if info.time_mode && n < info.start_date {
            msg = "Game.Server.Quests.NoTime";
        }
        if info.time_mode && n > info.end_date {
            msg = "Game.Server.Quests.TimeOver";
        }
        let grade = d.row.i32("Grade");
        if grade < info.need_min_level {
            msg = "Game.Server.Quests.LevelLow";
        }
        if grade > info.need_max_level {
            msg = "Game.Server.Quests.LevelTop";
        }
        if info.pre_quest_id != "0," {
            let parts: Vec<&str> = info.pre_quest_id.split(',').collect();
            for p in &parts[..parts.len().saturating_sub(1)] {
                match p.trim().parse::<i32>() {
                    Ok(pre) => {
                        if !self.is_quest_finish(pre) {
                            msg = "Game.Server.Quests.NoFinish";
                        }
                    }
                    // Convert.ToInt32 throws: logged, the remaining checks still run
                    Err(_) => {
                        tracing::info!("AddQuest {id}: bad PreQuestID {:?}", info.pre_quest_id);
                        break;
                    }
                }
            }
        }
        if info.is_other == 1 && !d.row.bool("IsConsortia") {
            msg = "Game.Server.Quest.QuestInventory.HaveMarry";
        }
        if info.is_other == 2 && !d.row.bool("IsMarried") {
            msg = "Game.Server.Quest.QuestInventory.HaveMarry";
        }
        // FindQuest(info.ID): IsComplete -> Have, !CanRepeat -> NoRepeat, still resting -> Rest, all
        // overwritten by the last check, FindQuest(info.ID) != null -> Have
        if self.find(id).is_some() {
            msg = "Game.Server.Quests.Have";
        }
        if !msg.is_empty() {
            return Err(bag::tr(cx.world, msg, &[]));
        }
        let mut rand = 1;
        if (cx.world.rand(1000000) as f64) <= info.rands {
            rand = info.rand_double;
        }
        self.begin();
        // FindQuest(info.ID) != null always refuses above: a new BaseQuest
        let q = self.new_quest(cx.world, id, QuestData::new());
        let key = q.key;
        self.add_quest_obj(cx, q);
        self.reset(cx, key, rand);
        self.commit(cx);
        Ok(())
    }

    /// SaveToDatabase: dirty quests of the list, every quest of the clear list (SP_QuestData_Add).
    pub async fn save(&mut self, world: &World) {
        let mut out = Vec::new();
        for q in self.list.iter_mut() {
            Self::save_data(q);
            if q.data.dirty {
                out.push(q.data.clone());
                q.data.dirty = false;
            }
        }
        for mut q in std::mem::take(&mut self.clear_list) {
            Self::save_data(&mut q);
            out.push(q.data.clone());
            self.retired.push(q);
        }
        for d in out {
            let params: Vec<(&str, P)> = vec![
                ("@UserID", d.user_id.into()),
                ("@QuestID", d.quest_id.into()),
                ("@CompletedDate", d.completed_date.into()),
                ("@IsComplete", d.is_complete.into()),
                ("@Condition1", d.cond[0].max(0).into()),
                ("@Condition2", d.cond[1].max(0).into()),
                ("@Condition3", d.cond[2].max(0).into()),
                ("@Condition4", d.cond[3].max(0).into()),
                ("@IsExist", d.is_exist.into()),
                ("@RepeatFinish", (if d.repeat_finish == -1 { 1 } else { d.repeat_finish }).into()),
                ("@RandDobule", d.rand_double.into()),
            ];
            if let Err(e) = world.db.call(DbName::Player, "SP_QuestData_Add", &params).await {
                tracing::error!("SP_QuestData_Add: {e:#}");
            }
        }
    }
}

/// QuestInventory.LoadFromDatabase (also the second load of a new day).
pub async fn load(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) {
    let cx = Ctx { world, c, pid: d.id() };
    let mut q = std::mem::take(&mut d.quests);
    let site = d.row.bytes("QuestSite");
    q.states = if site.is_empty() { vec![0; 200] } else { site };
    let list = rows(world, DbName::Player, "SP_QuestData_All", &[("@UserID", cx.pid.into())]).await;
    q.begin();
    for r in &list {
        let data = QuestData::from_row(r);
        let id = data.quest_id;
        if world.tables.quests.infos.contains_key(&id) {
            let quest = q.new_quest(world, id, data);
            q.add_quest_obj(&cx, quest);
        }
        q.datas.push(id);
    }
    q.commit(&cx);
    d.quests = q;
}

/// QuestInventory.SkipFightPropQuests: an "old player" gets the newbie quests that unlock fight
/// items done at once (their unlocks, gifts, EXP and gold).
pub async fn skip_fight_prop_quests(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) {
    if !d.row.bool("IsOldPlayer") {
        return;
    }
    let cx = Ctx { world, c, pid: d.id() };
    let mut q = std::mem::take(&mut d.quests);
    let mut finished = Vec::new();
    q.begin();
    for &id in &world.tables.quests.order {
        let info = &world.tables.quests.infos[&id];
        let awards = &world.tables.quests.goods[&id];
        if info.can_repeat || q.is_quest_finish(id) || !awards.iter().any(|a| fight_prop_step(a.reward_item_id).is_some()) {
            continue;
        }
        for a in awards {
            unlock_fight_prop(world, c, d, a.reward_item_id).await;
        }
        if info.reward_gp != 0 {
            crate::fight::add_gp(world, c, d, info.reward_gp).await;
        }
        if info.reward_gold != 0 {
            bag::add_gold(c, d, info.reward_gold);
        }
        if let Some(key) = q.find(id) {
            if let Some(x) = q.get(key) {
                x.data.is_complete = true;
                x.data.completed_date = now();
                x.data.dirty = true;
            }
            q.remove_quest(&cx, key);
        }
        q.set_quest_finish(id);
        finished.push(id);
    }
    if !finished.is_empty() {
        d.row.set("QuestSite", P::Bytes(q.states.clone()));
        let w = crate::player::base64_encode(&d.weakless);
        d.row.set("WeaklessGuildProgressStr", w);
        q.save(world).await;
        tracing::info!("Old player {}: skipped newbie quests {}", cx.pid, finished.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    }
    q.commit(&cx);
    d.quests = q;
}

/// QuestInventory.Restart (CheckNewDay): repeatable quests done are started again.
pub async fn restart(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) {
    let cx = Ctx { world, c, pid: d.id() };
    let mut q = std::mem::take(&mut d.quests);
    for id in q.datas.clone() {
        let Some(key) = q.find(id) else { continue };
        let Some(info) = world.tables.quests.infos.get(&id) else { continue };
        let done = q.get_ref(key).map(|x| x.data.is_complete).unwrap_or(false);
        if !(info.can_repeat && done) {
            continue;
        }
        let conds = world.tables.quests.conds(id);
        if let Some(x) = q.get(key) {
            for (i, cnd) in conds.iter().enumerate().take(4) {
                if x.data.cond[i] != cnd.para2 {
                    x.data.cond[i] = cnd.para2;
                    x.data.dirty = true;
                }
            }
            x.data.repeat_finish -= 1;
            x.data.is_complete = false;
            x.data.dirty = true;
        }
        // Reset(player), Update
        q.reset_conditions(&cx, key);
        q.quest_update(&cx, key);
        q.save(world).await;
    }
    d.quests = q;
}

/// Raises a GamePlayer event.
///
/// Walks the shared invocation list (a snapshot, as a C# multicast delegate does): quest
/// conditions and achievement record conditions in their subscription order.
pub fn fire(world: &World, c: &ClientHandle, d: &mut PlayerData, ev: Ev<'_>) {
    let cx = Ctx { world, c, pid: d.id() };
    let subs = d.subs.lock().clone();
    for s in subs {
        match s {
            Sub::Quest(key, ci) => d.quests.fire_one(&cx, key, ci, &ev),
            Sub::Ach(t) => crate::achievement::on_event(c, d, t, &ev),
        }
    }
}

/// GuildWarRules.Counts.
pub fn guild_war_counts(world: &World, room_type: i32, game_type: i32) -> bool {
    game_type == 1 || (prop_bool(world, "FreeMatchCountsAsGuildWar") && room_type == 0 && game_type == 0)
}

/// QuestAddHandler (176).
pub async fn add(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let n = pkg.read_int()?;
    let cx = Ctx { world, c, pid: d.id() };
    for _ in 0..n {
        let id = pkg.read_int()?;
        let mut q = std::mem::take(&mut d.quests);
        let r = q.add_quest(&cx, d, id).await;
        d.quests = q;
        if let Err(m) = r {
            tracing::debug!("AddQuest {id}: {m}");
        }
    }
    Ok(())
}

/// QuestRemoveHandler (177).
pub fn remove(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let id = pkg.read_int()?;
    let cx = Ctx { world, c, pid: d.id() };
    if let Some(key) = d.quests.find(id) {
        d.quests.remove_quest(&cx, key);
    }
    Ok(())
}

/// QuestCheckHandler (181): a ClientModifyCondition's value.
pub fn check(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let id = pkg.read_int()?;
    let cond_id = pkg.read_int()?;
    let value = pkg.read_int()?;
    let cx = Ctx { world, c, pid: d.id() };
    let Some(key) = d.quests.find(id) else { return Ok(()) };
    // GetConditionById: the first condition with that CondictionID
    if let Some((ci, cnd)) = world.tables.quests.conds(id).iter().enumerate().find(|(_, x)| x.condiction_id == cond_id) {
        if cnd.type_ == 20 {
            d.quests.set_value(&cx, key, ci, value);
        }
    }
    Ok(())
}

/// QuestFinishHandler (179).
pub async fn finish(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let id = pkg.read_int()?;
    let selected = pkg.read_int()?;
    let n = now();
    if d.last_drill_up_time + chrono::Duration::seconds(1) > n {
        return Ok(());
    }
    d.last_drill_up_time = n;
    let Some(key) = d.quests.find(id) else { return Ok(()) };
    if finish_quest(world, c, d, key, selected).await {
        let mut p = Packet::with_client(QUEST_FINISH, d.id());
        p.write_int(id);
        c.send(&mut p);
    }
    Ok(())
}

/// QuestInventory.Finish: BaseQuest.Finish, then the rewards (items to their bags or by mail,
/// fight items unlocked, buff, gold, money, GP, riches, offer, gift tokens) and the message.
async fn finish_quest(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, key: u64, selected: i32) -> bool {
    let cx = Ctx { world, c, pid: d.id() };
    let mut q = std::mem::take(&mut d.quests);
    let r = finish_inner(&cx, c, &mut q, d, key, selected).await;
    d.quests = q;
    // CommitAllChanges: CommitChanges (OnPropertiesChanged), equip, prop, farm bags
    crate::props::on_properties_changed(c, d);
    bag::commit_bags(world, c, d, &[0, 1, 13]).await;
    r
}

async fn finish_inner(cx: &Ctx<'_>, c: &Arc<ClientHandle>, q: &mut QuestInventory, d: &mut PlayerData, key: u64, selected: i32) -> bool {
    let world = cx.world;
    let Some(id) = q.get_ref(key).map(|x| x.id) else { return false };
    let Some(info) = world.tables.quests.infos.get(&id) else { return false };
    let check_bag = d.equip.find_first_empty_slot(d.equip.begin_slot) >= 0 && d.prop.find_first_empty_slot(d.prop.begin_slot) >= 0 && d.farm.find_first_empty_slot(d.farm.begin_slot) >= 0;
    if !check_bag {
        out::send_message(c, 0, "Bạn cần dọn túi trước khi hoàn thành nhiệm vụ.");
        q.on_changed(cx, key);
        return true;
    }
    if q.quest_finish(cx, d, key).await {
        let rand = q.get_ref(key).map(|x| x.data.rand_double).unwrap_or(1);
        let mut msg = String::new();
        let (mut main, mut prop, mut farm) = (Vec::new(), Vec::new(), Vec::new());
        for a in &world.tables.quests.goods[&id] {
            if a.is_select && a.reward_item_id != selected {
                continue;
            }
            let Some(t) = world.template(a.reward_item_id) else { continue };
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardProp", &[&t.name, &a.count]));
            msg.push(' ');
            let sex = if d.row.bool("Sex") { 1 } else { 2 };
            let need_sex = t.need_sex;
            if need_sex != 0 && need_sex != sex {
                continue;
            }
            let total = if a.is_count { a.count * rand } else { a.count };
            // MaxCount 0 would loop forever in C#
            let max = t.max_count.max(1);
            let bag_type = bag::template_bag_type(t.category_id);
            let mut len = 0;
            while len < total {
                let n = if len + max > a.count { a.count - len } else { max };
                let mut item = ItemInfo::create_from_template(t, n, 106);
                item.valid_date = a.valid;
                item.is_binds = true;
                item.strengthen_level = a.strengthen_level;
                item.attack_compose = a.attack_compose;
                item.defend_compose = a.defend_compose;
                item.agility_compose = a.agility_compose;
                item.luck_compose = a.luck_compose;
                match bag_type {
                    1 => prop.push(item),
                    13 => farm.push(item),
                    _ => main.push(item),
                }
                if t.template_id == 11408 {
                    // LoadMedals / OnPlayerAddItem("Medal")
                    let medal = d.medal_num();
                    d.row.set("Medal", medal);
                    crate::achievement::fire_local(cx.c, d, Ev::AddItem { kind: "Medal", value: n });
                }
                len += max;
            }
        }
        for (items, bt, name) in [(&main, 0, "Game.Server.GameObjects.Equip"), (&prop, 1, "Game.Server.GameObjects.Prop"), (&farm, 13, "Game.Server.GameObjects.FarmBag")] {
            let b = d.bag(bt).unwrap();
            if !items.is_empty() && b.empty_count(b.begin_slot) < items.len() as i32 {
                q.cancel_finish(cx, c, d, key).await;
                let m = format!("{}{} ", bag::tr(world, name, &[]), bag::tr(world, "Game.Server.Quests.BagFull", &[]));
                out::send_message(c, 1, &m);
                return false;
            }
        }
        let mut overdue = Vec::new();
        for item in main {
            stack_or_add_to(d, 0, item, &mut overdue);
        }
        for mut item in prop {
            if item.template_id == 11408 {
                item.count *= rand;
            }
            if item.category() != 10 {
                stack_or_add_to(d, 1, item, &mut overdue);
                continue;
            }
            unlock_fight_prop(world, c, d, item.template_id).await;
        }
        for item in farm {
            // farm items go to the equip bag (AddItem only)
            let begin = d.equip.begin_slot;
            if let Err(i) = d.equip.try_add_item(item, begin) {
                overdue.push(i);
            }
        }
        if !overdue.is_empty() {
            crate::mail::send_items_to_mail(world, c, d, overdue, Some("Túi đầy"), Some("Vật phẩm được gửi từ hệ thống"), crate::mail::MAIL_TYPE_ITEM_OVERDUE).await;
            crate::mail::send_mail_response(world, d.id(), crate::mail::MAIL_RESP_RECEIVER);
        }
        msg = bag::tr(world, "Game.Server.Quests.FinishQuest.Reward", &[]) + &msg;
        if info.reward_buff_id > 0 && info.reward_buff_date > 0 && world.template(info.reward_buff_id).is_some() {
            tracing::warn!("Quest {id}: reward buff {} not ported", info.reward_buff_id);
        }
        if info.reward_gold != 0 {
            let v = info.reward_gold * rand;
            bag::add_gold(c, d, v);
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardGold", &[&v]));
            msg.push(' ');
        }
        if info.reward_money != 0 {
            let v = info.reward_money * rand;
            crate::mail::add_money(world, c, d, v).await;
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardMoney", &[&v]));
            msg.push(' ');
        }
        if info.reward_gp != 0 {
            let v = info.reward_gp * rand;
            crate::fight::add_gp(world, c, d, v).await;
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardGB1", &[&v]));
            msg.push(' ');
        }
        let cid = d.row.i32("ConsortiaID");
        if info.reward_riches != 0 && cid != 0 {
            let mut v = info.reward_riches * rand;
            // AddRichesOffer
            if v > 0 {
                d.row.set("RichesOffer", d.row.i32("RichesOffer") + v);
                crate::props::on_properties_changed(c, d);
            }
            match world.db.call(DbName::Player, "SP_Consortia_Riches_Add", &[("@ConsortiaID", cid.into()), ("@Riches", v.into()), ("@Type", 0.into()), ("@UserName", "".into())]).await {
                Ok(r) => v = r.out_i32("Riches").unwrap_or(v),
                Err(e) => tracing::error!("ConsortiaRichAdd: {e:#}"),
            }
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardRiches", &[&v]));
            msg.push(' ');
        }
        if info.reward_offer != 0 {
            let v = info.reward_offer * rand;
            crate::fight::add_offer(c, d, v, false);
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardOffer", &[&v]));
            msg.push(' ');
        }
        if info.reward_gift_token != 0 {
            let v = info.reward_gift_token * rand;
            bag::add_gift_token(c, d, v);
            msg.push_str(&bag::tr(world, "Game.Server.Quests.FinishQuest.RewardGiftToken", &[&format!("{v} ")]));
        }
        out::send_message(c, 0, &msg);
        q.remove_quest(cx, key);
        q.set_quest_finish(id);
        d.row.set("QuestSite", P::Bytes(q.states.clone()));
        q.save(world).await;
    }
    q.on_changed(cx, key);
    true
}

/// PlayerInventory.StackItemToAnother(item) || AddItem(item) (from BeginSlot); else overdue.
fn stack_or_add_to(d: &mut PlayerData, bt: i32, item: ItemInfo, overdue: &mut Vec<ItemInfo>) -> bool {
    let Some(b) = d.bag_mut(bt) else {
        overdue.push(item);
        return false;
    };
    if b.stack_item_to_another(&item) {
        return true;
    }
    let begin = b.begin_slot;
    match b.try_add_item(item, begin) {
        Ok(()) => true,
        Err(i) => {
            overdue.push(i);
            false
        }
    }
}
