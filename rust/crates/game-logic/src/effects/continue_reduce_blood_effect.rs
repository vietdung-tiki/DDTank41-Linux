//! C#: Game.Logic/Effects/ContinueReduceBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceBloodEffect.cs:5 `class ContinueReduceBloodEffect : AbstractEffect`
pub struct ContinueReduceBloodEffect {
    pub me: Weak<ContinueReduceBloodEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
    /// C#: 9 m_blood
    pub blood: Cell<i32>,
    /// C#: 11 m_liv
    pub liv: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl ContinueReduceBloodEffect {
    pub fn me(&self) -> Rc<ContinueReduceBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, blood: i32, liv: &Rc<dyn LivingObj>) -> Rc<Self> {
        todo!("C#: Effects/ContinueReduceBloodEffect.cs:13")
    }
    /// C#: Effects/ContinueReduceBloodEffect.cs:44 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBloodEffect.cs:44")
    }
}

impl Effect for ContinueReduceBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceBloodEffect.cs:21 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ContinueReduceBloodEffect.cs:21")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceBloodEffect.cs:32 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBloodEffect.cs:32")
    }
    /// C#: Effects/ContinueReduceBloodEffect.cs:38 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBloodEffect.cs:38")
    }
}
