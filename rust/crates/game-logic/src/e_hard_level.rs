//! C#: Game.Logic/eHardLevel.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eHardLevel.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EHardLevel(pub i32);

impl EHardLevel {
    pub const Easy: Self = Self(0);
    pub const Normal: Self = Self(1);
    pub const Hard: Self = Self(2);
    pub const Terror: Self = Self(3);
    pub const Epic: Self = Self(4);
    pub const Simple: Self = Self(5);
}
