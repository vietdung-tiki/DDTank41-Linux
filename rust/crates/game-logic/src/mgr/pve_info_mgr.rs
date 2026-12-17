//! C#: Game.Logic/PveInfoMgr.cs (complete).

use super::MgrCell;
use crate::prelude::*;

/// C#: PveInfoMgr.cs:16 dictionary_0 (starts as an empty dictionary; ReLoad swaps in a non-empty one).
static PVE_INFOS: MgrCell<NetDict<i32, &'static PveInfo>> = MgrCell::new();

/// C#: PveInfoMgr.cs:12
pub struct PveInfoMgr;

impl PveInfoMgr {
    /// Installs `infos` as the loaded dictionary (no C# equivalent: harnesses and tests that have
    /// no database).
    pub fn install(infos: NetDict<i32, &'static PveInfo>) {
        PVE_INFOS.set(infos);
    }
    fn infos() -> Option<&'static NetDict<i32, &'static PveInfo>> {
        PVE_INFOS.try_get()
    }
    /// C#: PveInfoMgr.cs:22
    pub fn init() -> bool {
        Self::re_load()
    }
    /// C#: PveInfoMgr.cs:27
    pub fn re_load() -> bool {
        let dictionary = Self::load_from_database();
        if dictionary.len() > 0 {
            PVE_INFOS.set(dictionary);
        }
        true
    }
    /// C#: PveInfoMgr.cs:44 (PveBussiness.GetAllPveInfos, Bussiness/PveBussiness.cs:11)
    pub fn load_from_database() -> NetDict<i32, &'static PveInfo> {
        let mut dictionary = NetDict::new();
        for r in super::read_proc(super::bussiness::CROSS_DB, "SP_PveInfos_All") {
            let info = PveInfo {
                id: r.i32("Id"),
                name: r.str("Name"),
                type_: r.i32("Type"),
                level_limits: r.i32("LevelLimits"),
                simple_template_ids: r.str("SimpleTemplateIds"),
                normal_template_ids: r.str("NormalTemplateIds"),
                hard_template_ids: r.str("HardTemplateIds"),
                terror_template_ids: r.str("TerrorTemplateIds"),
                pic: r.str("Pic"),
                description: r.str("Description"),
                ordering: r.i32("Ordering"),
                advice_tips: r.str("AdviceTips"),
                simple_game_script: r.opt_str("SimpleGameScript"),
                normal_game_script: r.opt_str("NormalGameScript"),
                hard_game_script: r.opt_str("HardGameScript"),
                terror_game_script: r.opt_str("TerrorGameScript"),
                // `reader[x] == null` is never true for DBNull: NULL reads as "" (DBNull.ToString())
                boss_fight_need_money: r.str("BossFightNeedMoney"),
                last_floor: r.str("LastFloor"),
                epic_game_script: None,
                epic_template_ids: None,
            };
            if !dictionary.contains_key(&info.id) {
                dictionary.insert(info.id, super::leak(info));
            }
        }
        dictionary
    }
    /// C#: PveInfoMgr.cs:59
    pub fn get_pve_info_by_id(id: i32) -> Option<&'static PveInfo> {
        Self::infos().and_then(|d| d.get(&id).copied())
    }
    /// C#: PveInfoMgr.cs:68 (dictionary_0 is never null: ReLoad only fills the empty dictionary)
    pub fn get_pve_info() -> Vec<&'static PveInfo> {
        Self::infos().map(|d| d.values().copied().collect()).unwrap_or_default()
    }
    /// C#: PveInfoMgr.cs:77. First match in dictionary (= SP_PveInfos_All) order.
    pub fn get_pve_info_by_type(room_type: ERoomType, level_limits: i32) -> Option<&'static PveInfo> {
        let d = Self::infos()?;
        let rt = room_type.0;
        if room_type == ERoomType::Exploration {
            return d.values().copied().find(|c| c.type_ == rt && c.level_limits == level_limits);
        }
        // Boss, Dungeon, FightLab, Freshman, Academy, Labyrinth, CoupleBoss
        if [ERoomType::Boss, ERoomType::Dungeon, ERoomType::FightLab, ERoomType::Freshman, ERoomType::Academy, ERoomType::Labyrinth, ERoomType::CoupleBoss]
            .contains(&room_type)
        {
            return d.values().copied().find(|c| c.type_ == rt);
        }
        None
    }
    /// C#: PveInfoMgr.cs:108 (an empty list makes `Next(0, 0)` = 0 and `pves[0]` throw)
    pub fn get_random_pve() -> &'static PveInfo {
        let pves: Vec<&'static PveInfo> = Self::infos().map(|d| d.values().copied().filter(|x| x.type_ == 4).collect()).unwrap_or_default();
        let i = rnd::next_range(0, pves.len() as i32);
        pves.get(i as usize).copied().unwrap_or_else(|| panic!("ArgumentOutOfRangeException: PveInfoMgr.GetRandomPve"))
    }
}
