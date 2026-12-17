//! C#: Game.Logic/Actions/FocusAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/FocusAction.cs:5 `class FocusAction : BaseAction`
pub struct FocusAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 Obj
    pub obj: Rc<dyn PhysObj>,
    /// C#: 9 Type
    pub type_: i32,
}

impl FocusAction {
    /// C#: Actions/FocusAction.cs:11 (constructor)
    pub fn new(obj: &Rc<dyn PhysObj>, type_: i32, delay: i32, finish_time: i32) -> Rc<Self> {
        Rc::new(FocusAction { base: BaseActionData::new_finish(delay, finish_time), obj: obj.clone(), type_ })
    }
}

impl IAction for FocusAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for FocusAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/FocusAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        game.send_physical_obj_focus(&self.obj, self.type_);
        self.base.finish(tick);
    }
}
