//! C#: Game.Logic/BallMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: BallMgr.cs:14 (static fields dictionary_0 / dictionary_1)
pub struct BallMgrData {
    /// C#: 16 dictionary_0: ball id -> BallInfo
    pub balls: NetDict<i32, &'static BallInfo>,
    /// C#: 18 dictionary_1: ball id -> crater shape (`Tile`)
    pub tiles: NetDict<i32, &'static Tile>,
}

pub static BALL_MGR: MgrCell<BallMgrData> = MgrCell::new();

/// C#: BallMgr.cs:14 `static class BallMgr`
pub struct BallMgr;

impl BallMgr {
    /// C#: BallMgr.cs:27
    pub fn find_ball(id: i32) -> Option<&'static BallInfo> {
        todo!("C#: BallMgr.cs:27")
    }
    /// C#: BallMgr.cs:36
    pub fn find_tile(id: i32) -> Option<&'static Tile> {
        todo!("C#: BallMgr.cs:36")
    }
    /// C#: BallMgr.cs:45
    pub fn get_ball_type(ball_id: i32) -> BombType {
        todo!("C#: BallMgr.cs:45")
    }
    /// C#: BallMgr.cs:74
    pub fn init() -> bool {
        todo!("C#: BallMgr.cs:74")
    }
    /// C#: BallMgr.cs:79
    pub fn re_load() -> bool {
        todo!("C#: BallMgr.cs:79")
    }
    /// C#: BallMgr.cs:99 (private: ProduceBussiness.GetAllBall)
    pub fn load_balls() -> NetDict<i32, &'static BallInfo> {
        todo!("C#: BallMgr.cs:99")
    }
    /// C#: BallMgr.cs:115 (private: loads the crater bitmaps of each ball)
    pub fn load_tiles(list: &NetDict<i32, &'static BallInfo>) -> NetDict<i32, &'static Tile> {
        todo!("C#: BallMgr.cs:115")
    }
}
