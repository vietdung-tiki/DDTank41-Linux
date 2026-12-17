//! C#: Game.Logic/Phy/Object/PhysicalObj.cs
//!
//! `PhysicalObj : Physics`. Data in [`PhysicalObjData`] (embeds `PhysicsData`), behaviour in the
//! [`PhysicalObject`] trait. Concrete classes: [`PhysicalObj`] itself (PVEGame.CreatePhysicalObj),
//! `Box` ([`GameBox`]) and the PVE `Layer`, `LayerTop`, `Ball`, `TransmissionGate`.

use crate::prelude::*;
use crate::actions::physical_obj_do_action::PhysicalObjDoAction;

/// C#: Phy/Object/PhysicalObj.cs:6 (fields)
pub struct PhysicalObjData {
    pub phys: PhysicsData,
    /// C#: 8 m_actionMapping (= new Dictionary<string, string>())
    pub action_mapping: RefCell<NetDict<String, String>>,
    /// C#: 10 m_model
    pub model: RefCell<String>,
    /// C#: 12 m_currentAction
    pub current_action: RefCell<String>,
    /// C#: 14 m_scale
    pub scale: Cell<i32>,
    /// C#: 16 m_rotation
    pub rotation: Cell<i32>,
    /// C#: 18 m_game (back reference)
    pub game: RefCell<Option<Weak<BaseGame>>>,
    /// C#: 20 m_canPenetrate
    pub can_penetrate: Cell<bool>,
    /// C#: 22 m_name
    pub name: RefCell<String>,
    /// C#: 24 m_phyBringToFront
    pub phy_bring_to_front: Cell<i32>,
    /// C#: 26 m_type
    pub type_: Cell<i32>,
    /// C#: 28 m_typeEffect
    pub type_effect: Cell<i32>,
}

impl std::ops::Deref for PhysicalObjData {
    type Target = PhysicsData;
    fn deref(&self) -> &PhysicsData {
        &self.phys
    }
}

impl PhysicalObjData {
    /// C#: Phy/Object/PhysicalObj.cs:101 `PhysicalObj(id, name, model, defaultAction, scale, rotation, typeEffect)`
    pub fn new(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, type_effect: i32) -> Self {
        PhysicalObjData::new_penetrate(id, name, model, default_action, scale, rotation, type_effect, false)
    }
    /// C#: Phy/Object/PhysicalObj.cs:136 (`... bool canPenetrate`)
    pub fn new_penetrate(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, type_effect: i32, can_penetrate: bool) -> Self {
        // The two C# constructors have the same body except `m_canPenetrate` (false in the first).
        let d = PhysicalObjData {
            phys: PhysicsData::new(id),
            action_mapping: RefCell::new(NetDict::new()),
            model: RefCell::new(model.to_string()),
            current_action: RefCell::new(default_action.to_string()),
            scale: Cell::new(scale),
            rotation: Cell::new(rotation),
            game: RefCell::new(None),
            can_penetrate: Cell::new(can_penetrate),
            name: RefCell::new(name.to_string()),
            phy_bring_to_front: Cell::new(0),
            type_: Cell::new(0),
            type_effect: Cell::new(type_effect),
        };
        d.phy_bring_to_front.set(match name {
            "hide" => 6,
            "top" => 1,
            "normal" => 0,
            _ => -1,
        });
        if model == "asset.game.six.ball" {
            if !d.action_mapping.borrow().contains_key(&default_action.to_string()) {
                let v = d.get_action_map(default_action);
                d.action_mapping.borrow_mut().try_add(default_action.to_string(), v);
            }
        }
        d
    }
    /// `m_game` (None when never set).
    pub fn game(&self) -> Option<Rc<BaseGame>> {
        self.game.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: Phy/Object/PhysicalObj.cs:30 property `Type`
    pub fn type_(&self) -> i32 {
        self.type_.get()
    }
    pub fn set_type_(&self, value: i32) {
        self.type_.set(value)
    }
    /// C#: Phy/Object/PhysicalObj.cs:42 property `Model`
    pub fn model(&self) -> String {
        self.model.borrow().clone()
    }
    /// C#: Phy/Object/PhysicalObj.cs:44 property `CurrentAction`
    pub fn current_action(&self) -> String {
        self.current_action.borrow().clone()
    }
    pub fn set_current_action(&self, value: &str) {
        *self.current_action.borrow_mut() = value.to_string()
    }
    /// C#: Phy/Object/PhysicalObj.cs:56 property `Scale`
    pub fn scale(&self) -> i32 {
        self.scale.get()
    }
    /// C#: Phy/Object/PhysicalObj.cs:58 property `Rotation`
    pub fn rotation(&self) -> i32 {
        self.rotation.get()
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 property `phyBringToFront`
    pub fn phy_bring_to_front(&self) -> i32 {
        self.phy_bring_to_front.get()
    }
    /// C#: Phy/Object/PhysicalObj.cs:62 property `typeEffect`
    pub fn type_effect(&self) -> i32 {
        self.type_effect.get()
    }
    /// C#: Phy/Object/PhysicalObj.cs:64 property `CanPenetrate`
    pub fn can_penetrate(&self) -> bool {
        self.can_penetrate.get()
    }
    pub fn set_can_penetrate(&self, value: bool) {
        self.can_penetrate.set(value)
    }
    /// C#: Phy/Object/PhysicalObj.cs:76 property `Name`
    pub fn name(&self) -> String {
        self.name.borrow().clone()
    }
    /// C#: Phy/Object/PhysicalObj.cs:78 property `ActionMapping`
    pub fn action_mapping(&self) -> std::cell::Ref<'_, NetDict<String, String>> {
        self.action_mapping.borrow()
    }
    /// C#: Phy/Object/PhysicalObj.cs:80
    pub fn set_game(&self, game: &Rc<BaseGame>) {
        *self.game.borrow_mut() = Some(Rc::downgrade(game));
    }
    /// C#: Phy/Object/PhysicalObj.cs:170 (private)
    pub fn get_action_map(&self, act: &str) -> String {
        match act {
            "s1" => "shield1".to_string(),
            "s2" => "shield2".to_string(),
            "s3" => "shield3".to_string(),
            "s4" => "shield4".to_string(),
            "s5" => "shield5".to_string(),
            "s6" => "shield6".to_string(),
            "s-1" => "shield-1".to_string(),
            "s-2" => "shield-2".to_string(),
            "s-3" => "shield-3".to_string(),
            "s-4" => "shield-4".to_string(),
            "s-5" => "shield-5".to_string(),
            "s-6" => "shield-6".to_string(),
            "double" => "shield-double".to_string(),
            _ => act.to_string(),
        }
    }
}

/// `PhysicalObj` behaviour. `CollidedByObject` (the only override of a Physics virtual) lives in
/// `PhysObj`.
pub trait PhysicalObject: PhysObj {
    fn pobj(&self) -> &PhysicalObjData;
    fn me_pobj(&self) -> Rc<dyn PhysicalObject>;

    // ---- virtual members
    /// C#: Phy/Object/PhysicalObj.cs:30 `virtual int Type` (get; overridden by Box, Layer, LayerTop,
    /// Ball, TransmissionGate). Base body: `self.pobj().type_()`.
    fn type_(&self) -> i32;
    /// C#: Phy/Object/PhysicalObj.cs:60 `virtual int phyBringToFront` (never overridden).
    fn phy_bring_to_front(&self) -> i32;
    /// C#: Phy/Object/PhysicalObj.cs:85
    fn play_movie(&self, action: &str, delay: i32, movie_time: i32) {
        if let Some(game) = self.pobj().game() {
            let action: Rc<dyn IAction> = PhysicalObjDoAction::new(&self.me_pobj(), action, delay, movie_time);
            game.add_action(&action);
        }
    }
}

/// C#: Phy/Object/PhysicalObj.cs:93 (override of `Physics.CollidedByObject`)
pub fn base_collided_by_object<T: PhysicalObject + ?Sized>(this: &T, phy: &Rc<dyn PhysObj>) {
    if !this.pobj().can_penetrate.get() {
        if let Some(bomb) = phy.as_simple_bomb() {
            bomb.bomb();
        }
    }
}

/// C#: Phy/Object/PhysicalObj.cs:6 `class PhysicalObj : Physics` used as a concrete object
/// (PVEGame.CreatePhysicalObj, PVEGame.cs:687).
pub struct PhysicalObj {
    pub me: Weak<PhysicalObj>,
    pub pobj: PhysicalObjData,
}

impl std::ops::Deref for PhysicalObj {
    type Target = PhysicalObjData;
    fn deref(&self) -> &PhysicalObjData {
        &self.pobj
    }
}

impl PhysicalObj {
    /// C#: Phy/Object/PhysicalObj.cs:101 `PhysicalObj(id, name, model, defaultAction, scale, rotation, typeEffect)`
    pub fn new(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, type_effect: i32) -> Rc<PhysicalObj> {
        let pobj = PhysicalObjData::new(id, name, model, default_action, scale, rotation, type_effect);
        Rc::new_cyclic(|me| PhysicalObj { me: me.clone(), pobj })
    }
    /// C#: Phy/Object/PhysicalObj.cs:136 (`... bool canPenetrate`)
    pub fn new_penetrate(id: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, type_effect: i32, can_penetrate: bool) -> Rc<PhysicalObj> {
        let pobj = PhysicalObjData::new_penetrate(id, name, model, default_action, scale, rotation, type_effect, can_penetrate);
        Rc::new_cyclic(|me| PhysicalObj { me: me.clone(), pobj })
    }
    pub fn me(&self) -> Rc<PhysicalObj> {
        self.me.upgrade().expect("PhysicalObj alive")
    }
}

impl PhysObj for PhysicalObj {
    fn phys(&self) -> &PhysicsData {
        &self.pobj.phys
    }
    fn me_phys(&self) -> Rc<dyn PhysObj> {
        self.me()
    }
    fn as_physical_obj(&self) -> Option<Rc<dyn PhysicalObject>> {
        Some(self.me())
    }
    fn x(&self) -> i32 {
        physics::base_x(self)
    }
    fn y(&self) -> i32 {
        physics::base_y(self)
    }
    /// C#: Phy/Object/PhysicalObj.cs:93 (override)
    fn collided_by_object(&self, phy: &Rc<dyn PhysObj>) {
        base_collided_by_object(self, phy)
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

impl PhysicalObject for PhysicalObj {
    fn pobj(&self) -> &PhysicalObjData {
        &self.pobj
    }
    fn me_pobj(&self) -> Rc<dyn PhysicalObject> {
        self.me()
    }
    /// C#: Phy/Object/PhysicalObj.cs:30 (base)
    fn type_(&self) -> i32 {
        self.pobj.type_()
    }
    /// C#: Phy/Object/PhysicalObj.cs:60 (base)
    fn phy_bring_to_front(&self) -> i32 {
        self.pobj.phy_bring_to_front()
    }
}
