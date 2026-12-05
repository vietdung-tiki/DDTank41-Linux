//! C#: Game.Logic/Actions/WaitLivingAttackingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/WaitLivingAttackingAction.cs:5 `class WaitLivingAttackingAction : BaseAction`
pub struct WaitLivingAttackingAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_living
    pub living: RefCell<Option<Rc<dyn TurnedLivingObj>>>,
    /// C#: 9 m_turnIndex
    pub turn_index: Cell<i32>,
}

impl WaitLivingAttackingAction {
    /// C#: Actions/WaitLivingAttackingAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn TurnedLivingObj>, turn_index: i32, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/WaitLivingAttackingAction.cs:11")
    }
    /// C#: Actions/WaitLivingAttackingAction.cs:29 (private)
    pub fn player_end_attacking(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: Actions/WaitLivingAttackingAction.cs:29")
    }
}

impl IAction for WaitLivingAttackingAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for WaitLivingAttackingAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/WaitLivingAttackingAction.cs:19 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/WaitLivingAttackingAction.cs:19")
    }
}
