//! Process-wide state: GameServer.Instance (config, database), WorldMgr (players online),
//! LoginMgr (clients waiting for Center's answer), and the template tables phase 1 needs.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDateTime;
use ddt_core::{AppSettings, Db, DbName};
use game_logic::data::item_template_info::ItemTemplateInfo;
use parking_lot::Mutex;
use rsa::RsaPrivateKey;

use crate::client::ClientHandle;
use crate::config::GameServerConfig;
use crate::connector::Link;

pub fn now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// EdictumInfo as WorldMgr keeps it (ID, BeginDate, EndDate).
pub struct Edictum {
    pub id: i32,
    pub begin: NaiveDateTime,
    pub end: NaiveDateTime,
}

/// NewTitleInfo (NewTitleMgr, SP_New_Title_All).
pub struct NewTitle {
    pub name: String,
    pub att: i32,
    pub def: i32,
    pub agi: i32,
    pub luck: i32,
}

/// ExerciseInfo (ExerciseMgr, SP_Exercise_All): GP and the five gains of one level.
pub struct Exercise {
    pub gp: i32,
    pub a: i32,
    pub ag: i32,
    pub d: i32,
    pub h: i32,
    pub l: i32,
}

/// TotemInfo (TotemMgr, SP_Totem_All): AddAttack, AddAgility, AddDefence, AddLuck, AddBlood,
/// AddDamage, AddGuard.
pub type Totem = [i32; 7];

/// The managers' tables UpdatePlayerProperties and the login read (loaded once at start).
#[derive(Default)]
pub struct Tables {
    /// LevelMgr: grade -> (GP, Blood).
    pub levels: HashMap<i32, (i32, i32)>,
    /// ExerciseMgr: grade (Grage) -> info.
    pub exercises: HashMap<i32, Exercise>,
    pub new_titles: HashMap<i32, NewTitle>,
    pub totems: HashMap<i32, Totem>,
    /// PveInfoMgr: (ID, LevelLimits) in SP_PveInfos_All order.
    pub pve_infos: Vec<(i32, i32)>,
    /// StrengthenMgr._strengthens: StrengthenLevel -> (Rock, Rock1, Rock2, Rock3).
    pub strengthens: HashMap<i32, [i32; 4]>,
    /// StrengthenMgr._Strengthens_Goods in SP order: (ID, Level, CurrentEquip, GainEquip, OrginEquip).
    pub strengthen_goods: Vec<[i32; 5]>,
    /// FusionMgr._fusions: sorted non-zero Item1..4 concatenated -> Reward (first row wins).
    pub fusions: HashMap<String, i32>,
    /// CardMgr (SP_Get_CardUpdateCondiction, SP_Get_CardUpdateInfo).
    pub cards: crate::card::CardTables,
    /// QuestMgr (SP_Quest_All, SP_Quest_Condiction_All, SP_Quest_Goods_All).
    pub quests: crate::quest::QuestMgr,
    /// AchievementMgr (SP_Achievement_All, SP_Achievement_Condition_All, SP_Achievement_Reward_All).
    pub achievements: crate::achievement::AchMgr,
    /// ConsortiaExtraMgr._consortiaBuffTemp ids in load order (SP_Consortia_Buff_Temp_All; the
    /// C# capture lists the game DB's 40 rows, not the player DB's 34).
    pub consortia_buff_temp: Vec<i32>,
    /// AwardMgr._dailyAward values (SP_Daily_Award_All): (Type, TemplateID, ValidDate).
    pub daily_award: Vec<(i32, i32, i32)>,
    /// ItemBoxMgr (SP_ItemsBox_All) and ItemMgr._timeBoxs (SP_TimeBox_Award_All).
    pub item_boxes: crate::itembox::ItemBoxes,
    /// DropMgr (SP_Drop_Condiction_All, SP_Drop_Item_All).
    pub drops: crate::drop::DropTables,
    /// PetMgr and PetMoePropertyMgr.
    pub pets: crate::pet::PetTables,
    /// EventAwardMgr.m_EventAwards (SP_EventAwardItem_All): ActivityType -> rows in SP order.
    pub event_awards: HashMap<i32, Vec<crate::actives::EventAward>>,
    /// WorldEventMgr.m_luckyStartToptenAward (SP_LuckyStart_Topten_Award_All, first row of an ID).
    pub lucky_topten: Vec<crate::actives::ToptenAward>,
    /// ActiveMgr.m_ActivitySystemItems (SP_ActivitySystemItem_All): ActivityType -> rows.
    pub activity_items: HashMap<i32, Vec<crate::actives::ActivityItem>>,
}

/// StrengthenGoodsInfo column indices in `Tables::strengthen_goods`.
pub const SG_LEVEL: usize = 1;
pub const SG_CURRENT: usize = 2;
pub const SG_GAIN: usize = 3;
pub const SG_ORGIN: usize = 4;

impl Tables {
    pub async fn load(db: &Db) -> Tables {
        async fn rows(db: &Db, p: &str) -> Vec<ddt_core::R> {
            match db.call(DbName::Game, p, &[]).await {
                Ok(r) => r.into_rows(),
                Err(e) => {
                    tracing::error!("{p}: {e:#}");
                    Vec::new()
                }
            }
        }
        let mut t = Tables::default();
        for r in rows(db, "SP_Level_All").await {
            t.levels.insert(r.i32("Grade"), (r.i32("GP"), r.i32("Blood")));
        }
        for r in rows(db, "SP_Exercise_All").await {
            t.exercises.insert(
                r.i32("Grage"),
                Exercise { gp: r.i32("GP"), a: r.i32("ExerciseA"), ag: r.i32("ExerciseAG"), d: r.i32("ExerciseD"), h: r.i32("ExerciseH"), l: r.i32("ExerciseL") },
            );
        }
        for r in rows(db, "SP_New_Title_All").await {
            t.new_titles.insert(r.i32("ID"), NewTitle { name: r.str("Name"), att: r.i32("Att"), def: r.i32("Def"), agi: r.i32("Agi"), luck: r.i32("Luck") });
        }
        for r in rows(db, "SP_Totem_All").await {
            t.totems.insert(
                r.i32("ID"),
                [r.i32("AddAttack"), r.i32("AddAgility"), r.i32("AddDefence"), r.i32("AddLuck"), r.i32("AddBlood"), r.i32("AddDamage"), r.i32("AddGuard")],
            );
        }
        t.quests = crate::quest::QuestMgr::from_rows(rows(db, "SP_Quest_All").await, rows(db, "SP_Quest_Condiction_All").await, rows(db, "SP_Quest_Goods_All").await);
        t.achievements = crate::achievement::AchMgr::from_rows(
            rows(db, "SP_Achievement_All").await,
            rows(db, "SP_Achievement_Condition_All").await,
            rows(db, "SP_Achievement_Reward_All").await,
        );
        for r in rows(db, "SP_Consortia_Buff_Temp_All").await {
            let id = r.i32("id");
            if !t.consortia_buff_temp.contains(&id) {
                t.consortia_buff_temp.push(id);
            }
        }
        let mut seen = std::collections::HashSet::new();
        for r in rows(db, "SP_Daily_Award_All").await {
            if seen.insert(r.i32("ID")) {
                t.daily_award.push((r.i32("Type"), r.i32("TemplateID"), r.i32("ValidDate")));
            }
        }
        t.item_boxes = crate::itembox::ItemBoxes::from_rows(rows(db, "SP_ItemsBox_All").await, rows(db, "SP_TimeBox_Award_All").await);
        t.drops = crate::drop::DropTables::from_rows(rows(db, "SP_Drop_Condiction_All").await, rows(db, "SP_Drop_Item_All").await);
        for r in rows(db, "SP_EventAwardItem_All").await {
            t.event_awards.entry(r.i32("ActivityType")).or_default().push(crate::actives::EventAward::from_row(&r));
        }
        for r in rows(db, "SP_LuckyStart_Topten_Award_All").await {
            let a = crate::actives::ToptenAward::from_row(&r);
            if !t.lucky_topten.iter().any(|x| x.id == a.id) {
                t.lucky_topten.push(a);
            }
        }
        for r in rows(db, "SP_ActivitySystemItem_All").await {
            t.activity_items.entry(r.i32("ActivityType")).or_default().push(crate::actives::ActivityItem::from_row(&r));
        }
        t.pve_infos = rows(db, "SP_PveInfos_All").await.iter().map(|r| (r.i32("ID"), r.i32("LevelLimits"))).collect();
        for r in rows(db, "SP_Item_Strengthen_All").await {
            t.strengthens.entry(r.i32("StrengthenLevel")).or_insert([r.i32("Rock"), r.i32("Rock1"), r.i32("Rock2"), r.i32("Rock3")]);
        }
        for r in rows(db, "SP_Item_StrengthenGoodsInfo_All").await {
            let id = r.i32("ID");
            if !t.strengthen_goods.iter().any(|g| g[0] == id) {
                t.strengthen_goods.push([id, r.i32("Level"), r.i32("CurrentEquip"), r.i32("GainEquip"), r.i32("OrginEquip")]);
            }
        }
        t.cards = crate::card::CardTables::from_rows(rows(db, "SP_Get_CardUpdateCondiction").await, rows(db, "SP_Get_CardUpdateInfo").await);
        t.pets = crate::pet::PetTables::from_rows(
            rows(db, "SP_PetConfig_All").await,
            rows(db, "SP_PetLevel_All").await,
            rows(db, "SP_PetSkillTemplateInfo_All").await,
            rows(db, "SP_PetTemplateInfo_All").await,
            rows(db, "SP_PetExpItemPriceInfo_All").await,
            rows(db, "SP_PetFightProperty_All").await,
            rows(db, "SP_PetStarExp_All").await,
            rows(db, "SP_Pet_Moe_Property_All").await,
        );
        for r in rows(db, "SP_Fusion_All").await {
            let mut l = [r.i32("Item1"), r.i32("Item2"), r.i32("Item3"), r.i32("Item4")];
            l.sort();
            let key: String = l.iter().filter(|&&x| x != 0).map(|x| x.to_string()).collect();
            t.fusions.entry(key).or_insert(r.i32("Reward"));
        }
        t
    }

    /// LevelMgr.MaxLevel (the number of levels).
    pub fn max_level(&self) -> i32 {
        self.levels.len() as i32
    }

    /// LevelMgr.GetLevel(GP).
    pub fn level_of(&self, gp: i32) -> i32 {
        let max = self.max_level();
        if self.levels.get(&max).map(|l| gp >= l.0).unwrap_or(false) {
            return max;
        }
        for i in 1..=max {
            if self.levels.get(&i).map(|l| gp < l.0).unwrap_or(false) {
                return if i - 1 != 0 { i - 1 } else { 1 };
            }
        }
        1
    }

    /// LevelMgr.LevelPlusBlood.
    pub fn level_plus_blood(&self, grade: i32) -> i32 {
        self.levels.get(&grade).map(|l| l.1).unwrap_or_else(|| {
            tracing::error!("Level {grade} not found!");
            0
        })
    }

    /// ExerciseMgr.GetExercise(GP, type).
    pub fn exercise(&self, gp: i32, kind: &str) -> i32 {
        let mut v = 0;
        for i in 1..=self.exercises.len() as i32 {
            let Some(e) = self.exercises.get(&i) else { return v };
            if e.gp >= gp {
                return v;
            }
            v = match kind {
                "A" => e.a,
                "AG" => e.ag,
                "D" => e.d,
                "H" => e.h,
                "L" => e.l,
                _ => v,
            };
        }
        v
    }

    /// StrengthenMgr.FindStrengthenGoodsInfo(level, templateId).
    pub fn find_strengthen_goods(&self, level: i32, template_id: i32) -> Option<[i32; 5]> {
        self.strengthen_goods.iter().find(|g| g[SG_LEVEL] == level && g[SG_CURRENT] == template_id).copied()
    }

    /// StrengthenMgr.FindRealStrengthenGoodInfo: FindTransferInfo(templateId) (Gain or Current
    /// equip), then FindStrengthenGoodsInfo(level, its OrginEquip).
    pub fn find_real_strengthen_goods(&self, level: i32, template_id: i32) -> Option<[i32; 5]> {
        let t = self.strengthen_goods.iter().find(|g| g[SG_GAIN] == template_id || g[SG_CURRENT] == template_id)?;
        self.find_strengthen_goods(level, t[SG_ORGIN])
    }

    /// TotemMgr.GetTotemProp(id, type): the sum over totems 10001..=id.
    pub fn totem_prop(&self, id: i32, kind: usize) -> i32 {
        (10001..=id).map(|i| self.totems.get(&i).map(|t| t[kind]).unwrap_or(0)).sum()
    }
}

pub const TOTEM_ATT: usize = 0;
pub const TOTEM_AGI: usize = 1;
pub const TOTEM_DEF: usize = 2;
pub const TOTEM_LUC: usize = 3;
pub const TOTEM_BLO: usize = 4;
pub const TOTEM_DAM: usize = 5;
pub const TOTEM_GUA: usize = 6;

/// UserRankDateInfo (RankMgr._newRanks): FightPower / ConsortiaFightPower places.
#[derive(Clone, Copy, Default)]
pub struct RankDate {
    pub fight_power: i32,
    pub consortia_fight_power: i32,
}

pub struct World {
    pub settings: AppSettings,
    pub config: GameServerConfig,
    pub db: Db,
    pub http: reqwest::Client,
    /// LanguageMgr (LanguagePath, relative to the program folder).
    pub lang: ddt_core::lang::Language,
    /// WorldMgr.RsaCryptor (Configuration.PrivateKey).
    pub rsa: RsaPrivateKey,
    /// ItemMgr: template id -> template (SP_Items_All).
    pub templates: HashMap<i32, &'static ItemTemplateInfo>,
    /// ItemTemplateInfo.SuitId (not in game-logic's template): template id -> suit id.
    pub suit_ids: HashMap<i32, i32>,
    /// The SP_Items_All rows, for the ItemTemplateInfo members game-logic's template does not
    /// carry (NeedLevel, BagType, ReclaimType/Value, FusionType...): see `tmpl_i32`.
    pub template_rows: HashMap<i32, ddt_core::R>,
    /// ItemMgr._items iteration order (SP_Items_All order, first row of an id), for the
    /// first-match searches (GetGoodsbyFusionTypeandLevel).
    pub template_order: Vec<i32>,
    /// ShopMgr.m_shop: SP_Shop_All rows by ID (first row of an ID wins).
    pub shop_items: HashMap<i32, ddt_core::R>,
    /// ShopMgr.m_shopGoodsShowLists keys: SP_ShopGoodsShowList_All ShopId values.
    pub shop_show_ids: std::collections::HashSet<i32>,
    /// GameProperties (Server_Config name -> value), read once at start.
    pub game_props: HashMap<String, String>,
    pub tables: Tables,
    /// RankMgr._newRanks (SP_Sys_Users_Rank_Date_All), reloaded hourly.
    pub rank_dates: Mutex<HashMap<i32, RankDate>>,
    /// RoomMgr.WaitingRoom: the ids of the players in the hall scene, in the order they entered.
    pub waiting_room: Mutex<Vec<i32>>,
    pub edictums: Mutex<Vec<Edictum>>,
    /// GameServer.LoginServer.
    pub center: Mutex<Option<Arc<Link>>>,
    /// LoginMgr._players: player id -> client.
    pub login: Mutex<HashMap<i32, Arc<ClientHandle>>>,
    /// WorldMgr.m_players: player id -> client of a logged-in player.
    pub players: Mutex<HashMap<i32, Arc<ClientHandle>>>,
    /// One generator for the handlers' static Random / RandomSafe instances. Seeded from env
    /// DDT_ROAD_SEED for repeatable runs, else from the clock.
    pub rng: Arc<Mutex<ddt_core::net::NetRandom>>,
    /// LittleGameWorldMgr.
    pub little: Arc<crate::little_game::LittleWorld>,
    /// RoomMgr.WorldBossRoom.
    pub boss: crate::world_boss::WorldBossRoom,
    /// ActiveSystemMgr.m_recordList: the lucky star reward records (TemplateID, Count, nickName).
    pub luck_star_records: Mutex<Vec<(i32, i32, String)>>,
}

/// The seed of `World::rng`.
pub fn rng_seed() -> i32 {
    match std::env::var("DDT_ROAD_SEED").ok().and_then(|v| v.trim().parse().ok()) {
        Some(s) => s,
        None => chrono::Local::now().timestamp_subsec_nanos() as i32 ^ chrono::Local::now().timestamp() as i32,
    }
}

impl World {
    /// Random.Next(max).
    pub fn rand(&self, max: i32) -> i32 {
        self.rng.lock().next_max(max)
    }

    /// Random.Next(min, max).
    pub fn rand_range(&self, min: i32, max: i32) -> i32 {
        self.rng.lock().next_range(min, max)
    }

    /// Random.NextDouble().
    pub fn rand_double(&self) -> f64 {
        self.rng.lock().next_double()
    }

    /// RandomSafe.Next(min, max): Next(1, 50) draws, then that many Next(min, max), the last one wins.
    pub fn rand_safe(&self, min: i32, max: i32) -> i32 {
        let mut r = self.rng.lock();
        let n = r.next_range(1, 50);
        let mut v = max - 1;
        for _ in 0..n {
            v = r.next_range(min, max);
        }
        v
    }

    /// ItemMgr.GetGoodsbyFusionTypeandLevel: the first template (ItemMgr order) with that
    /// FusionType and Level.
    pub fn goods_by_fusion_type_and_level(&self, fusion_type: i32, level: i32) -> Option<&'static ItemTemplateInfo> {
        self.template_order
            .iter()
            .find(|&&id| self.tmpl_i32(id, "FusionType") == fusion_type && self.template(id).map(|t| t.level == level).unwrap_or(false))
            .and_then(|&id| self.template(id))
    }

    pub fn template(&self, id: i32) -> Option<&'static ItemTemplateInfo> {
        self.templates.get(&id).copied()
    }

    /// An ItemTemplateInfo int member read from its SP_Items_All row (0 for an unknown template).
    pub fn tmpl_i32(&self, id: i32, col: &str) -> i32 {
        self.template_rows.get(&id).map(|r| r.i32(col)).unwrap_or(0)
    }

    pub fn tmpl_bool(&self, id: i32, col: &str) -> bool {
        self.template_rows.get(&id).map(|r| r.bool(col)).unwrap_or(false)
    }

    pub fn prop(&self, name: &str) -> Option<&str> {
        // GameProperties.LoadProperty: the ConfigProperty default when Server_Config has no row.
        self.game_props
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
            .or_else(|| crate::props_default::DEFAULTS.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| *v))
    }

    /// A GameProperties int (Convert.ChangeType; the default when it does not parse).
    pub fn prop_i32(&self, name: &str) -> i32 {
        self.prop(name).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
    }

    /// A GameProperties date (DateTime.Parse).
    pub fn prop_date(&self, name: &str) -> Option<NaiveDateTime> {
        self.prop(name).and_then(ddt_core::db::parse_net_date)
    }

    /// WorldMgr.GetAllPlayers: (id, client) of every logged-in player (C# keeps the Dictionary
    /// order; here they are sorted by id).
    pub fn players_snapshot(&self) -> Vec<(i32, Arc<ClientHandle>)> {
        let mut v: Vec<(i32, Arc<ClientHandle>)> = self.players.lock().iter().map(|(k, c)| (*k, c.clone())).collect();
        v.sort_by_key(|x| x.0);
        v
    }

    /// WorldMgr.GetClientByPlayerNickName.
    pub fn client_by_nick(&self, nick: &str) -> Option<Arc<ClientHandle>> {
        self.players_snapshot().into_iter().map(|x| x.1).find(|c| c.player().and_then(|p| p.nick_name()).as_deref() == Some(nick))
    }

    /// The client of an online player.
    pub fn client_of(&self, id: i32) -> Option<Arc<ClientHandle>> {
        self.players.lock().get(&id).cloned()
    }

    /// RankMgr.ReLoad: PlayerBussiness.UpdateRank (the ten SP_Sys_Update_* procedures) then the
    /// rank dates (SP_Sys_Users_Rank_Date_All).
    pub async fn reload_ranks(&self) {
        for p in [
            "SP_Sys_Update_Consortia_DayList",
            "SP_Sys_Update_Consortia_FightPower",
            "SP_Sys_Update_Consortia_Honor",
            "SP_Sys_Update_Consortia_List",
            "SP_Sys_Update_Consortia_WeekList",
            "SP_Sys_Update_OfferList",
            "SP_Sys_Update_Users_DayList",
            "SP_Sys_Update_Users_List",
            "SP_Sys_Update_Users_WeekList",
            "SP_Sys_Update_Users_Rank_Date",
        ] {
            if let Err(e) = self.db.call(DbName::Player, p, &[]).await {
                // "Init UpdatePersonalRank": the C# stops at the first error
                tracing::error!("Init UpdatePersonalRank: {p}: {e:#}");
                break;
            }
        }
        match self.db.call(DbName::Player, "SP_Sys_Users_Rank_Date_All", &[]).await {
            Ok(r) => {
                let mut m = HashMap::new();
                for r in r.rows() {
                    m.entry(r.i32("UserID")).or_insert(RankDate { fight_power: r.i32("FightPower"), consortia_fight_power: r.i32("ConsortiaFightPower") });
                }
                *self.rank_dates.lock() = m;
            }
            Err(e) => tracing::error!("RankMgr: {e:#}"),
        }
    }

    pub fn send_center(&self, p: &mut ddt_core::packet::Packet) {
        if let Some(c) = self.center.lock().as_ref() {
            c.send(p);
        }
    }

    /// LoginMgr.Add: a previous client of the same player is kicked.
    pub fn login_add(&self, id: i32, c: Arc<ClientHandle>) {
        let old = self.login.lock().insert(id, c.clone());
        if let Some(o) = old {
            if !Arc::ptr_eq(&o, &c) {
                o.disconnect();
            }
        }
    }

    /// LoginMgr.ContainsUser(account).
    pub fn login_contains_account(&self, account: &str) -> bool {
        self.login.lock().values().any(|c| c.account().as_deref() == Some(account))
    }

    /// LoginMgr.ClearLoginPlayer(id, client).
    pub fn login_clear(&self, id: i32, c: &Arc<ClientHandle>) {
        let mut l = self.login.lock();
        if l.get(&id).map(|x| Arc::ptr_eq(x, c)).unwrap_or(false) {
            l.remove(&id);
        }
    }

    /// WorldMgr.AddPlayer.
    pub fn add_player(&self, id: i32, c: Arc<ClientHandle>) -> bool {
        let mut p = self.players.lock();
        if p.contains_key(&id) {
            return false;
        }
        p.insert(id, c);
        true
    }

    /// WorldMgr.RemovePlayer: Center hears SendUserOffline.
    pub fn remove_player(&self, id: i32, consortia_id: i32) -> bool {
        if self.players.lock().remove(&id).is_none() {
            return false;
        }
        crate::center::send_user_offline(self, id, consortia_id);
        true
    }

    /// GameProperties.Load: ServiceBussiness.GetServerPropertyByKey reads `Server_Config` of the
    /// player database (conString), not the cross-zone one (whose rows differ: LeftRouterEndDate
    /// is 2050 there, 2010 in the player DB).
    pub async fn load_game_props(db: &Db) -> HashMap<String, String> {
        match db.call(DbName::Player, "SP_Server_Config", &[]).await {
            Ok(res) => res.rows().iter().map(|r| (r.str("Name"), r.str("Value"))).collect(),
            Err(e) => {
                tracing::error!("GameProperties: {e:#}");
                HashMap::new()
            }
        }
    }
}
