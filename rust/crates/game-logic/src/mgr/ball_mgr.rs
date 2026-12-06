//! C#: Game.Logic/BallMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: BallMgr.cs:14 (static fields dictionary_0 / dictionary_1)
pub struct BallMgrData {
    /// C#: 16 dictionary_0: ball id -> BallInfo
    pub balls: NetDict<i32, &'static BallInfo>,
    /// C#: 18 dictionary_1: ball id -> crater shape (`Tile`)
    pub tiles: NetDict<i32, Option<&'static Tile>>,
}

pub static BALL_MGR: MgrCell<BallMgrData> = MgrCell::new();

/// C#: BallMgr.cs:14 `static class BallMgr`
pub struct BallMgr;

impl BallMgr {
    /// C#: BallMgr.cs:27
    pub fn find_ball(id: i32) -> Option<&'static BallInfo> {
        let m = BALL_MGR.get();
        if m.balls.contains_key(&id) {
            return Some(*m.balls.get(&id).unwrap());
        }
        None
    }
    /// C#: BallMgr.cs:36
    pub fn find_tile(id: i32) -> Option<&'static Tile> {
        let m = BALL_MGR.get();
        if m.tiles.contains_key(&id) {
            return *m.tiles.get(&id).unwrap();
        }
        None
    }
    /// C#: BallMgr.cs:45
    pub fn get_ball_type(ball_id: i32) -> BombType {
        match ball_id {
            1 | 56 | 99 => BombType::FORZEN,
            3 => BombType::FLY,
            5 | 59 | 64 | 97 | 98 | 120 | 10009 => BombType::CURE,
            110 | 117 => BombType::WORLDCUP,
            128 | 129 => BombType::CATCHINSECT,
            _ => BombType::Normal,
        }
    }
    /// C#: BallMgr.cs:74
    pub fn init() -> bool {
        BallMgr::re_load()
    }
    /// C#: BallMgr.cs:79
    pub fn re_load() -> bool {
        // C#: try { .. } catch (Exception) { log } return false;
        let r = crate::try_catch(|| {
            let dictionary = BallMgr::load_balls();
            let dictionary2 = BallMgr::load_tiles(&dictionary);
            if dictionary.len() > 0 && dictionary2.len() > 0 {
                BALL_MGR.set(BallMgrData { balls: dictionary, tiles: dictionary2 });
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
    /// C#: BallMgr.cs:99 (private: ProduceBussiness.GetAllBall)
    pub fn load_balls() -> NetDict<i32, &'static BallInfo> {
        let mut dictionary: NetDict<i32, &'static BallInfo> = NetDict::new();
        // C#: ProduceBussiness.GetAllBall() = SP_Ball_All
        for r in super::read_proc(super::bussiness::CROSS_DB, "SP_Ball_All") {
            let ball_info = BallInfo {
                amount: r.i32("Amount"),
                id: r.i32("ID"),
                name: r.str("Name"),
                crater: r.str("Crater"),
                power: r.f64("Power"),
                radii: r.i32("Radii"),
                attack_response: r.i32("AttackResponse"),
                bomb_partical: r.str("BombPartical"),
                flying_partical: r.str("FlyingPartical"),
                is_spin: r.bool("IsSpin"),
                mass: r.i32("Mass"),
                spin_v: r.i32("SpinV"),
                spin_va: r.f64("SpinVA"),
                wind: r.i32("Wind"),
                drag_index: r.i32("DragIndex"),
                weight: r.i32("Weight"),
                shake: r.bool("Shake"),
                delay: r.i32("Delay"),
                shoot_sound: r.str("ShootSound"),
                bomb_sound: r.str("BombSound"),
                action_type: r.i32("ActionType"),
                has_tunnel: r.bool("HasTunnel"),
            };
            if !dictionary.contains_key(&ball_info.id) {
                let id = ball_info.id;
                dictionary.try_add(id, super::leak(ball_info));
            }
        }
        dictionary
    }
    /// C#: BallMgr.cs:115 (private: loads the crater bitmaps of each ball)
    pub fn load_tiles(list: &NetDict<i32, &'static BallInfo>) -> NetDict<i32, Option<&'static Tile>> {
        let mut dictionary: NetDict<i32, Option<&'static Tile>> = NetDict::new();
        for (_, current) in list.iter() {
            if current.has_tunnel {
                // C#: Path.Combine("bomb", $"{ID}.bomb"), relative to the process cwd
                let text = format!("bomb/{}.bomb", current.id);
                let mut tile: Option<&'static Tile> = None;
                if std::path::Path::new(&text).is_file() {
                    // C#: `new Tile(text, false)` throws on a short file: caught by ReLoad.
                    let t = Tile::from_file(&text, false).unwrap_or_else(|e| panic!("{text}: {e}"));
                    tile = Some(super::leak(t));
                }
                if !dictionary.try_add(current.id, tile) {
                    panic!("ArgumentException: duplicate key {}", current.id);
                }
                if tile.is_none() && current.id != 1 && current.id != 2 && current.id != 3 {
                    tracing::error!("can't find bomb file:{text}");
                }
            }
        }
        dictionary
    }
}
