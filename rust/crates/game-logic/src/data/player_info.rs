//! C#: SqlDataProvider/Data/PlayerInfo.cs (only the members the battle code uses).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/PlayerInfo.cs:7
#[derive(Debug, Default)]
pub struct PlayerInfo {
    /// C#: 189 AgiAddPlus
    pub agi_add_plus: Cell<i32>,
    /// C#: 191 AttackAddPlus
    pub attack_add_plus: Cell<i32>,
    /// C#: 193 DameAddPlus
    pub dame_add_plus: Cell<i32>,
    /// C#: 195 DefendAddPlus
    pub defend_add_plus: Cell<i32>,
    /// C#: 197 GuardAddPlus
    pub guard_add_plus: Cell<i32>,
    /// C#: 199 HpAddPlus
    pub hp_add_plus: Cell<i32>,
    /// C#: 201 LuckAddPlus
    pub luck_add_plus: Cell<i32>,
    /// C#: 269 ReduceDamePlus
    pub reduce_dame_plus: Cell<i32>,
    /// C#: 271 StrengthEnchance
    pub strength_enchance: Cell<i32>,
    /// C#: 370 AchievementPoint
    pub achievement_point: Cell<i32>,
    /// C#: 430 Agility
    pub agility: Cell<i32>,
    /// C#: 493 Attack
    pub attack: Cell<i32>,
    /// C#: 506 badgeID
    pub badge_id: Cell<i32>,
    /// C#: 592 Colors
    pub colors: RefCell<String>,
    /// C#: 609 ConsortiaID
    pub consortia_id: Cell<i32>,
    /// C#: 626 ConsortiaLevel
    pub consortia_level: Cell<i32>,
    /// C#: 628 ConsortiaName
    pub consortia_name: RefCell<String>,
    /// C#: 656 ConsortiaRepute
    pub consortia_repute: Cell<i32>,
    /// C#: 728 Defence
    pub defence: Cell<i32>,
    /// C#: 795 FightPower
    pub fight_power: Cell<i32>,
    /// C#: 848 GP
    pub gp: Cell<i32>,
    /// C#: 861 Grade
    pub grade: Cell<i32>,
    /// C#: 914 Hide
    pub hide: Cell<i32>,
    /// C#: 939 Honor
    pub honor: RefCell<String>,
    /// C#: 951 hp
    pub hp: Cell<i32>,
    /// C#: 964 ID
    pub id: Cell<i32>,
    /// C#: 989 IsAutoBot
    pub is_auto_bot: Cell<bool>,
    /// C#: 1085 IsMarried
    pub is_married: Cell<bool>,
    /// C#: 1135 IsShowConsortia
    pub is_show_consortia: Cell<bool>,
    /// C#: 1268 Luck
    pub luck: Cell<i32>,
    /// C#: 1322 Money
    pub money: Cell<i32>,
    /// C#: 1347 NickName
    pub nick_name: RefCell<String>,
    /// C#: 1360 Nimbus
    pub nimbus: Cell<i32>,
    /// C#: 1376 Offer
    pub offer: Cell<i32>,
    /// C#: 1575 Repute
    pub repute: Cell<i32>,
    /// C#: 1618 Right
    pub right: Cell<i32>,
    /// C#: 1620 RoomId
    pub room_id: Cell<i32>,
    /// C#: 1650 Sex
    pub sex: Cell<bool>,
    /// C#: 1679 Skin
    pub skin: RefCell<String>,
    /// C#: 1731 SpouseID
    pub spouse_id: Cell<i32>,
    /// C#: 1747 SpouseName
    pub spouse_name: RefCell<String>,
    /// C#: 1763 State
    pub state: Cell<i32>,
    /// C#: 1778 Style
    pub style: RefCell<String>,
    /// C#: 1826 Total
    pub total: Cell<i32>,
    /// C#: 1839 typeVIP
    pub type_vip: Cell<u8>,
    /// C#: 1855 UserName
    pub user_name: RefCell<String>,
    /// C#: 1909 VIPLevel
    pub vip_level: Cell<i32>,
    /// C#: 1988 Win
    pub win: Cell<i32>,
    /// C#: 2027 apprenticeshipState
    pub apprenticeship_state: Cell<i32>,
    /// C#: 2040 masterID
    pub master_id: Cell<i32>,
    /// C#: 2053 masterOrApprentices
    pub master_or_apprentices: RefCell<String>,
    /// C#: 2136 evolutionGrade
    pub evolution_grade: Cell<i32>,
}
// Not used by the battle code, not ported: tempStyle, LastRefreshPet, IsFistGetPet, LastGetEgg, _badgeID, AddDayAchievementPoint, AddDayGP, AddDayGiftGp, AddDayOffer, AddGPLastDate, AddWeekAchievementPoint, AddWeekGP, AddWeekGiftGp, AddWeekOffer, AlreadyGetBox, AnswerSite, AntiAddiction, AntiDate, badLuckNumber, BanChat, BanChatEndDate, BossGuildID, BoxGetDate, CanTakeVipReward, ConsortiaGiftGp, ConsortiaHonor, ConsortiaRename, ConsortiaRiches, ChairmanName, ChatCount, CheckCode, CheckCount, CheckDate, CheckError, DayLoginCount, DutyLevel, DutyName, Escape, ExpendDate, FailedPasswordAttemptCount, FightLabPermission, GameActiveHide, GameActiveStyle, Gold, GiftGp, GiftLevel, GiftToken, HasBagPassword, History, Inviter, IsBanChat, IsConsortia, IsCreatedMarryRoom, IsFirst, IsGotRing, IsInSpaPubGoldToday, IsInSpaPubMoneyToday, IsLocked, IsOldPlayer, isOldPlayerHasValidEquitAtLogin, IsOpenGift, LastAuncherAward, LastAward, LastDate, LastDateSecond, lastLuckNum, lastLuckyNumDate, LastSpaDate, LastVIPPackTime, LastWeekly, LastWeeklyVersion, luckyNum, MarryInfoID, medal, MoneyPlus, OnlineTime, OptionOnOff, Password, PasswordQuest1, PasswordQuest2, PasswordTwo, petScore, QuestSite, PvePermission, Rank, BoxProgression, GetBoxLevel, IsRecharged, IsGetAward, Rename, ReputeOffer, Riches, RichesOffer, RichesRob, Score, SelfMarryRoomID, ShopLevel, SkillLevel, SmithLevel, SpaPubGoldRoomLimit, SpaPubMoneyRoomLimit, MoneyLock, StoreLevel, damageScores, TempInfo, Texp, NewDay, VIPExp, VIPExpireDay, VIPLastDate, VIPNextLevelDaysNeeded, VIPOfflineDays, VIPOnlineDays, weaklessGuildProgress, WeaklessGuildProgressStr, AddWeekLeagueScore, WeekLeagueRanking, graduatesCount, honourOfMaster, freezesDate, _masterOrApprenticesArr, MasterOrApprenticesArr, charmGP, ShopFinallyGottenTime, evolutionExp, hardCurrency, EliteScore, UseOffer, EliteRank, accumulativeLoginDays, accumulativeAwardDays, honorId, totemId, myHonor, MaxBuyHonor, necklaceExp, necklaceExpAdd
