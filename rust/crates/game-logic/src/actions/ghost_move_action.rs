//! C#: Game.Logic/Actions/GhostMoveAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/GhostMoveAction.cs:7 `class GhostMoveAction : BaseAction`
pub struct GhostMoveAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_target
    pub target: Cell<Point>,
    /// C#: 11 m_player
    pub player: RefCell<Option<Rc<Player>>>,
    /// C#: 13 m_v
    pub v: Cell<Point>,
    /// C#: 15 m_isSend
    pub is_send: Cell<bool>,
}

impl GhostMoveAction {
    /// C#: Actions/GhostMoveAction.cs:17 (constructor)
    pub fn new(player: &Rc<Player>, target: Point) -> Rc<Self> {
        todo!("C#: Actions/GhostMoveAction.cs:17")
    }
}

impl IAction for GhostMoveAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for GhostMoveAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/GhostMoveAction.cs:26 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/GhostMoveAction.cs:26")
    }
}
