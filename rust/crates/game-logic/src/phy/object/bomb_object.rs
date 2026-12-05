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
        todo!("C#: Phy/Object/BombObject.cs:175")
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
        todo!("C#: Phy/Object/BombObject.cs:59")
    }
    /// C#: Phy/Object/BombObject.cs:75 (private)
    fn get_next_point_by_x(&self, x1: i32, x2: i32, y1: i32, y2: i32, x: i32) -> Point {
        todo!("C#: Phy/Object/BombObject.cs:75")
    }
    /// C#: Phy/Object/BombObject.cs:84 (private)
    fn get_next_point_by_y(&self, x1: i32, x2: i32, y1: i32, y2: i32, y: i32) -> Point {
        todo!("C#: Phy/Object/BombObject.cs:84")
    }
    /// C#: Phy/Object/BombObject.cs:93
    fn move_to(&self, px: i32, py: i32) {
        todo!("C#: Phy/Object/BombObject.cs:93")
    }
    /// C#: Phy/Object/BombObject.cs:165 (private)
    fn update_agw(&self) {
        todo!("C#: Phy/Object/BombObject.cs:165")
    }
}

/// C#: Phy/Object/BombObject.cs:50
pub fn base_collide_ground<T: BombObj + ?Sized>(this: &T) {
    todo!("C#: Phy/Object/BombObject.cs:50")
}
/// C#: Phy/Object/BombObject.cs:55
pub fn base_collide_objects<T: BombObj + ?Sized>(this: &T, list: &[Rc<dyn PhysObj>]) {
    todo!("C#: Phy/Object/BombObject.cs:55")
}
/// C#: Phy/Object/BombObject.cs:66
pub fn base_flyout_map<T: BombObj + ?Sized>(this: &T) {
    todo!("C#: Phy/Object/BombObject.cs:66")
}
/// C#: Phy/Object/BombObject.cs:146 (override of Physics.SetMap)
pub fn base_set_map<T: BombObj + ?Sized>(this: &T, map: Option<&Rc<Map>>) {
    todo!("C#: Phy/Object/BombObject.cs:146")
}
/// C#: Phy/Object/BombObject.cs:158 (override of Physics.SetXY)
pub fn base_set_xy<T: BombObj + ?Sized>(this: &T, x: i32, y: i32) {
    todo!("C#: Phy/Object/BombObject.cs:158")
}
