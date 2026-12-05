//! C#: Game.Logic/Effects/AddGuardEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddGuardEquipEffect.cs:5 `class AddGuardEquipEffect : BasePlayerEffect`
pub struct AddGuardEquipEffect {
    pub me: Weak<AddGuardEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
    /// C#: 9 m_probability
    pub probability: Cell<i32>,
    /// C#: 11 m_isArrmor
    pub is_arrmor: Cell<bool>,
}

impl AddGuardEquipEffect {
    pub fn me(&self) -> Rc<AddGuardEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddGuardEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32, is_arrmor: bool) -> Rc<Self> {
        todo!("C#: Effects/AddGuardEquipEffect.cs:13")
    }
    /// C#: Effects/AddGuardEquipEffect.cs:37 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/AddGuardEquipEffect.cs:37")
    }
    /// C#: Effects/AddGuardEquipEffect.cs:46 (private)
    pub fn player_self_turn(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddGuardEquipEffect.cs:46")
    }
}

impl Effect for AddGuardEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddGuardEquipEffect.cs:55 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddGuardEquipEffect.cs:55")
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

impl PlayerEffect for AddGuardEquipEffect {
    /// C#: Effects/AddGuardEquipEffect.cs:21 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddGuardEquipEffect.cs:21")
    }
    /// C#: Effects/AddGuardEquipEffect.cs:29 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddGuardEquipEffect.cs:29")
    }
}
