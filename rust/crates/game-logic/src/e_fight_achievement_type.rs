//! C#: Game.Logic/eFightAchievementType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eFightAchievementType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EFightAchievementType(pub i32);

impl EFightAchievementType {
    pub const EmperorOfPlayingBack: Self = Self(1);
    pub const SuperMansNuclearExplosion: Self = Self(2);
    pub const GodOfPrecision: Self = Self(3);
    pub const CharacterExplosion: Self = Self(4);
    pub const AcrobatMaster: Self = Self(5);
    pub const IgnoreArmor: Self = Self(6);
    pub const ExpertInStrokes: Self = Self(7);
    pub const AccurateAttack: Self = Self(8);
}
