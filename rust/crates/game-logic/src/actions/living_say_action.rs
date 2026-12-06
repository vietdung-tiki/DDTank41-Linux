//! C#: Game.Logic/Actions/LivingSayAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingSayAction.cs:3 `class LivingSayAction : BaseAction`
pub struct LivingSayAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 m_msg
    pub msg: RefCell<String>,
    /// C#: 9 m_type
    pub type_: Cell<i32>,
}

impl LivingSayAction {
    /// C#: Actions/LivingSayAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, msg: &str, type_: i32, delay: i32, finish_time: i32) -> Rc<Self> {
        Rc::new(LivingSayAction {
            base: BaseActionData::new_finish(delay, finish_time),
            living: RefCell::new(Some(living.clone())),
            msg: RefCell::new(msg.to_string()),
            type_: Cell::new(type_),
        })
    }
}

impl IAction for LivingSayAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingSayAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingSayAction.cs:19 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let living = self.living.borrow().clone().expect("null: m_living");
        let msg = self.msg.borrow().clone();
        game.send_living_say(&living, &msg, self.type_.get());
        self.base.finish(tick);
    }
}
