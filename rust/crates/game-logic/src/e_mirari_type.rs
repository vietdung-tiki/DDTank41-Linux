//! C#: Game.Logic/eMirariType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eMirariType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EMirariType(pub i32);

impl EMirariType {
    pub const Attack: Self = Self(13);
    pub const Defend: Self = Self(6);
    pub const Defense: Self = Self(14);
    pub const DisenableFly: Self = Self(8);
    pub const Firing: Self = Self(2);
    pub const LimitMaxForce: Self = Self(9);
    pub const LockAngl: Self = Self(3);
    pub const Lockstate: Self = Self(1000);
    pub const NoHole: Self = Self(5);
    pub const ReduceStrength: Self = Self(12);
    pub const ResolveHurt: Self = Self(10);
    pub const ReversePlayer: Self = Self(11);
    pub const Targeting: Self = Self(7);
    pub const Tired: Self = Self(1);
    pub const Trungdoc: Self = Self(28);
    pub const Weakness: Self = Self(4);
    pub const Damage: Self = Self(29);
    pub const Guard: Self = Self(30);
}
