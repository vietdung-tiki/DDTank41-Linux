//! C#: Game.Logic/Phy/Object/SimpleWingBoss.cs (complete).
//!
//! `SimpleWingBoss : SimpleBoss` only adds a constructor and the virtual `StartFalling` (overridden
//! nowhere: no script derives from it). It is modelled as a [`SimpleBoss`] with `wing == true`, so
//! `x is SimpleBoss` stays true for it (`as_simple_boss()`), and `x is SimpleWingBoss` is
//! `as_simple_wing_boss()`.

use crate::prelude::*;

/// C#: SimpleWingBoss.cs:6 (`class SimpleWingBoss : SimpleBoss`): the same Rust type.
pub type SimpleWingBoss = SimpleBoss;

impl SimpleBoss {
    /// C#: Phy/Object/SimpleWingBoss.cs:8 `SimpleWingBoss(int id, BaseGame game, NpcInfo npcInfo, int direction, int type)`
    /// = `base(id, game, npcInfo, direction, type, "")`.
    pub fn new_wing(id: i32, game: &Rc<BaseGame>, npc_info: Option<&'static NpcInfo>, direction: i32, type_: i32) -> Rc<SimpleBoss> {
        SimpleBoss::new_imp(id, game, npc_info, direction, type_, "", true)
    }

    /// C#: Phy/Object/SimpleWingBoss.cs:13 `virtual Point StartFalling(bool direct, int delay, int speed)`.
    /// Only a SimpleWingBoss has it (C# needs the static type), hence the panic on a plain boss.
    pub fn start_falling(&self, direct: bool, delay: i32, speed: i32) -> Point {
        assert!(self.wing, "InvalidCastException: SimpleBoss is not a SimpleWingBoss");
        let mut result = Point::default();
        result.x = self.x();
        result.y = self.y();
        result
    }
}
