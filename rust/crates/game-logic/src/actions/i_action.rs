//! C#: Game.Logic/Actions/IAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/IAction.cs:3. Queued in `BaseGame::actions` as `Rc<dyn IAction>`.
pub trait IAction: Any {
    /// C#: Actions/IAction.cs:5
    fn execute(&self, game: &Rc<BaseGame>, tick: i64);
    /// C#: Actions/IAction.cs:7
    fn is_finished(&self, tick: i64) -> bool;
}
