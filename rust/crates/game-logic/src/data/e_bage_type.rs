//! C#: SqlDataProvider/eBageType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: SqlDataProvider/eBageType.cs:1
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EBageType(pub i32);

impl EBageType {
    pub const BeadBag: Self = Self(21);
    pub const CaddyBag: Self = Self(5);
    pub const Consortia: Self = Self(11);
    pub const FarmBag: Self = Self(13);
    pub const Vegetable: Self = Self(14);
    pub const EquipBag: Self = Self(0);
    pub const FightBag: Self = Self(3);
    pub const Food: Self = Self(34);
    pub const FoodOld: Self = Self(32);
    pub const MagicStone: Self = Self(41);
    pub const PetEgg: Self = Self(35);
    pub const PropBag: Self = Self(1);
    pub const Store: Self = Self(12);
    pub const Card: Self = Self(15);
    pub const TaskBag: Self = Self(2);
    pub const TempBag: Self = Self(4);
    pub const BankBag: Self = Self(51);
}
