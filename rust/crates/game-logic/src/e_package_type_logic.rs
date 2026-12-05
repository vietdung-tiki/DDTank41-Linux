//! C#: Game.Logic/ePackageTypeLogic.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: ePackageTypeLogic.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EPackageTypeLogic(pub i32);

impl EPackageTypeLogic {
    pub const BUFF_OBTAIN: Self = Self(186);
    pub const GAME_CMD: Self = Self(91);
    pub const GAME_MISSION_START: Self = Self(82);
    pub const GAME_ROOM: Self = Self(94);
    pub const GAME_ROOM_REMOVEPLAYER: Self = Self(5);
    pub const SYS_MESSAGE: Self = Self(3);
}
