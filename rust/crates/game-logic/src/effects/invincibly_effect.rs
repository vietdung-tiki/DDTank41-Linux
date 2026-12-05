//! C#: Game.Logic/Effects/InvinciblyEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/InvinciblyEffect.cs:3 `class InvinciblyEffect : AbstractEffect`
pub struct InvinciblyEffect {
    pub me: Weak<InvinciblyEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl InvinciblyEffect {
    pub fn me(&self) -> Rc<InvinciblyEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/InvinciblyEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/InvinciblyEffect.cs:7")
    }
    /// C#: Effects/InvinciblyEffect.cs:23 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/InvinciblyEffect.cs:23")
    }
}

impl Effect for InvinciblyEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/InvinciblyEffect.cs:32 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/InvinciblyEffect.cs:32")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/InvinciblyEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/InvinciblyEffect.cs:13")
    }
    /// C#: Effects/InvinciblyEffect.cs:18 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/InvinciblyEffect.cs:18")
    }
}
