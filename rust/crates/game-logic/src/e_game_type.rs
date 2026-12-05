//! C#: Game.Logic/eGameType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eGameType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EGameType(pub i32);

impl EGameType {
    pub const ALL: Self = Self(4);
    pub const BattleGame: Self = Self(20);
    pub const Boss: Self = Self(3);
    pub const ConsortiaBattle: Self = Self(19);
    pub const ConsortiaBoss: Self = Self(17);
    pub const Dungeon: Self = Self(7);
    pub const Encounter: Self = Self(16);
    pub const Exploration: Self = Self(5);
    pub const FightLab: Self = Self(8);
    pub const Free: Self = Self(0);
    pub const Freshman: Self = Self(10);
    pub const Guild: Self = Self(1);
    pub const Labyrinth: Self = Self(15);
    pub const EliteGameScore: Self = Self(12);
    pub const EliteGameChampion: Self = Self(13);
    pub const Training: Self = Self(2);
    pub const FightLib: Self = Self(8);
    pub const matchNpc: Self = Self(9);
    pub const ScoreLeage: Self = Self(12);
    pub const SevenDouble: Self = Self(31);
    pub const WordBoss: Self = Self(14);
    pub const GuildLeageRank: Self = Self(13);
    pub const Lanbyrinth: Self = Self(15);
    pub const CampBattleModelPve: Self = Self(24);
    pub const CampBattleModelPvp: Self = Self(23);
    pub const FightFootballTime: Self = Self(30);
    pub const RingStation: Self = Self(26);
}
