//! C#: Game.Logic/Phy/Object/BombObject.cs
//!
//! `BombObject : Physics` (abstract-ish base of `SimpleBomb`). Data in [`BombObjectData`], virtuals
//! in the [`BombObj`] trait, base bodies as `base_*` free functions.

use crate::prelude::*;

/// C#: Phy/Object/BombObject.cs:8 (fields)
pub struct BombObjectData {
    pub phys: PhysicsData,
    /// C#: 10 m_airResitFactor
    pub air_resit_factor: Cell<f32>,
    /// C#: 12 m_arf
    pub arf: Cell<f32>,
    /// C#: 14 m_gf
    pub gf: Cell<f32>,
    /// C#: 16 m_gravityFactor
    pub gravity_factor: Cell<f32>,
    /// C#: 18 m_mass
    pub mass: Cell<f32>,
    /// C#: 20 m_vx
    pub vx: Cell<EulerVector>,
    /// C#: 22 m_vy
    pub vy: Cell<EulerVector>,
    /// C#: 24 m_wf
    pub wf: Cell<f32>,
    /// C#: 26 m_windFactor
    pub wind_factor: Cell<f32>,
}

impl std::ops::Deref for BombObjectData {
    type Target = PhysicsData;
    fn deref(&self) -> &PhysicsData {
        &self.phys
    }
}

impl BombObjectData {
    /// C#: Phy/Object/BombObject.cs:38
    pub fn new(id: i32, mass: f32, gravity_factor: f32, wind_factor: f32, air_resit_factor: f32) -> Self {
        let phys = PhysicsData::new(id);
        phys.rect.set(Rectangle::new(-3, -3, 6, 6));
        BombObjectData {
            phys,
            air_resit_factor: Cell::new(air_resit_factor),
            arf: Cell::new(0.0),
            gf: Cell::new(0.0),
            gravity_factor: Cell::new(gravity_factor),
            mass: Cell::new(mass),
            vx: Cell::new(EulerVector::new(0, 0, 0.0)),
            vy: Cell::new(EulerVector::new(0, 0, 0.0)),
            wf: Cell::new(0.0),
            wind_factor: Cell::new(wind_factor),
        }
    }
    /// C#: Phy/Object/BombObject.cs:28 property `Arf`
    pub fn arf(&self) -> f32 {
        self.arf.get()
    }
    /// C#: Phy/Object/BombObject.cs:30 property `Gf`
    pub fn gf(&self) -> f32 {
        self.gf.get()
    }
    /// C#: Phy/Object/BombObject.cs:32 property `vX`
    pub fn v_x(&self) -> f32 {
        self.vx.get().x1
    }
    /// C#: Phy/Object/BombObject.cs:34 property `vY`
    pub fn v_y(&self) -> f32 {
        self.vy.get().x1
    }
    /// C#: Phy/Object/BombObject.cs:36 property `Wf`
    pub fn wf(&self) -> f32 {
        self.wf.get()
    }
    /// C#: Phy/Object/BombObject.cs:152 `setSpeedXY`
    pub fn set_speed_xy(&self, vx: i32, vy: i32) {
        let mut a = self.vx.get();
        a.x1 = vx as f32;
        self.vx.set(a);
        let mut b = self.vy.get();
        b.x1 = vy as f32;
        self.vy.set(b);
    }
    /// C#: Phy/Object/BombObject.cs:175 (protected)
    pub fn update_force_factor(&self, air: f32, gravity: f32, wind: f32) {
        self.air_resit_factor.set(air);
        self.gravity_factor.set(gravity);
        self.wind_factor.set(wind);
        // C#: UpdateAGW() (private, non-virtual)
        update_agw_data(self);
    }
}

/// The virtual methods of `BombObject` (on top of the `PhysObj` ones).
pub trait BombObj: PhysObj {
    fn bomb_obj(&self) -> &BombObjectData;
    fn me_bomb(&self) -> Rc<dyn BombObj>;
    /// C#: Phy/Object/BombObject.cs:50 (protected virtual)
    fn collide_ground(&self);
    /// C#: Phy/Object/BombObject.cs:55 (protected virtual)
    fn collide_objects(&self, list: &[Rc<dyn PhysObj>]);
    /// C#: Phy/Object/BombObject.cs:66 (protected virtual)
    fn flyout_map(&self);

    // ---- non-virtual
    /// C#: Phy/Object/BombObject.cs:59 (protected)
    fn complete_next_move_point(&self, dt: f32) -> Point {
        let b = self.bomb_obj();
        let mass = b.mass.get();
        let mut vx = b.vx.get();
        vx.compute_one_euler_step(mass, b.arf.get(), b.wf.get(), dt);
        b.vx.set(vx);
        let mut vy = b.vy.get();
        vy.compute_one_euler_step(mass, b.arf.get(), b.gf.get(), dt);
        b.vy.set(vy);
        Point::new(cast::f32_to_i32(vx.x0), cast::f32_to_i32(vy.x0))
    }
    /// C#: Phy/Object/BombObject.cs:75 (private)
    fn get_next_point_by_x(&self, x1: i32, x2: i32, y1: i32, y2: i32, x: i32) -> Point {
        if x2 == x1 {
            return Point::new(x, y1);
        }
        Point::new(x, (x - x1) * (y2 - y1) / (x2 - x1) + y1)
    }
    /// C#: Phy/Object/BombObject.cs:84 (private)
    fn get_next_point_by_y(&self, x1: i32, x2: i32, y1: i32, y2: i32, y: i32) -> Point {
        if y2 == y1 {
            return Point::new(x1, y);
        }
        Point::new((y - y1) * (x2 - x1) / (y2 - y1) + x1, y)
    }
    /// C#: Phy/Object/BombObject.cs:93
    fn move_to(&self, px: i32, py: i32) {
        let p = self.phys();
        if px == p.x.get() && py == p.y.get() {
            return;
        }
        let num = px - p.x.get();
        let num2 = py - p.y.get();
        let flag;
        let num3;
        let num4;
        if net_abs(num) > net_abs(num2) {
            flag = true;
            num3 = net_abs(num);
            num4 = num / num3;
        } else {
            flag = false;
            num3 = net_abs(num2);
            num4 = num2 / num3;
        }
        let mut i = 1;
        while i <= num3 {
            let (mx, my) = (p.x.get(), p.y.get());
            let point = if !flag { self.get_next_point_by_y(mx, px, my, py, my + i * num4) } else { self.get_next_point_by_x(mx, px, my, py, mx + i * num4) };
            let mut rect = p.rect.get();
            rect.offset(point.x, point.y);
            let map = p.map().expect("null: m_map");
            let list = map.find_physical_objects(rect, Some(&self.me_phys()));
            if !list.is_empty() {
                // C#: base.SetXY = Physics.SetXY (the bomb's x0 are not updated)
                physics::base_set_xy(self, point.x, point.y);
                self.collide_objects(&list);
            } else if !map.is_rectangle_empty(rect) {
                physics::base_set_xy(self, point.x, point.y);
                self.collide_ground();
            } else if map.is_out_map(point.x, point.y) {
                physics::base_set_xy(self, point.x, point.y);
                self.flyout_map();
            }
            if !p.is_living.get() || !p.is_moving.get() {
                return;
            }
            i += 3;
        }
        physics::base_set_xy(self, px, py);
    }
    /// C#: Phy/Object/BombObject.cs:165 (private)
    fn update_agw(&self) {
        update_agw_data(self.bomb_obj());
    }
}

/// C#: Phy/Object/BombObject.cs:50
pub fn base_collide_ground<T: BombObj + ?Sized>(this: &T) {
    this.stop_moving();
}
/// C#: Phy/Object/BombObject.cs:55
pub fn base_collide_objects<T: BombObj + ?Sized>(this: &T, list: &[Rc<dyn PhysObj>]) {
    let _ = (this, list);
}
/// C#: Phy/Object/BombObject.cs:66
pub fn base_flyout_map<T: BombObj + ?Sized>(this: &T) {
    this.stop_moving();
    if this.phys().is_living.get() {
        this.die();
    }
}
/// C#: Phy/Object/BombObject.cs:146 (override of Physics.SetMap)
pub fn base_set_map<T: BombObj + ?Sized>(this: &T, map: Option<&Rc<Map>>) {
    physics::base_set_map(this, map);
    this.update_agw();
}
/// C#: Phy/Object/BombObject.cs:158 (override of Physics.SetXY)
pub fn base_set_xy<T: BombObj + ?Sized>(this: &T, x: i32, y: i32) {
    physics::base_set_xy(this, x, y);
    let b = this.bomb_obj();
    let mut vx = b.vx.get();
    vx.x0 = x as f32;
    b.vx.set(vx);
    let mut vy = b.vy.get();
    vy.x0 = y as f32;
    b.vy.set(vy);
}

/// C#: Phy/Object/BombObject.cs:165 `UpdateAGW()` body (shared by the trait method and
/// `update_force_factor`, which only has the data).
fn update_agw_data(b: &BombObjectData) {
    if let Some(map) = b.phys.map() {
        b.arf.set(map.air_resistance() * b.air_resit_factor.get());
        b.gf.set(map.gravity() * b.gravity_factor.get() * b.mass.get());
        b.wf.set(map.wind() * b.wind_factor.get());
    }
}

/// `Math.Abs(int)`: OverflowException for int.MinValue.
fn net_abs(v: i32) -> i32 {
    if v == i32::MIN {
        panic!("OverflowException: Math.Abs");
    }
    v.abs()
}
