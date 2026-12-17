//! C#: Game.Logic/Phy/Object/Box.cs (`Box` is a Rust keyword-ish std name: the type is `GameBox`).

use crate::prelude::*;

/// C#: Phy/Object/Box.cs:6 `class Box : PhysicalObj`
pub struct GameBox {
    pub me: Weak<GameBox>,
    pub pobj: PhysicalObjData,
    /// C#: 8 _userID
    pub user_id: Cell<i32>,
    /// C#: 10 _liveCount
    pub live_count: Cell<i32>,
    /// C#: 12 m_type (hides PhysicalObj.m_type)
    pub type_: Cell<i32>,
    /// C#: 14 m_item (null for ghost boxes)
    pub item: RefCell<Option<Rc<ItemInfo>>>,
}

impl std::ops::Deref for GameBox {
    type Target = PhysicalObjData;
    fn deref(&self) -> &PhysicalObjData {
        &self.pobj
    }
}

impl GameBox {
    /// C#: Phy/Object/Box.cs:46 `Box(int id, string model, ItemInfo item, int type)` (item may be null)
    pub fn new(id: i32, model: &str, item: Option<Rc<ItemInfo>>, type_: i32) -> Rc<GameBox> {
        let pobj = PhysicalObjData::new(id, "", model, "", 1, 1, 0);
        pobj.phys.rect.set(Rectangle::new(-15, -15, 30, 30));
        Rc::new_cyclic(|me| GameBox {
            me: me.clone(),
            pobj,
            user_id: Cell::new(0),
            live_count: Cell::new(0),
            type_: Cell::new(type_),
            item: RefCell::new(item),
        })
    }
    pub fn me(&self) -> Rc<GameBox> {
        self.me.upgrade().expect("box alive")
    }
    /// C#: Phy/Object/Box.cs:16 property `UserID`
    pub fn user_id(&self) -> i32 {
        self.user_id.get()
    }
    pub fn set_user_id(&self, value: i32) {
        self.user_id.set(value)
    }
    /// C#: Phy/Object/Box.cs:28 property `LiveCount`
    pub fn live_count(&self) -> i32 {
        self.live_count.get()
    }
    pub fn set_live_count(&self, value: i32) {
        self.live_count.set(value)
    }
    /// C#: Phy/Object/Box.cs:40 property `Item`
    pub fn item(&self) -> Option<Rc<ItemInfo>> {
        self.item.borrow().clone()
    }
    /// C#: Phy/Object/Box.cs:42 property `Type` (Box's own m_type)
    pub fn type_(&self) -> i32 {
        self.type_.get()
    }
    /// C#: Phy/Object/Box.cs:44 property `IsGhost`
    pub fn is_ghost(&self) -> bool {
        self.type_.get() > 1
    }
}

impl PhysObj for GameBox {
    fn phys(&self) -> &PhysicsData {
        &self.pobj.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        Some(self.me())
    }
    fn as_box(&self) -> Option<Rc<GameBox>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    /// C#: Phy/Object/Box.cs:55 (override)
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        if let Some(simple_bomb) = phy.as_simple_bomb() {
            let owner = simple_bomb.owner();
            if owner.as_player().is_some() {
                owner.pick_box(&self.me());
            }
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

impl PhysicalObject for GameBox {
    fn pobj(&self) -> &PhysicalObjData {
        &self.pobj
    }
    fn me_pobj(&self) -> Rc<dyn PhysicalObject> {
        self.me()
    }
    /// C#: Phy/Object/Box.cs:42 (override): Box's own m_type
    fn type_(&self) -> i32 {
        self.type_.get()
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 (base)
    fn phy_bring_to_front(&self) -> i32 {
        self.pobj.phy_bring_to_front()
    }
}
