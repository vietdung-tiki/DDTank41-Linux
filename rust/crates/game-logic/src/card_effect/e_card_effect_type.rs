//! C#: Game.Logic/CardEffect/eCardEffectType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: CardEffect/eCardEffectType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ECardEffectType(pub i32);

impl ECardEffectType {
    pub const AntCave: Self = Self(0);
    pub const GuluKingdom2: Self = Self(1);
    pub const GuluKingdom4: Self = Self(2);
    pub const EvilTribe3: Self = Self(3);
    pub const EvilTribe5: Self = Self(4);
    pub const ShadowDevil2: Self = Self(5);
    pub const ShadowDevil4: Self = Self(6);
    pub const FourArtifacts2: Self = Self(7);
    pub const FourArtifacts4: Self = Self(8);
    pub const Goblin2: Self = Self(9);
    pub const Goblin4: Self = Self(10);
    pub const Goblin5: Self = Self(11);
    pub const RunRunChicken2: Self = Self(12);
    pub const RunRunChicken4: Self = Self(13);
    pub const GuluSportsMeeting2: Self = Self(14);
    pub const GuluSportsMeeting4: Self = Self(15);
    pub const GuluSportsMeeting5: Self = Self(16);
    pub const FiveGodSoldier2: Self = Self(17);
    pub const FiveGodSoldier5: Self = Self(18);
    pub const TimeVortex3: Self = Self(19);
    pub const TimeVortex5: Self = Self(20);
    pub const WarriorsArena3: Self = Self(21);
    pub const WarriorsArena5: Self = Self(22);
    pub const PioneerDeck: Self = Self(23);
    pub const WeaponMasterDeck: Self = Self(24);
    pub const DivineDeck: Self = Self(25);
    pub const LuckyDeck: Self = Self(26);
    pub const HappinessDeck: Self = Self(27);
    pub const LegendaryWeaponDeck: Self = Self(28);
    pub const AresDeck: Self = Self(29);
}
