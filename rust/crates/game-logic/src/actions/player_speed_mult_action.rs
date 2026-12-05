//! C#: Game.Logic/Actions/PlayerSpeedMultAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/PlayerSpeedMultAction.cs:7 `class PlayerSpeedMultAction : BaseAction`
pub struct PlayerSpeedMultAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_target
    pub target: Cell<Point>,
    /// C#: 10 m_player
    pub player: RefCell<Option<Rc<Player>>>,
    /// C#: 11 m_v
    pub v: Cell<Point>,
    /// C#: 12 m_isSend
    pub is_send: Cell<bool>,
}

impl PlayerSpeedMultAction {
    /// C#: Actions/PlayerSpeedMultAction.cs:14 (constructor)
    pub fn new(player: &Rc<Player>, target: Point, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/PlayerSpeedMultAction.cs:14")
    }
}

impl IAction for PlayerSpeedMultAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for PlayerSpeedMultAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/PlayerSpeedMultAction.cs:23 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/PlayerSpeedMultAction.cs:23")
    }
}
