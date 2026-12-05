//! C#: Game.Logic/Actions/CheckPVPGameStateAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/CheckPVPGameStateAction.cs:6 `class CheckPVPGameStateAction : IAction`
pub struct CheckPVPGameStateAction {
    /// C#: 10 m_isFinished
    pub is_finished: Cell<bool>,
    /// C#: 12 m_tick
    pub tick: Cell<i64>,
}

impl CheckPVPGameStateAction {
    /// C#: Actions/CheckPVPGameStateAction.cs:14 (constructor)
    pub fn new(delay: i32) -> Rc<Self> {
        todo!("C#: Actions/CheckPVPGameStateAction.cs:14")
    }
}

impl IAction for CheckPVPGameStateAction {
    /// C#: Actions/CheckPVPGameStateAction.cs:19
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/CheckPVPGameStateAction.cs:19")
    }
    /// C#: Actions/CheckPVPGameStateAction.cs:67
    fn is_finished(&self, tick: i64) -> bool {
        todo!("C#: Actions/CheckPVPGameStateAction.cs:67")
    }
}

// C#: Actions/CheckPVPGameStateAction.cs:8 static ILog log: not ported (logging / Random -> crate::rnd)
