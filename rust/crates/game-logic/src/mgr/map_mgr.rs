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
        use chrono::Datelike;
        // C#: Convert.ToInt32(DateTime.Now.DayOfWeek): Sunday = 0
        let num = clock::now().weekday().num_days_from_sunday() as i32;
        if num != 0 {
            return num;
        }
        7
    }
    /// C#: MapMgr.cs:42
    pub fn clone_map(index: i32) -> Option<Rc<Map>> {
        let m = MAP_MGR.get();
        if m.map_infos.contains_key(&index) {
            let t = m.map_infos.get(&index).unwrap();
            // C#: Map.Clone(): new Map(info, layer1?.Clone(), layer2?.Clone())
            return Some(Map::new(t.info, t.layer1.clone(), t.layer2.clone()));
        }
        None
    }
    /// C#: MapMgr.cs:51
    pub fn find_map_info(index: i32) -> Option<&'static MapInfo> {
        let m = MAP_MGR.get();
        if m.map_infos.contains_key(&index) {
            return Some(m.map_infos.get(&index).unwrap().info);
        }
        None
    }
    /// C#: MapMgr.cs:60
    pub fn get_map_index(index: i32, type_: u8, server_id: i32) -> i32 {
        let m = MAP_MGR.get();
        let mut index = index;
        if index != 0 && !m.maps.contains_key(&index) {
            index = 0;
        }
        if index != 0 {
            return index;
        }
        let mut list: Vec<i32> = Vec::new();
        let server = m.server_map.get(&server_id).expect("KeyNotFoundException: _serverMap[serverId]");
        for &num in server {
            let info = MapMgr::find_map_info(num).expect("null: FindMapInfo(num)");
            if (type_ & info.type_) != 0 {
                list.push(num);
            }
        }
        if list.is_empty() {
            let max_value = server.len() as i32;
            // C#: ThreadSafeRandom.Next(max)
            return server[rnd::next_max(max_value) as usize];
        }
        let count = list.len() as i32;
        list[rnd::next_max(count) as usize]
    }
    /// C#: MapMgr.cs:88
    pub fn get_map_random_pos(index: i32) -> Option<&'static MapPoint> {
        let m = MAP_MGR.get();
        let mut point = MapPoint::default();
        let mut index = index;
        if index != 0 && !m.maps.contains_key(&index) {
            index = 0;
        }
        let point2: &'static MapPoint;
        if index == 0 {
            let num_array: Vec<i32> = m.maps.keys().copied().collect();
            point2 = *m.maps.get(&num_array[rnd::next_max(num_array.len() as i32) as usize]).unwrap();
        } else {
            point2 = *m.maps.get(&index).unwrap();
        }
        if rnd::next_max(2) == 1 {
            point.pos_x.extend_from_slice(&point2.pos_x);
            point.pos_x1.extend_from_slice(&point2.pos_x1);
            return Some(super::leak(point));
        }
        point.pos_x.extend_from_slice(&point2.pos_x1);
        point.pos_x1.extend_from_slice(&point2.pos_x);
        // C# returns a fresh MapPoint per call; leaked here to fit `&'static MapPoint`.
        Some(super::leak(point))
    }
    /// C#: MapMgr.cs:116
    pub fn get_pve_map_random_pos(index: i32) -> Option<&'static MapPoint> {
        let m = MAP_MGR.get();
        let mut map_point = MapPoint::default();
        let mut index = index;
        if index != 0 && !m.maps.contains_key(&index) {
            index = 0;
        }
        let point2: &'static MapPoint;
        if index == 0 {
            let num_array: Vec<i32> = m.maps.keys().copied().collect();
            point2 = *m.maps.get(&num_array[rnd::next_max(num_array.len() as i32) as usize]).unwrap();
        } else {
            point2 = *m.maps.get(&index).unwrap();
        }
        map_point.pos_x.extend_from_slice(&point2.pos_x);
        map_point.pos_x1.extend_from_slice(&point2.pos_x1);
        Some(super::leak(map_point))
    }
    /// C#: MapMgr.cs:138
    pub fn init() -> bool {
        // C#: _maps / _mapInfos are assigned before LoadMap fills them, so a failed load still
        // installs what was read; _serverMap keeps its previous value.
        let r = crate::try_catch(|| {
            let mut maps = NetDict::new();
            let mut map_infos = NetDict::new();
            let ok = MapMgr::load_map(&mut maps, &mut map_infos);
            let old_server = MAP_MGR.try_get().map(|m| m.server_map.clone()).unwrap_or_default();
            if !ok {
                MAP_MGR.set(MapMgrData { map_infos, maps, server_map: old_server });
                return false;
            }
            let mut server_map = NetDict::new();
            let ok = MapMgr::init_server_map(&mut server_map);
            MAP_MGR.set(MapMgrData { map_infos, maps, server_map });
            ok
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("MapMgr init error");
                false
            }
        }
    }
    /// C#: MapMgr.cs:167
    pub fn init_server_map(servermap: &mut NetDict<i32, Vec<i32>>) -> bool {
        // C#: MapBussiness.GetAllServerMap() = SP_Maps_Server_All
        let all_server_map: Vec<ServerMapInfo> = super::read_proc(super::bussiness::CROSS_DB, "SP_Maps_Server_All")
            .iter()
            .map(|r| ServerMapInfo { server_id: r.i32("ServerID"), open_map: r.str("OpenMap"), is_special: r.i32("IsSpecial") })
            .collect();
        for info in &all_server_map {
            if servermap.contains_key(&info.server_id) {
                continue;
            }
            let mut list: Vec<i32> = Vec::new();
            for s in info.open_map.split(',') {
                if !s.is_empty() {
                    if let Some(result) = net_try_parse_i32(s) {
                        list.push(result);
                    }
                }
            }
            servermap.try_add(info.server_id, list);
        }
        true
    }
    /// C#: MapMgr.cs:202
    pub fn load_map(maps: &mut NetDict<i32, &'static MapPoint>, map_infos: &mut NetDict<i32, MapTemplate>) -> bool {
        let r = crate::try_catch(|| {
            // C#: MapBussiness.GetAllMap() = SP_Maps_All
            let all_map: Vec<MapInfo> = super::read_proc(super::bussiness::CROSS_DB, "SP_Maps_All")
                .iter()
                .map(|r| MapInfo {
                    back_music: r.str("BackMusic"),
                    back_pic: r.str("BackPic"),
                    backround_height: r.i32("BackroundHeight"),
                    backround_widht: r.i32("BackroundWidht"),
                    dead_height: r.i32("DeadHeight"),
                    dead_pic: r.str("DeadPic"),
                    dead_width: r.i32("DeadWidth"),
                    description: r.str("Description"),
                    drag_index: r.i32("DragIndex"),
                    foreground_height: r.i32("ForegroundHeight"),
                    foreground_width: r.i32("ForegroundWidth"),
                    fore_pic: r.str("ForePic"),
                    id: r.i32("ID"),
                    name: r.str("Name"),
                    pic: r.str("Pic"),
                    remark: r.str("Remark"),
                    weight: r.i32("Weight"),
                    pos_x: r.str("PosX"),
                    pos_x1: r.str("PosX1"),
                    type_: r.i32("Type") as u8,
                })
                .collect();
            for info in all_map {
                if info.pos_x.is_empty() {
                    continue;
                }
                let info: &'static MapInfo = super::leak(info);
                if !maps.contains_key(&info.id) {
                    let mut point = MapPoint::default();
                    for s in info.pos_x.split('|') {
                        if !s.trim().is_empty() {
                            let a: Vec<&str> = s.split(',').collect();
                            point.pos_x.push(Point::new(net_parse_i32(a[0]), net_parse_i32(a[1])));
                        }
                    }
                    for s in info.pos_x1.split('|') {
                        if !s.trim().is_empty() {
                            let a: Vec<&str> = s.split(',').collect();
                            point.pos_x1.push(Point::new(net_parse_i32(a[0]), net_parse_i32(a[1])));
                        }
                    }
                    maps.try_add(info.id, super::leak(point));
                }
                if !map_infos.contains_key(&info.id) {
                    let mut tile: Option<Tile> = None;
                    let path = format!("map/{}/fore.map", info.id);
                    if std::path::Path::new(&path).is_file() {
                        tile = Some(Tile::from_file(&path, true).unwrap_or_else(|e| panic!("{path}: {e}")));
                    }
                    let mut tile2: Option<Tile> = None;
                    let path = format!("map/{}/dead.map", info.id);
                    if std::path::Path::new(&path).is_file() {
                        tile2 = Some(Tile::from_file(&path, false).unwrap_or_else(|e| panic!("{path}: {e}")));
                    }
                    if tile.is_some() || tile2.is_some() {
                        map_infos.try_add(info.id, MapTemplate { info, layer1: tile, layer2: tile2 });
                    } else {
                        tracing::error!("Map's file{} is not exist!", info.id);
                    }
                }
            }
            if maps.len() == 0 || map_infos.len() == 0 {
                tracing::error!("maps:{},mapInfos:{}", maps.len(), map_infos.len());
                return false;
            }
            true
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("MapMgr: load error");
                false
            }
        }
    }
    /// C#: MapMgr.cs:285
    pub fn re_load_map() -> bool {
        let r = crate::try_catch(|| {
            let mut maps = NetDict::new();
            let mut map_infos = NetDict::new();
            if MapMgr::load_map(&mut maps, &mut map_infos) {
                // C#: m_lock is null before Init -> NullReferenceException, caught below.
                let server_map = MAP_MGR.get().server_map.clone();
                MAP_MGR.set(MapMgrData { map_infos, maps, server_map });
                return true;
            }
            false
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("ReLoadMap error");
                false
            }
        }
    }
    /// C#: MapMgr.cs:319
    pub fn re_load_map_server() -> bool {
        let r = crate::try_catch(|| {
            let mut servermap = NetDict::new();
            if MapMgr::init_server_map(&mut servermap) {
                let cur = MAP_MGR.get();
                MAP_MGR.set(MapMgrData { map_infos: cur.map_infos.clone(), maps: cur.maps.clone(), server_map: servermap });
                return true;
            }
            false
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("ReLoadMapWeek error");
                false
            }
        }
    }
}

/// .NET `int.Parse(s)` (invariant): surrounding whitespace and a sign allowed; anything else
/// throws FormatException / OverflowException.
fn net_parse_i32(s: &str) -> i32 {
    net_try_parse_i32(s).unwrap_or_else(|| panic!("FormatException: int.Parse({s:?})"))
}

/// .NET `int.TryParse(s, out r)`.
fn net_try_parse_i32(s: &str) -> Option<i32> {
    let t = s.trim_matches(|c: char| c.is_whitespace());
    t.parse::<i32>().ok()
}
