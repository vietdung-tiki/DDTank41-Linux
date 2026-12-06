//! C#: Game.Logic/Phy/Object/PhysicalObj.cs
//!
//! `PhysicalObj : Physics`. Data in [`PhysicalObjData`] (embeds `PhysicsData`), behaviour in the
//! [`PhysicalObject`] trait. In PVP the only subclass is `Box` ([`GameBox`]); the PVE `Layer` is not
//! ported.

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

/// `PhysicalObj` behaviour. `CollidedByObject` (the only override) lives in `PhysObj`.
pub trait PhysicalObject: PhysObj {
    fn pobj(&self) -> &PhysicalObjData;
    fn me_pobj(&self) -> Rc<dyn PhysicalObject>;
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
