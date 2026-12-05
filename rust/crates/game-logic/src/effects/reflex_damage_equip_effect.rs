//! C#: Game.Logic/Effects/ReflexDamageEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ReflexDamageEquipEffect.cs:6 `class ReflexDamageEquipEffect : BasePlayerEffect`
pub struct ReflexDamageEquipEffect {
    pub me: Weak<ReflexDamageEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count
    pub count: Cell<i32>,
    /// C#: 10 m_probability
    pub probability: Cell<i32>,
}

impl ReflexDamageEquipEffect {
    pub fn me(&self) -> Rc<ReflexDamageEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:12 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:12")
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:19
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:19")
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:42 (private)
    pub fn player_after_killed_by_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:42")
    }
}

impl Effect for ReflexDamageEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:50 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:50")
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

impl PlayerEffect for ReflexDamageEquipEffect {
    /// C#: Effects/ReflexDamageEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:31")
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ReflexDamageEquipEffect.cs:37")
    }
}
