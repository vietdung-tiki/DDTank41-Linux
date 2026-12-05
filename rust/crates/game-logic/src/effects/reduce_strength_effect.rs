//! C#: Game.Logic/Effects/ReduceStrengthEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ReduceStrengthEffect.cs:5 `class ReduceStrengthEffect : AbstractEffect`
pub struct ReduceStrengthEffect {
    pub me: Weak<ReduceStrengthEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
    /// C#: 9 m_reduce
    pub reduce: Cell<i32>,
}

impl ReduceStrengthEffect {
    pub fn me(&self) -> Rc<ReduceStrengthEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ReduceStrengthEffect.cs:11 (constructor)
    pub fn new(count: i32, reduce: i32) -> Rc<Self> {
        todo!("C#: Effects/ReduceStrengthEffect.cs:11")
    }
    /// C#: Effects/ReduceStrengthEffect.cs:41 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ReduceStrengthEffect.cs:41")
    }
}

impl Effect for ReduceStrengthEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ReduceStrengthEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ReduceStrengthEffect.cs:18")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ReduceStrengthEffect.cs:29 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ReduceStrengthEffect.cs:29")
    }
    /// C#: Effects/ReduceStrengthEffect.cs:35 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ReduceStrengthEffect.cs:35")
    }
}
