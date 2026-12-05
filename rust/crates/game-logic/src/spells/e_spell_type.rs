//! C#: Game.Logic/Spells/eSpellType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Spells/eSpellType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ESpellType(pub i32);

impl ESpellType {
    pub const _Count: Self = Self(0);
    pub const ABOMB: Self = Self(10);
    pub const ADD_LIFE: Self = Self(1);
    pub const ADDATTACK: Self = Self(14);
    pub const ADDBALL: Self = Self(15);
    pub const ADDWOUND: Self = Self(13);
    pub const ATTACKUP: Self = Self(11);
    pub const BECKON: Self = Self(6);
    pub const BREACHDEFENCE: Self = Self(8);
    pub const CARRY: Self = Self(5);
    pub const FROST: Self = Self(2);
    pub const HIDE: Self = Self(3);
    pub const INVINCIBLY: Self = Self(4);
    pub const NOHOLE: Self = Self(9);
    pub const SEAL: Self = Self(30);
    pub const SHOOTSTRAIGHT: Self = Self(12);
    pub const STUNT: Self = Self(20);
    pub const VANE: Self = Self(7);
}
