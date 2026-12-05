//! C#: Game.Logic/Effects/AvoidDamageEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AvoidDamageEffect.cs:7 `class AvoidDamageEffect : BasePlayerEffect`
pub struct AvoidDamageEffect {
    pub me: Weak<AvoidDamageEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AvoidDamageEffect {
    pub fn me(&self) -> Rc<AvoidDamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AvoidDamageEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AvoidDamageEffect.cs:13")
    }
    /// C#: Effects/AvoidDamageEffect.cs:41 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/AvoidDamageEffect.cs:41")
    }
}

impl Effect for AvoidDamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AvoidDamageEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AvoidDamageEffect.cs:20")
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

impl PlayerEffect for AvoidDamageEffect {
    /// C#: Effects/AvoidDamageEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AvoidDamageEffect.cs:31")
    }
    /// C#: Effects/AvoidDamageEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AvoidDamageEffect.cs:36")
    }
}
