//! C#: Game.Logic/PlayerConfig.cs
//! A mutable bag shared as `Rc<PlayerConfig>`: one `Cell` per C# property/field.

use crate::prelude::*;

/// C#: PlayerConfig.cs:9
#[derive(Debug, Default)]
pub struct PlayerConfig {
    /// C#: 13
    pub is_add_turn: Cell<bool>,
    /// C#: 20
    pub is_moving: Cell<bool>,
}

impl PlayerConfig {
    /// C#: PlayerConfig.cs:26 `PlayerConfig()`
    pub fn new() -> Self {
        PlayerConfig { is_add_turn: Cell::new(false), is_moving: Cell::new(true) }
    }
}
