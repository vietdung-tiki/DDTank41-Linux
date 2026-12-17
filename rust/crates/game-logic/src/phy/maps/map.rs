//! C#: Game.Logic/Phy/Maps/Map.cs
//!
//! The game owns its `Rc<Map>`; every physical object holds a `Weak<Map>` back reference. The map
//! keeps its objects in a `HashSet<Physics>`: [`NetSet`] of [`PhysRef`] (identity, insertion order).

use crate::prelude::*;

/// C#: Phy/Maps/Map.cs:9
pub struct Map {
    pub me: Weak<Map>,
    /// C#: 11 mapInfo_0
    pub info: &'static MapInfo,
    /// C#: 13 float_0 (`wind`)
    pub wind: Cell<f32>,
    /// C#: 15 hashSet_0
    pub objects: RefCell<NetSet<PhysRef>>,
    /// C#: 17 _layer1 (null = None)
    pub layer1: RefCell<Option<Tile>>,
    /// C#: 19 _layer2
    pub layer2: RefCell<Option<Tile>>,
    /// C#: 21 _bound
    pub bound: Cell<Rectangle>,
    // C#: 23 random_0: removed, draws use crate::rnd (FIGHTING_PLAN: one shared stream)
}

impl Map {
    /// C#: Phy/Maps/Map.cs:49 `Map(MapInfo info, Tile layer1, Tile layer2)`
    pub fn new(info: &'static MapInfo, layer1: Option<Tile>, layer2: Option<Tile>) -> Rc<Map> {
        let bound = match (&layer1, &layer2) {
            (Some(l1), _) => Rectangle::new(0, 0, l1.width, l1.height),
            (None, Some(l2)) => Rectangle::new(0, 0, l2.width, l2.height),
            (None, None) => panic!("NullReferenceException: Map without layers"),
        };
        Rc::new_cyclic(|me| Map {
            me: me.clone(),
            info,
            wind: Cell::new(0.0),
            objects: RefCell::new(NetSet::new()),
            layer1: RefCell::new(layer1),
            layer2: RefCell::new(layer2),
            bound: Cell::new(bound),
        })
    }
    /// Stands for the `null` map GameMgr.StartPVEGame passes to `new PVEGame(..., null, ...)`
    /// (Game.Server/Games/GameMgr.cs:147): `BaseGame.map` is not nullable here. The mission script's
    /// `SetMap` replaces it in PrepareNewSession, before anything reads the map; an empty info
    /// (id 0) and a 1x1 empty layer.
    pub fn null_map() -> Rc<Map> {
        static INFO: std::sync::OnceLock<MapInfo> = std::sync::OnceLock::new();
        Map::new(INFO.get_or_init(MapInfo::default), Some(Tile::new(vec![0; 1], 1, 1, true)), None)
    }
    pub fn me(&self) -> Rc<Map> {
        self.me.upgrade().expect("map alive")
    }
    /// C#: Phy/Maps/Map.cs:25 property `wind`
    pub fn wind(&self) -> f32 {
        self.wind.get()
    }
    pub fn set_wind(&self, value: f32) {
        self.wind.set(value)
    }
    /// C#: Phy/Maps/Map.cs:37 property `gravity`
    pub fn gravity(&self) -> f32 {
        self.info.weight as f32
    }
    /// C#: Phy/Maps/Map.cs:39 property `airResistance`
    pub fn air_resistance(&self) -> f32 {
        self.info.drag_index as f32
    }
    /// C#: Phy/Maps/Map.cs:41 property `Ground`
    pub fn ground(&self) -> std::cell::Ref<'_, Option<Tile>> {
        self.layer1.borrow()
    }
    /// C#: Phy/Maps/Map.cs:43 property `DeadTile`
    pub fn dead_tile(&self) -> std::cell::Ref<'_, Option<Tile>> {
        self.layer2.borrow()
    }
    /// C#: Phy/Maps/Map.cs:45 property `Info`
    pub fn info(&self) -> &'static MapInfo {
        self.info
    }
    /// C#: Phy/Maps/Map.cs:47 property `Bound`
    pub fn bound(&self) -> Rectangle {
        self.bound.get()
    }
    /// C#: Phy/Maps/Map.cs:66
    pub fn dig(&self, cx: i32, cy: i32, surface: Option<&Tile>, border: Option<&Tile>) {
        if let Some(l1) = self.layer1.borrow_mut().as_mut() {
            l1.dig(cx, cy, surface, border);
        }
        if let Some(l2) = self.layer2.borrow_mut().as_mut() {
            l2.dig(cx, cy, surface, border);
        }
    }
    /// C#: Phy/Maps/Map.cs:78
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        if let Some(l1) = self.layer1.borrow().as_ref() {
            if !l1.is_empty(x, y) {
                return false;
            }
        }
        if let Some(l2) = self.layer2.borrow().as_ref() {
            return l2.is_empty(x, y);
        }
        true
    }
    /// C#: Phy/Maps/Map.cs:91
    pub fn is_rectangle_empty(&self, rect: Rectangle) -> bool {
        if let Some(l1) = self.layer1.borrow().as_ref() {
            if !l1.is_rectangle_empty_quick(rect) {
                return false;
            }
        }
        if let Some(l2) = self.layer2.borrow().as_ref() {
            return l2.is_rectangle_empty_quick(rect);
        }
        true
    }
    /// C#: Phy/Maps/Map.cs:104 `FindYLineNotEmptyPointDown(int x, int y, int h)`
    pub fn find_y_line_not_empty_point_down_h(&self, x: i32, y: i32, h: i32) -> Point {
        let b = self.bound.get();
        let x = if x >= 0 { if x >= b.width { b.width - 1 } else { x } } else { 0 };
        let mut y = if y >= 0 { y } else { 0 };
        let h = if y + h >= b.height { b.height - y - 1 } else { h };
        let mut num = 0;
        loop {
            if num < h {
                if !self.is_empty(x - 1, y) || !self.is_empty(x + 1, y) {
                    break;
                }
                y += 1;
                num += 1;
                continue;
            }
            return Point::EMPTY;
        }
        Point::new(x, y)
    }
    /// C#: Phy/Maps/Map.cs:127 `FindYLineNotEmptyPointDown(int x, int y)`
    pub fn find_y_line_not_empty_point_down(&self, x: i32, y: i32) -> Point {
        self.find_y_line_not_empty_point_down_h(x, y, self.bound.get().height)
    }
    /// C#: Phy/Maps/Map.cs:132
    pub fn find_y_line_not_empty_point_up(&self, x: i32, y: i32, h: i32) -> Point {
        let b = self.bound.get();
        let x = if x >= 0 { if x >= b.width { b.width } else { x } } else { 0 };
        let mut y = if y >= 0 { y } else { 0 };
        let h = if y + h >= b.height { b.height - y } else { h };
        for _index in 0..h {
            if !self.is_empty(x - 1, y) || !self.is_empty(x + 1, y) {
                return Point::new(x, y);
            }
            y -= 1;
        }
        Point::EMPTY
    }
    /// C#: Phy/Maps/Map.cs:148
    pub fn find_next_walk_point(&self, x: i32, y: i32, direction: i32, step_x: i32, step_y: i32) -> Point {
        if direction != 1 && direction != -1 {
            return Point::EMPTY;
        }
        let x2 = x + direction * step_x;
        if x2 < 0 || x2 > self.bound.get().width {
            return Point::EMPTY;
        }
        let mut point = self.find_y_line_not_empty_point_down_h(x2, y - step_y - 1, self.bound.get().width);
        if point != Point::EMPTY && net_abs(point.y - y) > step_y {
            point = Point::EMPTY;
        }
        point
    }
    /// C#: Phy/Maps/Map.cs:167
    pub fn find_living(&self, fx: i32, tx: i32, except_livings: &[Rc<dyn LivingObj>]) -> Vec<Rc<dyn LivingObj>> {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for phy in self.snapshot() {
            let mut result = true;
            let living = match phy.as_living() {
                Some(l) => l,
                None => continue,
            };
            if !phy.phys().is_living() || phy.x() <= fx || phy.x() >= tx {
                continue;
            }
            if !except_livings.is_empty() {
                for l in except_livings {
                    if living.phys().id() == l.phys().id() {
                        result = false;
                        break;
                    }
                }
                if result {
                    list.push(living);
                }
            } else {
                list.push(living);
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:203
    pub fn find_next_walk_point_down(&self, x: i32, y: i32, direction: i32, step_x: i32, step_y: i32) -> Point {
        if direction != 1 && direction != -1 {
            return Point::EMPTY;
        }
        let x2 = x + direction * step_x;
        if x2 < 0 || x2 > self.bound.get().width {
            return Point::EMPTY;
        }
        let mut point = self.find_y_line_not_empty_point_down(x2, y - step_y - 1);
        if point != Point::EMPTY && net_abs(point.y - y) > step_y {
            point = Point::EMPTY;
        }
        point
    }
    /// C#: Phy/Maps/Map.cs:222
    pub fn find_random_player(&self, fx: i32, tx: i32, except_players: &[Rc<Player>]) -> Vec<Rc<dyn LivingObj>> {
        let mut living_list1: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            let player = match physics.as_player() {
                Some(p) => p,
                None => continue,
            };
            if !physics.phys().is_living() || physics.x() <= fx || physics.x() >= tx {
                continue;
            }
            for except_player in except_players {
                if same_game_player(&player.player_detail(), &except_player.player_detail()) {
                    living_list1.push(physics.as_living().unwrap());
                }
            }
        }
        let mut living_list2: Vec<Rc<dyn LivingObj>> = Vec::new();
        if !living_list1.is_empty() {
            // C#: random_0.Next(Count) (the map's own Random; one shared stream here)
            living_list2.push(living_list1[rnd::next_max(living_list1.len() as i32) as usize].clone());
        }
        living_list2
    }
    /// C#: Phy/Maps/Map.cs:250
    pub fn find_random_living(&self, fx: i32, tx: i32) -> Vec<Rc<dyn LivingObj>> {
        let mut living_list1: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            if (physics.as_simple_npc().is_some() || physics.as_simple_boss().is_some()) && physics.phys().is_living() && physics.x() > fx && physics.x() < tx {
                living_list1.push(physics.as_living().unwrap());
            }
        }
        let mut living_list2: Vec<Rc<dyn LivingObj>> = Vec::new();
        if !living_list1.is_empty() {
            // C#: random_0.Next(Count) (the map's own Random; one shared stream here)
            living_list2.push(living_list1[rnd::next_max(living_list1.len() as i32) as usize].clone());
        }
        living_list2
    }
    /// C#: Phy/Maps/Map.cs:271 `canMove`
    pub fn can_move(&self, x: i32, y: i32) -> bool {
        if self.is_empty(x, y) {
            return !self.is_out_map(x, y);
        }
        false
    }
    /// C#: Phy/Maps/Map.cs:280
    pub fn is_out_map(&self, x: i32, y: i32) -> bool {
        let b = self.bound.get();
        if x >= b.x && x <= b.width {
            return y > b.height;
        }
        true
    }
    /// C#: Phy/Maps/Map.cs:289
    pub fn add_physical(&self, phy: &Rc<dyn PhysObj>) {
        phy.set_map(Some(&self.me()));
        self.objects.borrow_mut().insert(PhysRef(phy.clone()));
    }
    /// C#: Phy/Maps/Map.cs:298
    pub fn remove_physical(&self, phy: &Rc<dyn PhysObj>) {
        phy.set_map(None);
        self.objects.borrow_mut().remove(&PhysRef(phy.clone()));
    }
    /// C#: Phy/Maps/Map.cs:307
    pub fn get_all_physical_safe(&self) -> Vec<Rc<dyn PhysObj>> {
        self.snapshot()
    }
    /// C#: Phy/Maps/Map.cs:320
    pub fn get_all_physical_obj_safe(&self) -> Vec<Rc<dyn PhysicalObject>> {
        let mut list: Vec<Rc<dyn PhysicalObject>> = Vec::new();
        for physics in self.snapshot() {
            if let Some(o) = physics.as_physical_obj() {
                list.push(o);
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:336 (`except` may be null)
    pub fn find_physical_objects(&self, rect: Rectangle, except: Option<&Rc<dyn PhysObj>>) -> Vec<Rc<dyn PhysObj>> {
        let mut list: Vec<Rc<dyn PhysObj>> = Vec::new();
        for physics in self.snapshot() {
            let is_except = match except {
                Some(e) => std::ptr::addr_eq(Rc::as_ptr(&physics), Rc::as_ptr(e)),
                None => false,
            };
            if physics.phys().is_living() && !is_except {
                let mut bound = physics.phys().bound();
                let mut bound2 = physics.phys().bound1();
                bound.offset(physics.x(), physics.y());
                bound2.offset(physics.x(), physics.y());
                if bound.intersects_with(rect) || bound2.intersects_with(rect) {
                    list.push(physics);
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:359 `bool FindPlayers(Point p, int radius)`
    pub fn find_players(&self, p: Point, radius: i32) -> bool {
        let mut num = 0;
        for item in self.snapshot() {
            if let Some(pl) = item.as_player() {
                if item.phys().is_living() && pl.bound_distance(p) < radius as f64 {
                    num += 1;
                }
            }
            if num >= 2 {
                return true;
            }
        }
        false
    }
    /// C#: Phy/Maps/Map.cs:379 `List<Player> FindPlayers(int x, int y, int radius)`
    pub fn find_players_xy(&self, x: i32, y: i32, radius: i32) -> Vec<Rc<Player>> {
        let mut list: Vec<Rc<Player>> = Vec::new();
        for physics in self.snapshot() {
            if let Some(pl) = physics.as_player() {
                if physics.phys().is_living() && physics.phys().distance(x, y) < radius as f64 {
                    list.push(pl);
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:395
    pub fn find_livings(&self, x: i32, y: i32, radius: i32) -> Vec<Rc<dyn LivingObj>> {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            if let Some(l) = physics.as_living() {
                if physics.phys().is_living() && physics.phys().distance(x, y) < radius as f64 {
                    list.push(l);
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:411 `FindPlayers(int fx, int tx, List<Player> exceptPlayers)`
    pub fn find_players_range(&self, fx: i32, tx: i32, except_players: Option<&[Rc<Player>]>) -> Vec<Rc<dyn LivingObj>> {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            let player = physics.as_player();
            let living = physics.as_living();
            if (player.is_none() && (living.is_none() || !living.as_ref().unwrap().living().config().is_helper.get()))
                || !physics.phys().is_living()
                || physics.x() <= fx
                || physics.x() >= tx
                || (player.is_some() && !player.as_ref().unwrap().is_active())
            {
                continue;
            }
            if let Some(except_players) = except_players {
                // C# quirk: a Player is added once per except player whose DefaultDelay differs;
                // a helper NPC is never added on this branch.
                for except_player in except_players {
                    if player.is_some() && physics.as_turned_living().unwrap().tl().default_delay.get() != except_player.tl.default_delay.get() {
                        list.push(living.clone().unwrap());
                    }
                }
            } else {
                list.push(living.clone().unwrap());
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:440 `FindPlayers(int fx, int tx, List<Player> exceptPlayers, int fy, int ty)`
    pub fn find_players_rect(&self, fx: i32, tx: i32, except_players: Option<&[Rc<Player>]>, fy: i32, ty: i32) -> Vec<Rc<dyn LivingObj>> {
        let mut livings: Vec<Rc<dyn LivingObj>> = Vec::new();
        for hash_set0 in self.snapshot() {
            let player = hash_set0.as_player();
            if fy != 0 || ty != 0 {
                if player.is_none() || !hash_set0.phys().is_living() || hash_set0.x() <= fx || hash_set0.x() >= tx || hash_set0.y() >= fy || hash_set0.y() <= ty {
                    continue;
                }
            } else if player.is_none() || !hash_set0.phys().is_living() || hash_set0.x() <= fx || hash_set0.x() >= tx {
                continue;
            }
            let player = player.unwrap();
            match except_players {
                None => livings.push(hash_set0.as_living().unwrap()),
                Some(except_players) => {
                    // C# quirk: added once per except player that is NOT this player.
                    for except_player in except_players {
                        if same_game_player(&player.player_detail(), &except_player.player_detail()) {
                            continue;
                        }
                        livings.push(hash_set0.as_living().unwrap());
                    }
                }
            }
        }
        livings
    }
    /// C#: Phy/Maps/Map.cs:480
    pub fn find_hit_by_hit_piont(&self, p: Point, radius: i32) -> Vec<Rc<dyn LivingObj>> {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            if let Some(l) = physics.as_living() {
                if physics.phys().is_living() && l.bound_distance(p) < radius as f64 {
                    list.push(l);
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:496
    pub fn find_nearest_enemy(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Option<Rc<dyn LivingObj>> {
        let mut maxdistance = maxdistance;
        let mut living: Option<Rc<dyn LivingObj>> = None;
        for physics in self.snapshot() {
            if let Some(l) = physics.as_living() {
                if !std::ptr::addr_eq(Rc::as_ptr(&physics), Rc::as_ptr(except)) && physics.phys().is_living() && l.living().team() != except.living().team() {
                    let num = physics.phys().distance(x, y);
                    if num < maxdistance {
                        living = Some(l);
                        maxdistance = num;
                    }
                }
            }
        }
        living
    }
    /// C#: Phy/Maps/Map.cs:517
    pub fn find_all_nearest_enemy(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Vec<Rc<dyn LivingObj>> {
        let mut maxdistance = maxdistance;
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for physics in self.snapshot() {
            if let Some(l) = physics.as_living() {
                if !std::ptr::addr_eq(Rc::as_ptr(&physics), Rc::as_ptr(except)) && physics.phys().is_living() && l.living().team() != except.living().team() {
                    let num = physics.phys().distance(x, y);
                    if num < maxdistance {
                        list.push(l);
                        maxdistance = num;
                    }
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:538
    pub fn find_all_nearest_same_team(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Vec<Rc<dyn LivingObj>> {
        let mut maxdistance = maxdistance;
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for item in self.snapshot() {
            if let Some(l) = item.as_living() {
                if !std::ptr::addr_eq(Rc::as_ptr(&item), Rc::as_ptr(except)) && item.phys().is_living() && l.living().team() == except.living().team() {
                    let num = item.phys().distance(x, y);
                    if num < maxdistance {
                        list.push(l);
                        maxdistance = num;
                    }
                }
            }
        }
        list
    }
    /// C#: Phy/Maps/Map.cs:559
    pub fn get_all_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        let mut livings: Vec<Rc<dyn LivingObj>> = Vec::new();
        for obj in self.snapshot() {
            if (obj.as_simple_npc().is_some() || obj.as_simple_boss().is_some()) && obj.phys().is_living() {
                livings.push(obj.as_living().unwrap());
            }
        }
        livings
    }
    /// C#: Phy/Maps/Map.cs:575
    pub fn get_all_players(&self) -> Vec<Rc<dyn LivingObj>> {
        let mut livings: Vec<Rc<dyn LivingObj>> = Vec::new();
        for obj in self.snapshot() {
            if let Some(item) = obj.as_player() {
                if item.phys().is_living() {
                    livings.push(item);
                }
            }
        }
        livings
    }
    /// C#: Phy/Maps/Map.cs:591
    pub fn dispose(&self) {
        // C# enumerates the HashSet itself: once an item's Dispose has removed it from the set,
        // the next MoveNext throws InvalidOperationException (collection modified).
        let items = self.snapshot();
        let count = self.objects.borrow().len();
        for item in items {
            if self.objects.borrow().len() != count {
                panic!("InvalidOperationException: Collection was modified");
            }
            item.dispose();
        }
        if self.objects.borrow().len() != count {
            panic!("InvalidOperationException: Collection was modified");
        }
    }
    /// The objects in `hashSet_0` enumeration order, copied so that no borrow is held while the
    /// caller runs object code (C# would throw if the set changed during its foreach anyway).
    fn snapshot(&self) -> Vec<Rc<dyn PhysObj>> {
        self.objects.borrow().iter().map(|r| r.0.clone()).collect()
    }
    /// C#: Phy/Maps/Map.cs:599 `Clone()` (new map, cloned layers, no objects)
    pub fn clone_map(&self) -> Rc<Map> {
        Map::new(self.info, self.layer1.borrow().clone(), self.layer2.borrow().clone())
    }
}

/// C# `IGamePlayer == IGamePlayer` (reference equality).
fn same_game_player(a: &Rc<dyn GamePlayer>, b: &Rc<dyn GamePlayer>) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

/// `Math.Abs(int)`: OverflowException for int.MinValue.
fn net_abs(v: i32) -> i32 {
    if v == i32::MIN {
        panic!("OverflowException: Math.Abs");
    }
    v.abs()
}
