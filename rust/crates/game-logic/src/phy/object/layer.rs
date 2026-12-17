//! C#: Game.Logic/Phy/Object/Layer.cs (complete). PVE scenery.

use crate::prelude::*;

/// C#: Phy/Object/Layer.cs `class Layer : PhysicalObj`
pub struct Layer {
    pub me: Weak<Layer>,
    pub pobj: PhysicalObjData,
}

impl std::ops::Deref for Layer {
    type Target = PhysicalObjData;
    fn deref(&self) -> &PhysicalObjData {
        &self.pobj
    }
}

impl Layer {
    /// C#: Phy/Object/Layer.cs:9 `Layer(id, name, model, defaultAction, scale, rotation)`
    pub fn new(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<Layer> {
        let pobj = PhysicalObjData::new(id, name, model, default_action, scale, rotation, 0);
        pobj.phys.rect.set(Rectangle::new(0, 0, 0, 0));
        Rc::new_cyclic(|me| Layer { me: me.clone(), pobj })
    }
    /// C#: Phy/Object/Layer.cs:15 `Layer(..., bool CanPenetrate)` (keeps the default m_rect)
    pub fn new_penetrate(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, can_penetrate: bool) -> Rc<Layer> {
        let pobj = PhysicalObjData::new_penetrate(id, name, model, default_action, scale, rotation, 0, can_penetrate);
        Rc::new_cyclic(|me| Layer { me: me.clone(), pobj })
    }
    pub fn me(&self) -> Rc<Layer> {
        self.me.upgrade().expect("Layer alive")
    }
}

impl PhysObj for Layer {
    fn phys(&self) -> &PhysicsData {
        &self.pobj.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        Some(self.me())
    }
    fn as_layer(&self) -> Option<Rc<Layer>> {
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

impl PhysicalObject for Layer {
    fn pobj(&self) -> &PhysicalObjData {
        &self.pobj
    }
    fn me_pobj(&self) -> Rc<dyn PhysicalObject> {
        self.me()
    }
    /// C#: Phy/Object/Layer.cs:7 (override) `Type => 2`
    fn type_(&self) -> i32 {
        2
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 (base)
    fn phy_bring_to_front(&self) -> i32 {
        self.pobj.phy_bring_to_front()
    }
}
