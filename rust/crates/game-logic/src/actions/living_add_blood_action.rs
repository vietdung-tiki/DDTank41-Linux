//! C#: Game.Logic/Actions/LivingAddBloodAction .cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingAddBloodAction .cs:3 `class LivingAddBloodAction : BaseAction`
pub struct LivingAddBloodAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_owner
    pub owner: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 m_blood
    pub blood: Cell<i32>,
    /// C#: 9 m_type
    pub type_: Cell<i32>,
}

impl LivingAddBloodAction {
    /// C#: Actions/LivingAddBloodAction .cs:10 (constructor)
    pub fn new(owner: &Rc<dyn LivingObj>, blood: i32, type_: i32, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingAddBloodAction .cs:10")
    }
}

impl IAction for LivingAddBloodAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingAddBloodAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingAddBloodAction .cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingAddBloodAction .cs:18")
    }
}
