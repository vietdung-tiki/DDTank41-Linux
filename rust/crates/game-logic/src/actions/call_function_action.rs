//! C#: Game.Logic/Actions/CallFunctionAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/CallFunctionAction.cs:6 `class CallFunctionAction : BaseAction`
pub struct CallFunctionAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 8 m_func
    pub func: LivingCallBackHandle,
    /// C#: 10 m_target
    pub target: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl CallFunctionAction {
    /// C#: Actions/CallFunctionAction.cs:11 (constructor)
    pub fn new(func: LivingCallBackHandle, target: &Rc<dyn LivingObj>, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/CallFunctionAction.cs:11")
    }
}

impl IAction for CallFunctionAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for CallFunctionAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/CallFunctionAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/CallFunctionAction.cs:18")
    }
}
