//! C#: Game.Logic/Effects/IceFronzeEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/IceFronzeEffect.cs:3 `class IceFronzeEffect : AbstractEffect`
pub struct IceFronzeEffect {
    pub me: Weak<IceFronzeEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl IceFronzeEffect {
    pub fn me(&self) -> Rc<IceFronzeEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/IceFronzeEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/IceFronzeEffect.cs:7")
    }
    /// C#: Effects/IceFronzeEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/IceFronzeEffect.cs:25")
    }
}

impl Effect for IceFronzeEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/IceFronzeEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/IceFronzeEffect.cs:34")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/IceFronzeEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/IceFronzeEffect.cs:13")
    }
    /// C#: Effects/IceFronzeEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/IceFronzeEffect.cs:19")
    }
}
