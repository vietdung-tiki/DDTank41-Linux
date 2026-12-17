//! C#: Game.Logic/NPCInfoMgr.cs (complete).

use super::MgrCell;
use crate::prelude::*;

/// C#: NPCInfoMgr.cs:17 m_npcs (empty until ReLoad swaps in a non-empty dictionary).
static NPCS: MgrCell<NetDict<i32, &'static NpcInfo>> = MgrCell::new();

/// C#: NPCInfoMgr.cs:11
pub struct NPCInfoMgr;

impl NPCInfoMgr {
    /// Installs `infos` as the loaded dictionary (no C# equivalent: harnesses and tests that have
    /// no database).
    pub fn install(infos: NetDict<i32, &'static NpcInfo>) {
        NPCS.set(infos);
    }
    /// C#: NPCInfoMgr.cs:21
    pub fn get_npc_info_by_id(id: i32) -> Option<&'static NpcInfo> {
        NPCS.try_get().and_then(|d| d.get(&id).copied())
    }
    /// C#: NPCInfoMgr.cs:30
    pub fn init() -> bool {
        Self::re_load()
    }
    /// C#: NPCInfoMgr.cs:35 (ProduceBussiness.GetAllNPCInfo, Bussiness/ProduceBussiness.cs:1465)
    fn load_from_database() -> NetDict<i32, &'static NpcInfo> {
        let mut dictionary = NetDict::new();
        for r in super::read_proc(super::bussiness::CROSS_DB, "SP_NPC_Info_All") {
            let info = NpcInfo {
                id: r.i32("ID"),
                name: r.str("Name"),
                level: r.i32("Level"),
                camp: r.i32("Camp"),
                type_: r.i32("Type"),
                blood: r.i32("Blood"),
                x: r.i32("X"),
                y: r.i32("Y"),
                width: r.i32("Width"),
                height: r.i32("Height"),
                move_min: r.i32("MoveMin"),
                move_max: r.i32("MoveMax"),
                base_damage: r.i32("BaseDamage"),
                base_guard: r.i32("BaseGuard"),
                attack: r.i32("Attack"),
                defence: r.i32("Defence"),
                agility: r.i32("Agility"),
                lucky: r.i32("Lucky"),
                model_id: r.str("ModelID"),
                resources_path: r.str("ResourcesPath"),
                drop_rate: r.str("DropRate"),
                experience: r.i32("Experience"),
                delay: r.i32("Delay"),
                immunity: r.i32("Immunity"),
                alert: r.i32("Alert"),
                range: r.i32("Range"),
                preserve: r.i32("Preserve"),
                script: r.str("Script"),
                fire_x: r.i32("FireX"),
                fire_y: r.i32("FireY"),
                drop_id: r.i32("DropId"),
                current_ball_id: r.i32("CurrentBallId"),
                speed: r.i32("speed").into(),
                probability: 0,
            };
            if !dictionary.contains_key(&info.id) {
                dictionary.insert(info.id, super::leak(info));
            }
        }
        dictionary
    }
    /// C#: NPCInfoMgr.cs:52
    pub fn re_load() -> bool {
        let dictionary = Self::load_from_database();
        if dictionary.len() > 0 {
            NPCS.set(dictionary);
        }
        true
    }
}
