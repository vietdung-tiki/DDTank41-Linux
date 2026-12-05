//! C#: Game.Logic/Effects/GuardEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/GuardEffect.cs:3 `class GuardEffect : AbstractEffect`
pub struct GuardEffect {
    pub me: Weak<GuardEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl GuardEffect {
    pub fn me(&self) -> Rc<GuardEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/GuardEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/GuardEffect.cs:7")
    }
    /// C#: Effects/GuardEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/GuardEffect.cs:25")
    }
}

impl Effect for GuardEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/GuardEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/GuardEffect.cs:34")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/GuardEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/GuardEffect.cs:13")
    }
    /// C#: Effects/GuardEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/GuardEffect.cs:19")
    }
}
