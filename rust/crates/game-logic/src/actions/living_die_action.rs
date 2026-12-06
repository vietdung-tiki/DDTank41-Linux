//! C#: Game.Logic/Actions/LivingDieAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingDieAction.cs:3 `class LivingDieAction : BaseAction`
pub struct LivingDieAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 bool_0
    pub bool_0: Cell<bool>,
}

impl LivingDieAction {
    /// C#: Actions/LivingDieAction.cs:9 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, delay: i32, send_client: bool) -> Rc<Self> {
        Rc::new(LivingDieAction { base: BaseActionData::new_finish(delay, 1000), living_0: RefCell::new(Some(living.clone())), bool_0: Cell::new(send_client) })
    }
}

impl IAction for LivingDieAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingDieAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingDieAction.cs:16 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.living_0.borrow().clone().expect("null: living_0");
        living.die_send(self.bool_0.get());
        self.base.finish(tick);
    }
}
