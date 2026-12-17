//! C#: Game.Logic/AI/APVEGameControl.cs (complete).

use crate::prelude::*;

/// C#: AI/APVEGameControl.cs:3 fields of `abstract class APVEGameControl`.
#[derive(Default)]
pub struct APVEGameControlData {
    /// C#: APVEGameControl.cs:5 m_game (a PVEGame; `Weak`: the game owns its game AI)
    pub game: RefCell<Option<Weak<BaseGame>>>,
}

impl APVEGameControlData {
    /// C#: APVEGameControl.cs:7 property `Game` (get). None = C# null.
    pub fn game(&self) -> Option<Rc<BaseGame>> {
        self.game.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: APVEGameControl.cs:7 property `Game` (set)
    pub fn set_game(&self, value: Option<&Rc<BaseGame>>) {
        *self.game.borrow_mut() = value.map(Rc::downgrade);
    }
}

/// C#: AI/APVEGameControl.cs:3 `abstract class APVEGameControl`. Provided methods = C# base bodies.
pub trait APVEGameControl: Any {
    fn control(&self) -> &APVEGameControlData;

    /// `Game` (get).
    fn game(&self) -> Option<Rc<BaseGame>> {
        self.control().game()
    }

    /// C#: APVEGameControl.cs:19
    fn calculate_score_grade(&self, score: i32) -> i32 {
        0
    }
    /// C#: APVEGameControl.cs:24
    fn dispose(&self) {}
    /// C#: APVEGameControl.cs:28
    fn on_created(&self) {}
    /// C#: APVEGameControl.cs:32
    fn on_game_over_all_session(&self) {}
    /// C#: APVEGameControl.cs:36
    fn on_prepated(&self) {}
}
