//! C#: SqlDataProvider/eGameView.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: SqlDataProvider/eGameView.cs:1
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EGameView(pub i32);

impl EGameView {
    pub const BatleTypeGet: Self = Self(0);
    pub const beadTypeGet: Self = Self(4);
    pub const BlessTypeGet: Self = Self(11);
    pub const CaddyTypeGet: Self = Self(3);
    pub const celebrationTypeGet: Self = Self(14);
    pub const dungeonTypeGet: Self = Self(1);
    pub const GiftTypeGet: Self = Self(5);
    pub const OtherTypeGet: Self = Self(-1);
    pub const RouletteTypeGet: Self = Self(2);
}
