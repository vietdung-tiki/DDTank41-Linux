//! C#: Game.Logic/eRoomType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: eRoomType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ERoomType(pub i32);

impl ERoomType {
    pub const Match: Self = Self(0);
    pub const Freedom: Self = Self(1);
    pub const Exploration: Self = Self(2);
    pub const Boss: Self = Self(3);
    pub const Dungeon: Self = Self(4);
    pub const FightLab: Self = Self(5);
    pub const Freshman: Self = Self(10);
    pub const Academy: Self = Self(11);
    pub const EliteGameScore: Self = Self(12);
    pub const EliteGameChampion: Self = Self(13);
    pub const Labyrinth: Self = Self(15);
    pub const FightGround: Self = Self(18);
    pub const CoupleBoss: Self = Self(20);
    pub const ActivityDungeon: Self = Self(21);
    pub const TransnationalFight: Self = Self(22);
    pub const SpecialActivityDungeon: Self = Self(23);
    pub const CatchBeast: Self = Self(26);
    pub const Encounter: Self = Self(27);
    pub const FightFootballTime: Self = Self(30);
    pub const WordBossFight: Self = Self(14);
    pub const ConsortiaBoss: Self = Self(17);
    pub const AcademyDungeon: Self = Self(18);
    pub const ScoreLeage: Self = Self(19);
    pub const GuildLeageRank: Self = Self(20);
    pub const Christmas: Self = Self(40);
    pub const BattleRoom: Self = Self(3);
    pub const ConsortiaBattle: Self = Self(19);
    pub const CampBattleBattle: Self = Self(20);
}
