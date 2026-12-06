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
        Rc::new(PhysicalObjDoAction {
            base: BaseActionData::new_finish(delay, movie_time),
            obj: RefCell::new(Some(obj.clone())),
            action: RefCell::new(action.to_string()),
        })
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
        let obj = self.obj.borrow().clone().expect("null: m_obj");
        let action = self.action.borrow().clone();
        obj.pobj().set_current_action(&action);
        game.send_physical_obj_play_action(&obj);
        self.base.finish(tick);
    }
}
