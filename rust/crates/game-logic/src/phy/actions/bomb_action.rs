//! C#: Game.Logic/Phy/Actions/BombAction.cs (complete).

use crate::prelude::*;

/// C#: Phy/Actions/BombAction.cs:5 (a plain record: stored by value in `SimpleBomb::actions`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BombAction {
    /// C#: 7
    pub param1: i32,
    /// C#: 9
    pub param2: i32,
    /// C#: 11
    pub param3: i32,
    /// C#: 13
    pub param4: i32,
    /// C#: 15
    pub time: f32,
    /// C#: 17 (`(int)ActionType`)
    pub type_: i32,
}

impl BombAction {
    /// C#: Phy/Actions/BombAction.cs:21
    pub fn new(time: f32, type_: ActionType, para1: i32, para2: i32, para3: i32, para4: i32) -> Self {
        BombAction { param1: para1, param2: para2, param3: para3, param4: para4, time, type_: type_.0 }
    }
    /// C#: Phy/Actions/BombAction.cs:19 `(int)Math.Round(Time * 1000f)` (float product, banker's rounding)
    pub fn time_int(&self) -> i32 {
        crate::cast::to_i32(((self.time * 1000f32) as f64).round_ties_even())
    }
}
