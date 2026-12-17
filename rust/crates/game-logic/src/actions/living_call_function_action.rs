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
        Self::new_opt(Some(living), func, delay)
    }
    /// The same constructor with a null `living` (scripts pass `null`, e.g. FLSS102.cs:97).
    pub fn new_opt(living: Option<&Rc<dyn LivingObj>>, func: LivingCallBack, delay: i32) -> Rc<Self> {
        Rc::new(LivingCallFunctionAction { base: BaseActionData::new(delay), living_0: RefCell::new(living.cloned()), living_call_back_0: func })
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
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let func = self.living_call_back_0.clone();
        base_action::try_finally(
            || {
                func();
            },
            || self.base.finish(tick),
        );
    }
}
