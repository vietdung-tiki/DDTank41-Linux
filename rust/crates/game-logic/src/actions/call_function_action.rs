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
        Rc::new(CallFunctionAction { base: BaseActionData::new(delay), func, target: RefCell::new(Some(target.clone())) })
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
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let func = self.func.clone();
        let target = self.target.borrow().clone().expect("null: m_target");
        base_action::try_finally(
            || {
                func(&target);
            },
            || self.base.finish(tick),
        );
    }
}
