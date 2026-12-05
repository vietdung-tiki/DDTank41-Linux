//! C#: Game.Logic/Phy/Actions/PetActionType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Phy/Actions/PetActionType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct PetActionType(pub i32);

impl PetActionType {
    pub const BOMB: Self = Self(2);
    pub const CURE: Self = Self(11);
    pub const CHANGE_SPEED: Self = Self(8);
    pub const DANDER: Self = Self(10);
    pub const DEFENCE: Self = Self(12);
    pub const FLY_OUT: Self = Self(4);
    pub const FORZEN: Self = Self(7);
    pub const KILL_PLAYER: Self = Self(5);
    pub const PICK: Self = Self(1);
    pub const PLAYMOVIE: Self = Self(14);
    pub const START_MOVE: Self = Self(3);
    pub const TRANSLATE: Self = Self(6);
    pub const UNANGLE: Self = Self(13);
    pub const UNFORZEN: Self = Self(9);
}
