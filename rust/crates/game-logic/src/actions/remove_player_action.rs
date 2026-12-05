//! C#: Game.Logic/Actions/RemovePlayerAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/RemovePlayerAction.cs:5 `class RemovePlayerAction : IAction`
pub struct RemovePlayerAction {
    /// C#: 7 m_isFinished
    pub is_finished: Cell<bool>,
    /// C#: 9 m_player
    pub player: RefCell<Option<Rc<Player>>>,
}

impl RemovePlayerAction {
    /// C#: Actions/RemovePlayerAction.cs:11 (constructor)
    pub fn new(player: &Rc<Player>) -> Rc<Self> {
        todo!("C#: Actions/RemovePlayerAction.cs:11")
    }
}

impl IAction for RemovePlayerAction {
    /// C#: Actions/RemovePlayerAction.cs:17
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/RemovePlayerAction.cs:17")
    }
    /// C#: Actions/RemovePlayerAction.cs:23
    fn is_finished(&self, tick: i64) -> bool {
        todo!("C#: Actions/RemovePlayerAction.cs:23")
    }
}
