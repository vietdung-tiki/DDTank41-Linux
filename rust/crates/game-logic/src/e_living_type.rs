//! C#: Game.Logic/eLivingType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eLivingType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ELivingType(pub i32);

impl ELivingType {
    pub const Living: Self = Self(0);
    pub const ClearEnemy: Self = Self(1);
    pub const SimpleNpc1: Self = Self(2);
    pub const SimpleNpc: Self = Self(3);
    pub const SimpleBoss1: Self = Self(4);
    pub const SimpleBoss: Self = Self(5);
    pub const BossSpecialDie: Self = Self(6);
}
