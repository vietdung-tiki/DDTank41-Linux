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
}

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
        t.pve_infos = rows(db, "SP_PveInfos_All").await.iter().map(|r| (r.i32("ID"), r.i32("LevelLimits"))).collect();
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
}

impl World {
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
