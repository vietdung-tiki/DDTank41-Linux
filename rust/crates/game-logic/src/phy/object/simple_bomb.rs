//! C#: Game.Logic/Phy/Object/SimpleBomb.cs (`SimpleBomb : BombObject`).

use crate::prelude::*;

/// C#: Phy/Object/SimpleBomb.cs:13
pub struct SimpleBomb {
    pub me: Weak<SimpleBomb>,
    pub bo: BombObjectData,
    /// C#: 15 digMap
    pub dig_map: Cell<bool>,
    /// C#: 17 m_actions
    pub actions: RefCell<Vec<BombAction>>,
    /// C#: 19 m_bombed
    pub bombed: Cell<bool>,
    /// C#: 21 m_controled
    pub controled: Cell<bool>,
    /// C#: 23 m_game (back reference)
    pub game: Weak<BaseGame>,
    /// C#: 25 m_info
    pub info: &'static BallInfo,
    /// C#: 27 m_lifeTime
    pub life_time: Cell<f32>,
    /// C#: 29 m_owner (strong: the bomb is short-lived and C# keeps the owner alive)
    pub owner: Rc<dyn LivingObj>,
    /// C#: 31 m_petActions
    pub pet_actions: RefCell<Vec<BombAction>>,
    /// C#: 33 m_petRadius
    pub pet_radius: Cell<i32>,
    /// C#: 35 m_power
    pub power: Cell<f64>,
    /// C#: 37 m_radius
    pub radius: Cell<i32>,
    /// C#: 39 m_shape (may be null)
    pub shape: Option<&'static Tile>,
    /// C#: 41 m_type
    pub type_: Cell<BombType>,
    /// C#: 43 m_angle
    pub angle: Cell<i32>,
}

impl std::ops::Deref for SimpleBomb {
    type Target = BombObjectData;
    fn deref(&self) -> &BombObjectData {
        &self.bo
    }
}

impl SimpleBomb {
    /// C#: Phy/Object/SimpleBomb.cs:57
    pub fn new(id: i32, type_: BombType, owner: &Rc<dyn LivingObj>, game: &Rc<BaseGame>, info: &'static BallInfo, shape: Option<&'static Tile>, controled: bool, angle: i32) -> Rc<SimpleBomb> {
        todo!("C#: Phy/Object/SimpleBomb.cs:57")
    }
    pub fn me(&self) -> Rc<SimpleBomb> {
        self.me.upgrade().expect("bomb alive")
    }
    pub fn game(&self) -> Rc<BaseGame> {
        self.game.upgrade().expect("game alive")
    }
    /// C#: Phy/Object/SimpleBomb.cs:45 property `Actions`
    pub fn actions(&self) -> std::cell::Ref<'_, Vec<BombAction>> {
        self.actions.borrow()
    }
    /// C#: Phy/Object/SimpleBomb.cs:47 property `BallInfo`
    pub fn ball_info(&self) -> &'static BallInfo {
        self.info
    }
    /// C#: Phy/Object/SimpleBomb.cs:49 property `DigMap`
    pub fn dig_map(&self) -> bool {
        self.dig_map.get()
    }
    /// C#: Phy/Object/SimpleBomb.cs:51 property `LifeTime`
    pub fn life_time(&self) -> f32 {
        self.life_time.get()
    }
    /// C#: Phy/Object/SimpleBomb.cs:53 property `Owner`
    pub fn owner(&self) -> Rc<dyn LivingObj> {
        self.owner.clone()
    }
    /// C#: Phy/Object/SimpleBomb.cs:55 property `PetActions`
    pub fn pet_actions(&self) -> std::cell::Ref<'_, Vec<BombAction>> {
        self.pet_actions.borrow()
    }
    /// C#: Phy/Object/SimpleBomb.cs:82
    pub fn bomb(&self) {
        todo!("C#: Phy/Object/SimpleBomb.cs:82")
    }
    /// C#: Phy/Object/SimpleBomb.cs:89 (private)
    pub fn bomb_imp(&self) {
        todo!("C#: Phy/Object/SimpleBomb.cs:89")
    }
    /// C#: Phy/Object/SimpleBomb.cs:439 (protected)
    pub fn make_pet_damage(&self, target: &Rc<dyn LivingObj>, p: Point) -> i32 {
        todo!("C#: Phy/Object/SimpleBomb.cs:439")
    }
    /// C#: Phy/Object/SimpleBomb.cs:469 (protected)
    pub fn take_damage_frozen(&self, target: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Phy/Object/SimpleBomb.cs:469")
    }
    /// C#: Phy/Object/SimpleBomb.cs:479 (protected)
    pub fn make_damage(&self, target: &Rc<dyn LivingObj>) -> i32 {
        todo!("C#: Phy/Object/SimpleBomb.cs:479")
    }
}

impl PhysObj for SimpleBomb {
    fn phys(&self) -> &PhysicsData {
        &self.bo.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_bomb_object(&self) -> Option<Rc<dyn BombObj>> {
        Some(self.me())
    }
    fn as_simple_bomb(&self) -> Option<Rc<SimpleBomb>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        physics::base_collided_by_object(self, phy)
    }
    fn die(&self) {
        physics::base_die(self)
    }
    fn dispose(&self) {
        physics::base_dispose(self)
    }
    fn get_collide_point(&self) -> Point {
        physics::base_get_collide_point(self)
    }
    fn prepare_new_turn(&self) {
        physics::base_prepare_new_turn(self)
    }
    fn set_map(&self, map: Option<&Rc<Map>>) {
        bomb_object::base_set_map(self, map)
    }
    fn set_xy(&self, x: i32, y: i32) {
        bomb_object::base_set_xy(self, x, y)
    }
    /// C#: Phy/Object/SimpleBomb.cs:551 (override)
    fn start_moving(&self) {
        todo!("C#: Phy/Object/SimpleBomb.cs:551")
    }
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}

impl BombObj for SimpleBomb {
    fn bomb_obj(&self) -> &BombObjectData {
        &self.bo
    }
    fn me_bomb(&self) -> Rc<dyn BombObj> {
        self.me()
    }
    /// C#: Phy/Object/SimpleBomb.cs:418 (protected override)
    fn collide_ground(&self) {
        todo!("C#: Phy/Object/SimpleBomb.cs:418")
    }
    /// C#: Phy/Object/SimpleBomb.cs:424 (protected override)
    fn collide_objects(&self, list: &[Rc<dyn PhysObj>]) {
        todo!("C#: Phy/Object/SimpleBomb.cs:424")
    }
    /// C#: Phy/Object/SimpleBomb.cs:433 (protected override)
    fn flyout_map(&self) {
        todo!("C#: Phy/Object/SimpleBomb.cs:433")
    }
}
