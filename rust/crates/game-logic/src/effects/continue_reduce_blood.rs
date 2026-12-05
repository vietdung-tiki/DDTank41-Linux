//! C#: Game.Logic/Effects/ContinueReduceBlood.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceBlood.cs:5 `class ContinueReduceBlood : AbstractEffect`
pub struct ContinueReduceBlood {
    pub me: Weak<ContinueReduceBlood>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_blood
    pub blood: Cell<i32>,
    /// C#: 9 m_count
    pub count: Cell<i32>,
    /// C#: 11 m_liv
    pub liv: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl ContinueReduceBlood {
    pub fn me(&self) -> Rc<ContinueReduceBlood> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceBlood.cs:13 (constructor)
    pub fn new(count: i32, blood: i32, liv: &Rc<dyn LivingObj>) -> Rc<Self> {
        todo!("C#: Effects/ContinueReduceBlood.cs:13")
    }
    /// C#: Effects/ContinueReduceBlood.cs:33 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBlood.cs:33")
    }
}

impl Effect for ContinueReduceBlood {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceBlood.cs:52 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ContinueReduceBlood.cs:52")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceBlood.cs:21 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBlood.cs:21")
    }
    /// C#: Effects/ContinueReduceBlood.cs:27 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceBlood.cs:27")
    }
}
