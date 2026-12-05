//! C#: Game.Logic/Effects/ContinueReduceGreenBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceGreenBloodEffect.cs:5 `class ContinueReduceGreenBloodEffect : AbstractEffect`
pub struct ContinueReduceGreenBloodEffect {
    pub me: Weak<ContinueReduceGreenBloodEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
    /// C#: 11 yktowyBbie
    pub yktowy_bbie: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl ContinueReduceGreenBloodEffect {
    pub fn me(&self) -> Rc<ContinueReduceGreenBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, blood: i32, liv: &Rc<dyn LivingObj>) -> Rc<Self> {
        todo!("C#: Effects/ContinueReduceGreenBloodEffect.cs:13")
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:21 (private)
    pub fn method_0(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceGreenBloodEffect.cs:21")
    }
}

impl Effect for ContinueReduceGreenBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:58 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ContinueReduceGreenBloodEffect.cs:58")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:46 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceGreenBloodEffect.cs:46")
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:52 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/ContinueReduceGreenBloodEffect.cs:52")
    }
}
