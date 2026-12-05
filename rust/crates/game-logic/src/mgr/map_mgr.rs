//! C#: Game.Logic/MapMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// A loaded map: C# keeps a `Map` per id and `Clone()`s it for each game. `Map` is per-game
/// (`Rc`, not `Sync`), so the manager keeps the parts and `clone_map` builds a fresh `Rc<Map>`.
#[derive(Clone, Debug)]
pub struct MapTemplate {
    pub info: &'static MapInfo,
    pub layer1: Option<Tile>,
    pub layer2: Option<Tile>,
}

/// C#: MapMgr.cs:15 (static fields)
pub struct MapMgrData {
    /// C#: 17 m_mapInfos
    pub map_infos: NetDict<i32, MapTemplate>,
    /// C#: 19 m_maps (spawn points)
    pub maps: NetDict<i32, &'static MapPoint>,
    /// C#: 21 m_serverMap
    pub server_map: NetDict<i32, Vec<i32>>,
    // C#: m_lock (ReaderWriterLock) / random (ThreadSafeRandom): not needed / crate::rnd
}

pub static MAP_MGR: MgrCell<MapMgrData> = MgrCell::new();

/// C#: MapMgr.cs:15
pub struct MapMgr;

impl MapMgr {
    /// C#: MapMgr.cs:29 property `GetWeekDay`
    pub fn get_week_day() -> i32 {
        todo!("C#: MapMgr.cs:29")
    }
    /// C#: MapMgr.cs:42
    pub fn clone_map(index: i32) -> Option<Rc<Map>> {
        todo!("C#: MapMgr.cs:42")
    }
    /// C#: MapMgr.cs:51
    pub fn find_map_info(index: i32) -> Option<&'static MapInfo> {
        todo!("C#: MapMgr.cs:51")
    }
    /// C#: MapMgr.cs:60
    pub fn get_map_index(index: i32, type_: u8, server_id: i32) -> i32 {
        todo!("C#: MapMgr.cs:60")
    }
    /// C#: MapMgr.cs:88
    pub fn get_map_random_pos(index: i32) -> Option<&'static MapPoint> {
        todo!("C#: MapMgr.cs:88")
    }
    /// C#: MapMgr.cs:116
    pub fn get_pve_map_random_pos(index: i32) -> Option<&'static MapPoint> {
        todo!("C#: MapMgr.cs:116")
    }
    /// C#: MapMgr.cs:138
    pub fn init() -> bool {
        todo!("C#: MapMgr.cs:138")
    }
    /// C#: MapMgr.cs:167
    pub fn init_server_map(servermap: &mut NetDict<i32, Vec<i32>>) -> bool {
        todo!("C#: MapMgr.cs:167")
    }
    /// C#: MapMgr.cs:202
    pub fn load_map(maps: &mut NetDict<i32, &'static MapPoint>, map_infos: &mut NetDict<i32, MapTemplate>) -> bool {
        todo!("C#: MapMgr.cs:202")
    }
    /// C#: MapMgr.cs:285
    pub fn re_load_map() -> bool {
        todo!("C#: MapMgr.cs:285")
    }
    /// C#: MapMgr.cs:319
    pub fn re_load_map_server() -> bool {
        todo!("C#: MapMgr.cs:319")
    }
}
