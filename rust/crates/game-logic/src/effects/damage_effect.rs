//! C#: Game.Logic/Effects/DamageEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/DamageEffect.cs:3 `class DamageEffect : AbstractEffect`
pub struct DamageEffect {
    pub me: Weak<DamageEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl DamageEffect {
    pub fn me(&self) -> Rc<DamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/DamageEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/DamageEffect.cs:7")
    }
    /// C#: Effects/DamageEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/DamageEffect.cs:25")
    }
}

impl Effect for DamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/DamageEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/DamageEffect.cs:34")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/DamageEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/DamageEffect.cs:13")
    }
    /// C#: Effects/DamageEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/DamageEffect.cs:19")
    }
}
