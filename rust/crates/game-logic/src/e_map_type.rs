//! C#: Game.Logic/eMapType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eMapType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EMapType(pub i32);

impl EMapType {
    pub const Arena: Self = Self(4);
    pub const Duplicate: Self = Self(8);
    pub const Normal: Self = Self(1);
    pub const PairUp: Self = Self(2);
}
