//! C#: Game.Logic/Effects/AddDefenceEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddDefenceEffect.cs:7 `class AddDefenceEffect : BasePlayerEffect`
pub struct AddDefenceEffect {
    pub me: Weak<AddDefenceEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count
    pub count: Cell<i32>,
    /// C#: 11 m_probability
    pub probability: Cell<i32>,
    /// C#: 13 m_added
    pub added: Cell<i32>,
}

impl AddDefenceEffect {
    pub fn me(&self) -> Rc<AddDefenceEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddDefenceEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddDefenceEffect.cs:15")
    }
    /// C#: Effects/AddDefenceEffect.cs:44
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddDefenceEffect.cs:44")
    }
}

impl Effect for AddDefenceEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddDefenceEffect.cs:23 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddDefenceEffect.cs:23")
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

impl PlayerEffect for AddDefenceEffect {
    /// C#: Effects/AddDefenceEffect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddDefenceEffect.cs:34")
    }
    /// C#: Effects/AddDefenceEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddDefenceEffect.cs:39")
    }
}
