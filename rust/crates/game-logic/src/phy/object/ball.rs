//! C#: Game.Logic/Phy/Object/Ball.cs (complete). PVE "six ball" (picked by shooting it).

use crate::prelude::*;

/// C#: Phy/Object/Ball.cs `class Ball : PhysicalObj`
pub struct Ball {
    pub me: Weak<Ball>,
    pub pobj: PhysicalObjData,
}

impl std::ops::Deref for Ball {
    type Target = PhysicalObjData;
    fn deref(&self) -> &PhysicalObjData {
        &self.pobj
    }
}

impl Ball {
    /// C#: Phy/Object/Ball.cs:8 `Ball(int id, string action)`
    pub fn new(id: i32, action: &str) -> Rc<Ball> {
        let pobj = PhysicalObjData::new(id, "", "asset.game.six.ball", action, 1, 1, 0);
        pobj.phys.rect.set(Rectangle::new(-15, -15, 30, 30));
        Rc::new_cyclic(|me| Ball { me: me.clone(), pobj })
    }
    /// C#: Phy/Object/Ball.cs:13 `Ball(id, name, defaultAction, scale, rotation)`
    pub fn new_named(id: i32, name: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<Ball> {
        let pobj = PhysicalObjData::new(id, name, "asset.game.six.ball", default_action, scale, rotation, 0);
        pobj.phys.rect.set(Rectangle::new(-30, -30, 60, 60));
        pobj.set_can_penetrate(true);
        Rc::new_cyclic(|me| Ball { me: me.clone(), pobj })
    }
    pub fn me(&self) -> Rc<Ball> {
        self.me.upgrade().expect("Ball alive")
    }
}

impl PhysObj for Ball {
    fn phys(&self) -> &PhysicsData {
        &self.pobj.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        Some(self.me())
    }
    fn as_ball(&self) -> Option<Rc<Ball>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    /// C#: Phy/Object/Ball.cs:20 (override)
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        if let Some(simple_bomb) = phy.as_simple_bomb() {
            simple_bomb.owner().pick_ball(&self.me());
        }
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

impl PhysicalObject for Ball {
    fn pobj(&self) -> &PhysicalObjData {
        &self.pobj
    }
    fn me_pobj(&self) -> Rc<dyn PhysicalObject> {
        self.me()
    }
    /// C#: Phy/Object/Ball.cs:7 (override) `Type => 0`
    fn type_(&self) -> i32 {
        0
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 (base)
    fn phy_bring_to_front(&self) -> i32 {
        self.pobj.phy_bring_to_front()
    }
}
