//! C#: Game.Logic/Phy/Actions/ActionType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Phy/Actions/ActionType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ActionType(pub i32);

impl ActionType {
    pub const NULLSHOOT: Self = Self(-1);
    pub const PICK: Self = Self(1);
    pub const BOMB: Self = Self(2);
    pub const START_MOVE: Self = Self(3);
    pub const FLY_OUT: Self = Self(4);
    pub const KILL_PLAYER: Self = Self(5);
    pub const TRANSLATE: Self = Self(6);
    pub const FORZEN: Self = Self(7);
    pub const CHANGE_SPEED: Self = Self(8);
    pub const UNFORZEN: Self = Self(9);
    pub const DANDER: Self = Self(10);
    pub const CURE: Self = Self(11);
    pub const DEFENCE: Self = Self(12);
    pub const UNANGLE: Self = Self(13);
    pub const DO_ACTION: Self = Self(14);
    pub const PLAYBUFFER: Self = Self(15);
    pub const Laser: Self = Self(16);
    pub const BOMBED: Self = Self(17);
    pub const PUP: Self = Self(18);
    pub const AUP: Self = Self(19);
    pub const PET: Self = Self(20);
}
