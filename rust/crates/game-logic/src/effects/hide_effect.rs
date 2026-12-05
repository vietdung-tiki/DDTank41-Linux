//! C#: Game.Logic/Effects/HideEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/HideEffect.cs:3 `class HideEffect : AbstractEffect`
pub struct HideEffect {
    pub me: Weak<HideEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl HideEffect {
    pub fn me(&self) -> Rc<HideEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/HideEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/HideEffect.cs:7")
    }
    /// C#: Effects/HideEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/HideEffect.cs:25")
    }
}

impl Effect for HideEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/HideEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/HideEffect.cs:34")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/HideEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/HideEffect.cs:13")
    }
    /// C#: Effects/HideEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/HideEffect.cs:19")
    }
}
