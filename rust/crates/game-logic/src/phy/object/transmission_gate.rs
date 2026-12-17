//! C#: Game.Logic/Phy/Object/TransmissionGate.cs (complete). PVE scenery.

use crate::prelude::*;

/// C#: Phy/Object/TransmissionGate.cs `class TransmissionGate : PhysicalObj`
pub struct TransmissionGate {
    pub me: Weak<TransmissionGate>,
    pub pobj: PhysicalObjData,
}

impl std::ops::Deref for TransmissionGate {
    type Target = PhysicalObjData;
    fn deref(&self) -> &PhysicalObjData {
        &self.pobj
    }
}

impl TransmissionGate {
    /// C#: Phy/Object/TransmissionGate.cs:7 `TransmissionGate(id, name, model, defaultAction, scale, rotation)`
    pub fn new(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<TransmissionGate> {
        let pobj = PhysicalObjData::new(id, name, model, default_action, scale, rotation, 0);
        Rc::new_cyclic(|me| TransmissionGate { me: me.clone(), pobj })
    }
    pub fn me(&self) -> Rc<TransmissionGate> {
        self.me.upgrade().expect("TransmissionGate alive")
    }
}

impl PhysObj for TransmissionGate {
    fn phys(&self) -> &PhysicsData {
        &self.pobj.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        Some(self.me())
    }
    fn as_transmission_gate(&self) -> Option<Rc<TransmissionGate>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    /// C#: Phy/Object/PhysicalObj.cs:93 (inherited override)
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        physical_obj::base_collided_by_object(self, phy)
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
        physics::base_set_map(self, map)
    }
    fn set_xy(&self, x: i32, y: i32) {
        physics::base_set_xy(self, x, y)
    }
    fn start_moving(&self) {
        physics::base_start_moving(self)
    }
    fn stop_moving(&self) {
        physics::base_stop_moving(self)
    }
}

impl PhysicalObject for TransmissionGate {
    fn pobj(&self) -> &PhysicalObjData {
        &self.pobj
    }
    fn me_pobj(&self) -> Rc<dyn PhysicalObject> {
        self.me()
    }
    /// C#: Phy/Object/TransmissionGate.cs:5 (override) `Type => 3`
    fn type_(&self) -> i32 {
        3
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 (base)
    fn phy_bring_to_front(&self) -> i32 {
        self.pobj.phy_bring_to_front()
    }
}
