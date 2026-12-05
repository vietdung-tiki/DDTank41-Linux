//! C#: Game.Logic/eWeaponType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eWeaponType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EWeaponType(pub i32);

impl EWeaponType {
    pub const FightFootball: Self = Self(70396);
    pub const FightFootballSetBlueF: Self = Self(13574);
    pub const FightFootballSetBlueM: Self = Self(13572);
    pub const FightFootballSetRedF: Self = Self(13575);
    pub const FightFootballSetRedM: Self = Self(13573);
}
