//! C#: Bussiness/Protocol/eDropType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Bussiness/Protocol/eDropType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EDropType(pub i32);

impl EDropType {
    pub const Answer: Self = Self(10);
    pub const Boss: Self = Self(4);
    pub const Box: Self = Self(2);
    pub const Cards: Self = Self(1);
    pub const Copy: Self = Self(5);
    pub const Fire: Self = Self(8);
    pub const NPC: Self = Self(3);
    pub const PveQuests: Self = Self(9);
    pub const PvpQuests: Self = Self(7);
    pub const Retrieve: Self = Self(11);
    pub const Special: Self = Self(6);
    pub const Trminhpc: Self = Self(13);
    pub const FightLab: Self = Self(14);
}
