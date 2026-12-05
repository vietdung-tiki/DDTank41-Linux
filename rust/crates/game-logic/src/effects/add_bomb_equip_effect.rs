//! C#: Game.Logic/Effects/AddBombEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddBombEquipEffect.cs:7 `class AddBombEquipEffect : BasePlayerEffect`
pub struct AddBombEquipEffect {
    pub me: Weak<AddBombEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_show (= false)
    pub show: Cell<bool>,
}

impl AddBombEquipEffect {
    pub fn me(&self) -> Rc<AddBombEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBombEquipEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddBombEquipEffect.cs:15")
    }
    /// C#: Effects/AddBombEquipEffect.cs:45 (private)
    pub fn player_shot(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBombEquipEffect.cs:45")
    }
    /// C#: Effects/AddBombEquipEffect.cs:55 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddBombEquipEffect.cs:55")
    }
}

impl Effect for AddBombEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBombEquipEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddBombEquipEffect.cs:22")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        base_player_effect::on_attached(self, living)
    }
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        base_player_effect::on_removed(self, living)
    }
}

impl PlayerEffect for AddBombEquipEffect {
    /// C#: Effects/AddBombEquipEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBombEquipEffect.cs:33")
    }
    /// C#: Effects/AddBombEquipEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBombEquipEffect.cs:39")
    }
}
