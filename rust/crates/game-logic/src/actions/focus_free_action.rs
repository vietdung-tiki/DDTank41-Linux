//! C#: Game.Logic/Actions/FocusFreeAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/FocusFreeAction.cs:3 `class FocusFreeAction : BaseAction`
pub struct FocusFreeAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 int_0 (x)
    pub int_0: i32,
    /// C#: 7 int_1 (y)
    pub int_1: i32,
    /// C#: 9 int_2 (type)
    pub int_2: i32,
}

impl FocusFreeAction {
    /// C#: Actions/FocusFreeAction.cs:11 (constructor)
    pub fn new(x: i32, y: i32, type_: i32, delay: i32, finish_time: i32) -> Rc<Self> {
        Rc::new(FocusFreeAction { base: BaseActionData::new_finish(delay, finish_time), int_0: x, int_1: y, int_2: type_ })
    }
}

impl IAction for FocusFreeAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for FocusFreeAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/FocusFreeAction.cs:19 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        game.method_10(self.int_0, self.int_1, self.int_2);
        self.base.finish(tick);
    }
}
