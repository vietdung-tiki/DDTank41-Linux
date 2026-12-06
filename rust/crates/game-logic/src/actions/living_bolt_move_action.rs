//! C#: Game.Logic/Actions/LivingBoltMoveAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingBoltMoveAction.cs:3 `class LivingBoltMoveAction : BaseAction`
pub struct LivingBoltMoveAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
}

impl LivingBoltMoveAction {
    /// C#: Actions/LivingBoltMoveAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, x: i32, y: i32, delay: i32) -> Rc<Self> {
        Rc::new(LivingBoltMoveAction {
            base: BaseActionData::new(delay),
            living_0: RefCell::new(Some(living.clone())),
            int_0: Cell::new(x),
            int_1: Cell::new(y),
        })
    }
}

impl IAction for LivingBoltMoveAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingBoltMoveAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingBoltMoveAction.cs:19 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let living = self.living_0.borrow().clone().expect("null: living_0");
        living.set_xy(self.int_0.get(), self.int_1.get());
        game.send_living_bolt_move(&living);
        self.base.finish(tick);
    }
}
