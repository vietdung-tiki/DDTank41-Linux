//! C#: Game.Logic/Effects/NoHoleEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/NoHoleEffect.cs:3 `class NoHoleEffect : AbstractEffect`
pub struct NoHoleEffect {
    pub me: Weak<NoHoleEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl NoHoleEffect {
    pub fn me(&self) -> Rc<NoHoleEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/NoHoleEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/NoHoleEffect.cs:7")
    }
    /// C#: Effects/NoHoleEffect.cs:38 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/NoHoleEffect.cs:38")
    }
}

impl Effect for NoHoleEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/NoHoleEffect.cs:13 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/NoHoleEffect.cs:13")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/NoHoleEffect.cs:24 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/NoHoleEffect.cs:24")
    }
    /// C#: Effects/NoHoleEffect.cs:31 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/NoHoleEffect.cs:31")
    }
}
