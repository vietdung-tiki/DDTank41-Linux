//! C#: Game.Logic/Actions/LivingOffSealAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingOffSealAction.cs:5 `class LivingOffSealAction : BaseAction`
pub struct LivingOffSealAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_Living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_Target
    pub target: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingOffSealAction {
    /// C#: Actions/LivingOffSealAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingOffSealAction.cs:11")
    }
}

impl IAction for LivingOffSealAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingOffSealAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingOffSealAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingOffSealAction.cs:18")
    }
}
