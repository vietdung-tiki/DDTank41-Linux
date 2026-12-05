//! C#: Game.Logic/Phy/Object/BombType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Phy/Object/BombType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct BombType(pub i32);

impl BombType {
    pub const Normal: Self = Self(0);
    pub const FORZEN: Self = Self(1);
    pub const FLY: Self = Self(2);
    pub const CURE: Self = Self(3);
    pub const WORLDCUP: Self = Self(30);
    pub const CATCHINSECT: Self = Self(31);
}
