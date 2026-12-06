//! C#: Game.Logic/Actions/LivingDieByBombAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingDieByBombAction.cs:3 `class LivingDieByBombAction : BaseAction`
pub struct LivingDieByBombAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 bool_0
    pub bool_0: Cell<bool>,
}

impl LivingDieByBombAction {
    /// C#: Actions/LivingDieByBombAction.cs:9 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, delay: i32, send_client: bool) -> Rc<Self> {
        Rc::new(LivingDieByBombAction { base: BaseActionData::new_finish(delay, 1000), living_0: RefCell::new(Some(living.clone())), bool_0: Cell::new(send_client) })
    }
}

impl IAction for LivingDieByBombAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingDieByBombAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingDieByBombAction.cs:16 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.living_0.borrow().clone().expect("null: living_0");
        living.on_die_by_bomb();
        self.base.finish(tick);
    }
}
