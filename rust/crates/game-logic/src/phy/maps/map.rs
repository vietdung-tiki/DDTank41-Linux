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
        todo!("C#: Phy/Maps/Map.cs:66")
    }
    /// C#: Phy/Maps/Map.cs:78
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        todo!("C#: Phy/Maps/Map.cs:78")
    }
    /// C#: Phy/Maps/Map.cs:91
    pub fn is_rectangle_empty(&self, rect: Rectangle) -> bool {
        todo!("C#: Phy/Maps/Map.cs:91")
    }
    /// C#: Phy/Maps/Map.cs:104 `FindYLineNotEmptyPointDown(int x, int y, int h)`
    pub fn find_y_line_not_empty_point_down_h(&self, x: i32, y: i32, h: i32) -> Point {
        todo!("C#: Phy/Maps/Map.cs:104")
    }
    /// C#: Phy/Maps/Map.cs:127 `FindYLineNotEmptyPointDown(int x, int y)`
    pub fn find_y_line_not_empty_point_down(&self, x: i32, y: i32) -> Point {
        todo!("C#: Phy/Maps/Map.cs:127")
    }
    /// C#: Phy/Maps/Map.cs:132
    pub fn find_y_line_not_empty_point_up(&self, x: i32, y: i32, h: i32) -> Point {
        todo!("C#: Phy/Maps/Map.cs:132")
    }
    /// C#: Phy/Maps/Map.cs:148
    pub fn find_next_walk_point(&self, x: i32, y: i32, direction: i32, step_x: i32, step_y: i32) -> Point {
        todo!("C#: Phy/Maps/Map.cs:148")
    }
    /// C#: Phy/Maps/Map.cs:167
    pub fn find_living(&self, fx: i32, tx: i32, except_livings: &[Rc<dyn LivingObj>]) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:167")
    }
    /// C#: Phy/Maps/Map.cs:203
    pub fn find_next_walk_point_down(&self, x: i32, y: i32, direction: i32, step_x: i32, step_y: i32) -> Point {
        todo!("C#: Phy/Maps/Map.cs:203")
    }
    /// C#: Phy/Maps/Map.cs:222
    pub fn find_random_player(&self, fx: i32, tx: i32, except_players: &[Rc<Player>]) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:222")
    }
    /// C#: Phy/Maps/Map.cs:250
    pub fn find_random_living(&self, fx: i32, tx: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:250")
    }
    /// C#: Phy/Maps/Map.cs:271 `canMove`
    pub fn can_move(&self, x: i32, y: i32) -> bool {
        todo!("C#: Phy/Maps/Map.cs:271")
    }
    /// C#: Phy/Maps/Map.cs:280
    pub fn is_out_map(&self, x: i32, y: i32) -> bool {
        todo!("C#: Phy/Maps/Map.cs:280")
    }
    /// C#: Phy/Maps/Map.cs:289
    pub fn add_physical(&self, phy: &Rc<dyn PhysObj>) {
        todo!("C#: Phy/Maps/Map.cs:289")
    }
    /// C#: Phy/Maps/Map.cs:298
    pub fn remove_physical(&self, phy: &Rc<dyn PhysObj>) {
        todo!("C#: Phy/Maps/Map.cs:298")
    }
    /// C#: Phy/Maps/Map.cs:307
    pub fn get_all_physical_safe(&self) -> Vec<Rc<dyn PhysObj>> {
        todo!("C#: Phy/Maps/Map.cs:307")
    }
    /// C#: Phy/Maps/Map.cs:320
    pub fn get_all_physical_obj_safe(&self) -> Vec<Rc<dyn PhysicalObject>> {
        todo!("C#: Phy/Maps/Map.cs:320")
    }
    /// C#: Phy/Maps/Map.cs:336 (`except` may be null)
    pub fn find_physical_objects(&self, rect: Rectangle, except: Option<&Rc<dyn PhysObj>>) -> Vec<Rc<dyn PhysObj>> {
        todo!("C#: Phy/Maps/Map.cs:336")
    }
    /// C#: Phy/Maps/Map.cs:359 `bool FindPlayers(Point p, int radius)`
    pub fn find_players(&self, p: Point, radius: i32) -> bool {
        todo!("C#: Phy/Maps/Map.cs:359")
    }
    /// C#: Phy/Maps/Map.cs:379 `List<Player> FindPlayers(int x, int y, int radius)`
    pub fn find_players_xy(&self, x: i32, y: i32, radius: i32) -> Vec<Rc<Player>> {
        todo!("C#: Phy/Maps/Map.cs:379")
    }
    /// C#: Phy/Maps/Map.cs:395
    pub fn find_livings(&self, x: i32, y: i32, radius: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:395")
    }
    /// C#: Phy/Maps/Map.cs:411 `FindPlayers(int fx, int tx, List<Player> exceptPlayers)`
    pub fn find_players_range(&self, fx: i32, tx: i32, except_players: &[Rc<Player>]) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:411")
    }
    /// C#: Phy/Maps/Map.cs:440 `FindPlayers(int fx, int tx, List<Player> exceptPlayers, int fy, int ty)`
    pub fn find_players_rect(&self, fx: i32, tx: i32, except_players: &[Rc<Player>], fy: i32, ty: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:440")
    }
    /// C#: Phy/Maps/Map.cs:480
    pub fn find_hit_by_hit_piont(&self, p: Point, radius: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:480")
    }
    /// C#: Phy/Maps/Map.cs:496
    pub fn find_nearest_enemy(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Option<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:496")
    }
    /// C#: Phy/Maps/Map.cs:517
    pub fn find_all_nearest_enemy(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:517")
    }
    /// C#: Phy/Maps/Map.cs:538
    pub fn find_all_nearest_same_team(&self, x: i32, y: i32, maxdistance: f64, except: &Rc<dyn LivingObj>) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:538")
    }
    /// C#: Phy/Maps/Map.cs:559
    pub fn get_all_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:559")
    }
    /// C#: Phy/Maps/Map.cs:575
    pub fn get_all_players(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: Phy/Maps/Map.cs:575")
    }
    /// C#: Phy/Maps/Map.cs:591
    pub fn dispose(&self) {
        todo!("C#: Phy/Maps/Map.cs:591")
    }
    /// C#: Phy/Maps/Map.cs:599 `Clone()` (new map, cloned layers, no objects)
    pub fn clone_map(&self) -> Rc<Map> {
        Map::new(self.info, self.layer1.borrow().clone(), self.layer2.borrow().clone())
    }
}
