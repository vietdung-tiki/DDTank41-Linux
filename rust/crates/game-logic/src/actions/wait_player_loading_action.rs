//! C#: Game.Logic/Actions/WaitPlayerLoadingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/WaitPlayerLoadingAction.cs:6 `class WaitPlayerLoadingAction : IAction`
pub struct WaitPlayerLoadingAction {
    /// C#: 8 m_time
    pub time: Cell<i64>,
    /// C#: 10 m_isFinished
    pub is_finished: Cell<bool>,
}

impl WaitPlayerLoadingAction {
    /// C#: Actions/WaitPlayerLoadingAction.cs:12 (constructor)
    pub fn new(game: &Rc<BaseGame>, max_time: i32) -> Rc<Self> {
        todo!("C#: Actions/WaitPlayerLoadingAction.cs:12")
    }
    /// C#: Actions/WaitPlayerLoadingAction.cs:18 (private)
    pub fn game_game_started(&self, game: &Rc<BaseGame>) {
        todo!("C#: Actions/WaitPlayerLoadingAction.cs:18")
    }
}

impl IAction for WaitPlayerLoadingAction {
    /// C#: Actions/WaitPlayerLoadingAction.cs:24
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/WaitPlayerLoadingAction.cs:24")
    }
    /// C#: Actions/WaitPlayerLoadingAction.cs:46
    fn is_finished(&self, tick: i64) -> bool {
        todo!("C#: Actions/WaitPlayerLoadingAction.cs:46")
    }
}
