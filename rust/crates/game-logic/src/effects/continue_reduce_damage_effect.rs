//! C#: Game.Logic/Effects/ContinueReduceDamageEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceDamageEffect.cs:5 `class ContinueReduceDamageEffect : AbstractEffect`
pub struct ContinueReduceDamageEffect {
    pub me: Weak<ContinueReduceDamageEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
}

impl ContinueReduceDamageEffect {
    pub fn me(&self) -> Rc<ContinueReduceDamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:9 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/ContinueReduceDamageEffect.cs:9")
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:46 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceDamageEffect.cs:46")
    }
}

impl Effect for ContinueReduceDamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:15 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ContinueReduceDamageEffect.cs:15")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:26 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceDamageEffect.cs:26")
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:36 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceDamageEffect.cs:36")
    }
}
