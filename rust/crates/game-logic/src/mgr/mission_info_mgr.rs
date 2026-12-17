//! C#: Game.Logic/MissionInfoMgr.cs (complete).

use super::MgrCell;
use crate::prelude::*;

/// C#: MissionInfoMgr.cs:17 m_missionInfos (empty until Reload swaps in a non-empty dictionary).
static MISSION_INFOS: MgrCell<NetDict<i32, &'static MissionInfo>> = MgrCell::new();

/// C#: MissionInfoMgr.cs:11
pub struct MissionInfoMgr;

impl MissionInfoMgr {
    /// Installs `infos` as the loaded dictionary (no C# equivalent: harnesses and tests that have
    /// no database).
    pub fn install(infos: NetDict<i32, &'static MissionInfo>) {
        MISSION_INFOS.set(infos);
    }
    /// C#: MissionInfoMgr.cs:21
    pub fn get_mission_info(id: i32) -> Option<&'static MissionInfo> {
        MISSION_INFOS.try_get().and_then(|d| d.get(&id).copied())
    }
    /// C#: MissionInfoMgr.cs:30
    pub fn init() -> bool {
        Self::reload()
    }
    /// C#: MissionInfoMgr.cs:35 (ProduceBussiness.GetAllMissionInfo, Bussiness/ProduceBussiness.cs:1418)
    fn load_from_database() -> NetDict<i32, &'static MissionInfo> {
        let mut dictionary = NetDict::new();
        for r in super::read_proc(super::bussiness::CROSS_DB, "SP_Mission_Info_All") {
            let info = MissionInfo {
                id: r.i32("ID"),
                name: r.str("Name"),
                total_count: r.i32("TotalCount"),
                total_turn: r.i32("TotalTurn"),
                script: r.str("Script"),
                success: r.str("Success"),
                failure: r.str("Failure"),
                description: r.str("Description"),
                increment_delay: r.i32("IncrementDelay"),
                delay: r.i32("Delay"),
                title: r.str("Title"),
                param1: r.i32("Param1"),
                param2: r.i32("Param2"),
                try_again: r.bool("TryAgain"),
                try_again_cost: r.i32("TryAgainCost"),
                ..MissionInfo::default()
            };
            if !dictionary.contains_key(&info.id) {
                dictionary.insert(info.id, super::leak(info));
            }
        }
        dictionary
    }
    /// C#: MissionInfoMgr.cs:52
    pub fn reload() -> bool {
        let dictionary = Self::load_from_database();
        if dictionary.len() > 0 {
            MISSION_INFOS.set(dictionary);
        }
        true
    }
}
