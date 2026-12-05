//! C#: Game.Logic/Effects/RecoverBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/RecoverBloodEffect.cs:7 `class RecoverBloodEffect : BasePlayerEffect`
pub struct RecoverBloodEffect {
    pub me: Weak<RecoverBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl RecoverBloodEffect {
    pub fn me(&self) -> Rc<RecoverBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/RecoverBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/RecoverBloodEffect.cs:13")
    }
    /// C#: Effects/RecoverBloodEffect.cs:41
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Effects/RecoverBloodEffect.cs:41")
    }
}

impl Effect for RecoverBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/RecoverBloodEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/RecoverBloodEffect.cs:20")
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

impl PlayerEffect for RecoverBloodEffect {
    /// C#: Effects/RecoverBloodEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/RecoverBloodEffect.cs:31")
    }
    /// C#: Effects/RecoverBloodEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/RecoverBloodEffect.cs:36")
    }
}
