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
        Rc::new(RemovePlayerAction { is_finished: Cell::new(false), player: RefCell::new(Some(player.clone())) })
    }
}

impl IAction for RemovePlayerAction {
    /// C#: Actions/RemovePlayerAction.cs:17
    fn execute(&self, _game: &Rc<BaseGame>, _tick: i64) {
        let player = self.player.borrow().clone().expect("null: m_player");
        player.dead_link();
        self.is_finished.set(true);
    }
    /// C#: Actions/RemovePlayerAction.cs:23
    fn is_finished(&self, _tick: i64) -> bool {
        self.is_finished.get()
    }
}
