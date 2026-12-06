//! C#: Game.Logic/BallConfigMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: BallConfigMgr.cs:15 m_infos
pub static BALL_CONFIG_MGR: MgrCell<NetDict<i32, &'static BallConfigInfo>> = MgrCell::new();

/// C#: BallConfigMgr.cs:11
pub struct BallConfigMgr;

impl BallConfigMgr {
    /// C#: BallConfigMgr.cs:17
    pub fn find_ball(id: i32) -> Option<&'static BallConfigInfo> {
        let m = BALL_CONFIG_MGR.get();
        if m.contains_key(&id) {
            return Some(*m.get(&id).unwrap());
        }
        None
    }
    /// C#: BallConfigMgr.cs:25
    pub fn init() -> bool {
        BallConfigMgr::re_load()
    }
    /// C#: BallConfigMgr.cs:46 (private)
    pub fn load_from_database() -> NetDict<i32, &'static BallConfigInfo> {
        let mut list: NetDict<i32, &'static BallConfigInfo> = NetDict::new();
        // C#: ProduceBussiness.GetAllBallConfig() = [SP_Ball_Config_All]
        for r in super::read_proc(super::bussiness::CROSS_DB, "SP_Ball_Config_All") {
            let b = BallConfigInfo {
                common: r.i32("Common"),
                template_id: r.i32("TemplateID"),
                common_add_wound: r.i32("CommonAddWound"),
                common_multi_ball: r.i32("CommonMultiBall"),
                special: r.i32("Special"),
            };
            if !list.contains_key(&b.template_id) {
                let id = b.template_id;
                list.try_add(id, super::leak(b));
            }
        }
        list
    }
    /// C#: BallConfigMgr.cs:64
    pub fn re_load() -> bool {
        let r = crate::try_catch(|| {
            let dictionary = BallConfigMgr::load_from_database();
            if dictionary.len() > 0 {
                BALL_CONFIG_MGR.set(dictionary);
                return true;
            }
            false
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("Ball Mgr init error");
                false
            }
        }
    }
}
