//! C#: Game.Logic/Effects/Phongan.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/Phongan.cs:5 `class Phongan : AbstractEffect`
pub struct Phongan {
    pub me: Weak<Phongan>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
}

impl Phongan {
    pub fn me(&self) -> Rc<Phongan> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/Phongan.cs:9 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        todo!("C#: Effects/Phongan.cs:9")
    }
    /// C#: Effects/Phongan.cs:27 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/Phongan.cs:27")
    }
}

impl Effect for Phongan {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/Phongan.cs:50 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/Phongan.cs:50")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/Phongan.cs:15 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/Phongan.cs:15")
    }
    /// C#: Effects/Phongan.cs:21 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/Phongan.cs:21")
    }
}
