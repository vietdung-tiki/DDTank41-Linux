//! C#: Game.Logic/Actions/LivingChangeDirectionAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingChangeDirectionAction.cs:3 `class LivingChangeDirectionAction : BaseAction`
pub struct LivingChangeDirectionAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_Living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 m_direction
    pub direction: Cell<i32>,
}

impl LivingChangeDirectionAction {
    /// C#: Actions/LivingChangeDirectionAction.cs:9 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, direction: i32, delay: i32) -> Rc<Self> {
        Rc::new(LivingChangeDirectionAction {
            base: BaseActionData::new(delay),
            living: RefCell::new(Some(living.clone())),
            direction: Cell::new(direction),
        })
    }
}

impl IAction for LivingChangeDirectionAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingChangeDirectionAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingChangeDirectionAction.cs:16 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.living.borrow().clone().expect("null: m_Living");
        living.set_direction(self.direction.get());
        self.base.finish(tick);
    }
}
