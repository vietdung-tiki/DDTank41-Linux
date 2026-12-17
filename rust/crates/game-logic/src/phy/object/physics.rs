//! C#: Game.Logic/Phy/Object/Physics.cs (complete).
//!
//! `Physics` is the root of the object hierarchy. Its data is [`PhysicsData`] (embedded in every
//! object, reachable through `Deref`), its virtual methods are the [`PhysObj`] trait, and the C#
//! base bodies are the `base_*` free functions so that overrides can call `base.X()`.

use crate::prelude::*;

/// C#: Phy/Object/Physics.cs:7 (fields).
pub struct PhysicsData {
    /// C#: 9 m_id
    pub id: i32,
    /// C#: 11 m_isLiving
    pub is_living: Cell<bool>,
    /// C#: 13 m_isMoving
    pub is_moving: Cell<bool>,
    /// C#: 15 m_map (back reference: the game owns the map)
    pub map: RefCell<Option<Weak<Map>>>,
    /// C#: 17 m_rect
    pub rect: Cell<Rectangle>,
    /// C#: 19 m_rectBomb
    pub rect_bomb: Cell<Rectangle>,
    /// C#: 21 m_x
    pub x: Cell<i32>,
    /// C#: 23 m_y
    pub y: Cell<i32>,
    /// C#: 25 object_1 (Properties2)
    pub object_1: RefCell<Option<Rc<dyn Any>>>,
    /// C#: 27 object_2 (Properties3)
    pub object_2: RefCell<Option<Rc<dyn Any>>>,
    /// C#: 29 properties1
    pub properties1: Cell<i32>,
    /// C#: 31 m_ShootCount
    pub shoot_count: Cell<i32>,
    /// C#: 89 ActionMovie { get; set; }
    pub action_movie: RefCell<Option<String>>,
}

impl PhysicsData {
    /// C#: Physics.cs:107 `Physics(int id)`.
    pub fn new(id: i32) -> Self {
        PhysicsData {
            id,
            is_living: Cell::new(true),
            is_moving: Cell::new(false),
            map: RefCell::new(None),
            rect: Cell::new(Rectangle::new(-5, -5, 10, 10)),
            rect_bomb: Cell::new(Rectangle::new(0, 0, 0, 0)),
            x: Cell::new(0),
            y: Cell::new(0),
            object_1: RefCell::new(None),
            object_2: RefCell::new(None),
            properties1: Cell::new(0),
            shoot_count: Cell::new(0),
            action_movie: RefCell::new(None),
        }
    }

    /// `m_map` (None when not on a map).
    pub fn map(&self) -> Option<Rc<Map>> {
        self.map.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: 33 `Bound`
    pub fn bound(&self) -> Rectangle {
        self.rect.get()
    }
    /// C#: 35 `Bound1`
    pub fn bound1(&self) -> Rectangle {
        self.rect_bomb.get()
    }
    /// C#: 37 `Id`
    pub fn id(&self) -> i32 {
        self.id
    }
    /// C#: 39 `ShootCount` (hidden by `Player::shoot_count`, as `new` hides it in C#)
    pub fn shoot_count(&self) -> i32 {
        self.shoot_count.get()
    }
    pub fn set_shoot_count(&self, value: i32) {
        self.shoot_count.set(value)
    }
    /// C#: 51 `IsLiving`
    pub fn is_living(&self) -> bool {
        self.is_living.get()
    }
    pub fn set_is_living(&self, value: bool) {
        self.is_living.set(value)
    }
    /// C#: 63 `IsMoving`
    pub fn is_moving(&self) -> bool {
        self.is_moving.get()
    }
    /// C#: 65 `Properties1`
    pub fn properties1(&self) -> i32 {
        self.properties1.get()
    }
    pub fn set_properties1(&self, value: i32) {
        self.properties1.set(value)
    }
    /// C#: 77 `Properties2`
    pub fn properties2(&self) -> Option<Rc<dyn Any>> {
        self.object_1.borrow().clone()
    }
    pub fn set_properties2(&self, value: Option<Rc<dyn Any>>) {
        *self.object_1.borrow_mut() = value;
    }
    /// C#: 91 `Properties3`
    pub fn properties3(&self) -> Option<Rc<dyn Any>> {
        self.object_2.borrow().clone()
    }
    pub fn set_properties3(&self, value: Option<Rc<dyn Any>>) {
        *self.object_2.borrow_mut() = value;
    }
    /// C#: 133 `Distance(int x, int y)` (int products, then Math.Sqrt).
    pub fn distance(&self, x: i32, y: i32) -> f64 {
        let dx = self.x.get() - x;
        let dy = self.y.get() - y;
        ((dx * dx + dy * dy) as f64).sqrt()
    }
    /// C#: 160 `SetRect`
    pub fn set_rect(&self, x: i32, y: i32, width: i32, height: i32) {
        self.rect.set(Rectangle::new(x, y, width, height));
    }
    /// C#: 168 `SetRectBomb`
    pub fn set_rect_bomb(&self, x: i32, y: i32, width: i32, height: i32) {
        self.rect_bomb.set(Rectangle::new(x, y, width, height));
    }
}

/// C#: Physics.cs:143 `static int PointToLine(...)`.
pub fn point_to_line(x1: i32, y1: i32, x2: i32, y2: i32, px: i32, py: i32) -> i32 {
    let num = y1 - y2;
    let num2 = x2 - x1;
    let num3 = x1 * y2 - x2 * y1;
    crate::cast::to_i32(((num * px + num2 * py + num3).wrapping_abs()) as f64 / ((num * num + num2 * num2) as f64).sqrt())
}

/// `Rc<dyn PhysObj>` compared by identity (C# reference equality), for `HashSet<Physics>` etc.
#[derive(Clone)]
pub struct PhysRef(pub Rc<dyn PhysObj>);

impl PartialEq for PhysRef {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::addr_eq(Rc::as_ptr(&self.0), Rc::as_ptr(&other.0))
    }
}

/// The virtual methods of `Physics` plus the `is`/`as` casts. Implemented by every concrete object
/// (Player, SimpleBomb, GameBox). Every implementation lists every method explicitly: either its
/// own override or a call to the nearest base (`physics::base_x`, `living::base_x`, ...).
pub trait PhysObj: Any {
    fn phys(&self) -> &PhysicsData;
    /// `this` as `Physics`.
    fn me_phys(&self) -> Rc<dyn PhysObj>;

    // ---- `is` / `as` casts (C# `x is Player`, `x as Living`, ...)
    fn as_living(&self) -> Option<Rc<dyn LivingObj>> {
        None
    }
    fn as_turned_living(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        None
    }
    fn as_player(&self) -> Option<Rc<Player>> {
        None
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        None
    }
    fn as_box(&self) -> Option<Rc<GameBox>> {
        None
    }
    fn as_bomb_object(&self) -> Option<Rc<dyn BombObj>> {
        None
    }
    fn as_simple_bomb(&self) -> Option<Rc<SimpleBomb>> {
        None
    }
    // PVE types (6b-2). `x is SimpleBoss` is also true for a SimpleWingBoss (a SimpleBoss with
    // `wing == true`, see simple_wing_boss.rs).
    fn as_simple_npc(&self) -> Option<Rc<SimpleNpc>> {
        None
    }
    fn as_simple_boss(&self) -> Option<Rc<SimpleBoss>> {
        None
    }
    fn as_simple_wing_boss(&self) -> Option<Rc<SimpleBoss>> {
        None
    }
    fn as_layer(&self) -> Option<Rc<Layer>> {
        None
    }
    fn as_layer_top(&self) -> Option<Rc<LayerTop>> {
        None
    }
    fn as_ball(&self) -> Option<Rc<Ball>> {
        None
    }
    fn as_board(&self) -> Option<Rc<Board>> {
        None
    }
    fn as_transmission_gate(&self) -> Option<Rc<TransmissionGate>> {
        None
    }

    // ---- virtual members
    /// C#: Physics.cs:103 `virtual int X`
    fn x(&self) -> i32;
    /// C#: Physics.cs:105 `virtual int Y`
    fn y(&self) -> i32;
    /// C#: Physics.cs:115
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>);
    /// C#: Physics.cs:119
    fn die(&self);
    /// C#: Physics.cs:125
    fn dispose(&self);
    /// C#: Physics.cs:138
    fn get_collide_point(&self) -> Point;
    /// C#: Physics.cs:151
    fn prepare_new_turn(&self);
    /// C#: Physics.cs:155 (`SetMap(null)` = None)
    fn set_map(&self, map: Option<&Rc<Map>>);
    /// C#: Physics.cs:181
    fn set_xy(&self, x: i32, y: i32);
    /// C#: Physics.cs:187
    fn start_moving(&self);
    /// C#: Physics.cs:195
    fn stop_moving(&self);

    // ---- non-virtual
    /// C#: Physics.cs:176 `SetXY(Point p)`
    fn set_xy_point(&self, p: Point) {
        self.set_xy(p.x, p.y);
    }
}

/// C#: Physics.cs:103
pub fn base_x<T: PhysObj + ?Sized>(this: &T) -> i32 {
    this.phys().x.get()
}
/// C#: Physics.cs:105
pub fn base_y<T: PhysObj + ?Sized>(this: &T) -> i32 {
    this.phys().y.get()
}
/// C#: Physics.cs:115
pub fn base_collided_by_object<T: PhysObj + ?Sized>(_this: &T, _phy: &Rc<dyn PhysObj>) {}
/// C#: Physics.cs:119
pub fn base_die<T: PhysObj + ?Sized>(this: &T) {
    this.stop_moving();
    this.phys().is_living.set(false);
}
/// C#: Physics.cs:125
pub fn base_dispose<T: PhysObj + ?Sized>(this: &T) {
    if let Some(map) = this.phys().map() {
        map.remove_physical(&this.me_phys());
    }
}
/// C#: Physics.cs:138
pub fn base_get_collide_point<T: PhysObj + ?Sized>(this: &T) -> Point {
    Point::new(this.x(), this.y())
}
/// C#: Physics.cs:151
pub fn base_prepare_new_turn<T: PhysObj + ?Sized>(_this: &T) {}
/// C#: Physics.cs:155
pub fn base_set_map<T: PhysObj + ?Sized>(this: &T, map: Option<&Rc<Map>>) {
    *this.phys().map.borrow_mut() = map.map(Rc::downgrade);
}
/// C#: Physics.cs:181
pub fn base_set_xy<T: PhysObj + ?Sized>(this: &T, x: i32, y: i32) {
    this.phys().x.set(x);
    this.phys().y.set(y);
}
/// C#: Physics.cs:187
pub fn base_start_moving<T: PhysObj + ?Sized>(this: &T) {
    if this.phys().map.borrow().is_some() {
        this.phys().is_moving.set(true);
    }
}
/// C#: Physics.cs:195
pub fn base_stop_moving<T: PhysObj + ?Sized>(this: &T) {
    this.phys().is_moving.set(false);
}
