//! C#: Game.Logic/Actions/LivingAfterShootedFrozen.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingAfterShootedFrozen.cs:3 `class LivingAfterShootedFrozen : BaseAction`
pub struct LivingAfterShootedFrozen {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingAfterShootedFrozen {
    /// C#: Actions/LivingAfterShootedFrozen.cs:7 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, delay: i32) -> Rc<Self> {
        Rc::new(LivingAfterShootedFrozen { base: BaseActionData::new_finish(delay, 0), living_0: RefCell::new(Some(living.clone())) })
    }
}

impl IAction for LivingAfterShootedFrozen {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingAfterShootedFrozen {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingAfterShootedFrozen.cs:13 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.living_0.borrow().clone().expect("null: living_0");
        living.on_after_taked_frozen();
        self.base.finish(tick);
    }
}
