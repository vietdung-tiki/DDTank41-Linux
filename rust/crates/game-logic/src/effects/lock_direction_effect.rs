//! C#: Game.Logic/Effects/LockDirectionEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/LockDirectionEffect.cs:3 `class LockDirectionEffect : AbstractEffect`
pub struct LockDirectionEffect {
    pub me: Weak<LockDirectionEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl LockDirectionEffect {
    pub fn me(&self) -> Rc<LockDirectionEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/LockDirectionEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/LockDirectionEffect.cs:7")
    }
    /// C#: Effects/LockDirectionEffect.cs:36 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/LockDirectionEffect.cs:36")
    }
}

impl Effect for LockDirectionEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/LockDirectionEffect.cs:13 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/LockDirectionEffect.cs:13")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/LockDirectionEffect.cs:24 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/LockDirectionEffect.cs:24")
    }
    /// C#: Effects/LockDirectionEffect.cs:30 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/LockDirectionEffect.cs:30")
    }
}
