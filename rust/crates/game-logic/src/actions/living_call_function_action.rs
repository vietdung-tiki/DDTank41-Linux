//! C#: Game.Logic/Actions/LivingCallFunctionAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingCallFunctionAction.cs:5 `class LivingCallFunctionAction : BaseAction`
pub struct LivingCallFunctionAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 livingCallBack_0
    pub living_call_back_0: LivingCallBack,
}

impl LivingCallFunctionAction {
    /// C#: Actions/LivingCallFunctionAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, func: LivingCallBack, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingCallFunctionAction.cs:11")
    }
}

impl IAction for LivingCallFunctionAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingCallFunctionAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingCallFunctionAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingCallFunctionAction.cs:18")
    }
}
