//! C#: Game.Logic/Actions/PhysicalObjDoAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/PhysicalObjDoAction.cs:5 `class PhysicalObjDoAction : BaseAction`
pub struct PhysicalObjDoAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_obj
    pub obj: RefCell<Option<Rc<dyn PhysicalObject>>>,
    /// C#: 9 m_action
    pub action: RefCell<String>,
}

impl PhysicalObjDoAction {
    /// C#: Actions/PhysicalObjDoAction.cs:11 (constructor)
    pub fn new(obj: &Rc<dyn PhysicalObject>, action: &str, delay: i32, movie_time: i32) -> Rc<Self> {
        todo!("C#: Actions/PhysicalObjDoAction.cs:11")
    }
}

impl IAction for PhysicalObjDoAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for PhysicalObjDoAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/PhysicalObjDoAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/PhysicalObjDoAction.cs:18")
    }
}
