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
        todo!("C#: BallConfigMgr.cs:17")
    }
    /// C#: BallConfigMgr.cs:25
    pub fn init() -> bool {
        todo!("C#: BallConfigMgr.cs:25")
    }
    /// C#: BallConfigMgr.cs:46 (private)
    pub fn load_from_database() -> NetDict<i32, &'static BallConfigInfo> {
        todo!("C#: BallConfigMgr.cs:46")
    }
    /// C#: BallConfigMgr.cs:64
    pub fn re_load() -> bool {
        todo!("C#: BallConfigMgr.cs:64")
    }
}
