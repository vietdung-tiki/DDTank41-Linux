//! PlayerBussiness's character lookups (Bussiness/PlayerBussiness.cs): InitPlayerInfo and the
//! GetUserSingleBy* readers, shared by Tank.Web and GameAdmin.Web.

use anyhow::{bail, Result};
use chrono::Local;

use crate::{Db, DbName, P, R};

/// SqlDataProvider/Data/PlayerInfo.cs: the members the ported callers read.
#[derive(Debug, Clone, Default)]
pub struct PlayerInfo {
    pub id: i32,
    pub user_name: Option<String>,
    pub nick_name: String,
    pub grade: i32,
    pub repute: i32,
    pub sex: bool,
    pub win: i32,
    pub total: i32,
    pub escape: i32,
    pub consortia_name: Option<String>,
    pub rename: bool,
    pub type_vip: i32,
    pub vip_level: i32,
    pub consortia_rename: bool,
    pub chairman_name: Option<String>,
    pub is_first: i32,
    pub consortia_id: i32,
    pub duty_name: Option<String>,
    pub gp: i32,
    pub style: String,
    pub gold: i32,
    pub colors: String,
    pub attack: i32,
    pub defence: i32,
    pub agility: i32,
    pub luck: i32,
    pub hide: i32,
    pub offer: i32,
    pub skin: Option<String>,
    pub repute_offer: i32,
    pub consortia_honor: i32,
    pub consortia_level: i32,
    pub consortia_repute: i32,
    pub money: i32,
    pub money_lock: i32,
    pub anti_addiction: i32,
    pub is_married: bool,
    pub spouse_id: i32,
    pub spouse_name: Option<String>,
    pub marry_info_id: i32,
    pub is_created_marry_room: bool,
    pub is_got_ring: bool,
    pub nimbus: i32,
    pub fight_power: i32,
    pub answer_site: i32,
    pub weakless_guild_progress_str: Option<String>,
}

/// Columns InitPlayerInfo casts directly ((int)reader["X"]...): a NULL there throws.
const STRICT_COLUMNS: &[&str] = &[
    "Password", "IsConsortia", "Agility", "Attack", "hp", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck", "Money",
    "NickName", "Sex", "State", "Hide", "Repute", "Offer", "Win", "Total", "Escape", "IsBanChat", "ReputeOffer", "ConsortiaRepute",
    "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor", "RichesOffer", "RichesRob", "AntiAddiction", "DutyLevel",
    "Right", "AddDayGP", "AddDayOffer", "AddWeekGP", "AddWeekOffer", "ConsortiaRiches", "CheckCount", "IsMarried", "SpouseID",
    "MarryInfoID", "IsCreatedMarryRoom", "DayLoginCount", "SelfMarryRoomID", "IsGotRing", "Rename", "ConsortiaRename", "IsFirst",
    "Nimbus", "LastAward", "GiftToken", "QuestSite", "FightPower", "LastFindDate", "AnswerSite", "Medal", "ChatCount",
    "SpaPubGoldRoomLimit", "LastSpaDate", "FightLabPermission", "SpaPubMoneyRoomLimit", "IsInSpaPubGoldToday", "IsInSpaPubMoneyToday",
    "AchievementPoint", "LastWeekly", "LastWeeklyVersion", "BadgeID", "typeVIP", "VIPLevel", "VIPExp", "VIPExpireDay",
    "VIPNextLevelDaysNeeded", "LastVIPPackTime", "CanTakeVipReward", "WeaklessGuildProgressStr", "IsOldPlayer", "LastDate", "VIPLastDate",
    "Score", "OptionOnOff", "isOldPlayerHasValidEquitAtLogin", "badLuckNumber", "OnlineTime", "luckyNum", "lastLuckyNumDate",
    "lastLuckNum", "IsShowConsortia", "NewDay", "Honor", "BoxGetDate", "AlreadyGetBox", "BoxProgression", "GetBoxLevel", "IsRecharged",
    "IsGetAward", "apprenticeshipState", "masterID", "graduatesCount", "evolutionGrade", "evolutionExp", "hardCurrency", "EliteScore",
    "LastGetEgg", "IsFistGetPet", "LastRefreshPet", "petScore", "accumulativeLoginDays", "accumulativeAwardDays", "honorId",
    "damageScores", "totemId", "myHonor", "MaxBuyHonor", "necklaceExp", "necklaceExpAdd",
];

/// Columns read with a null check or ToString(): they must exist but may be NULL.
const LENIENT_COLUMNS: &[&str] = &[
    "Colors", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "SpouseName", "PasswordTwo", "PvePermission",
    "PasswordQuestion1", "PasswordQuestion2", "masterOrApprentices", "honourOfMaster", "freezesDate", "charmGP",
    "ShopFinallyGottenTime", "MoneyLock",
];

/// PlayerBussiness.InitPlayerInfo (Bussiness/PlayerBussiness.cs:3659): fails where the C# casts would throw.
pub fn init_player_info(r: &R) -> Result<PlayerInfo> {
    for c in STRICT_COLUMNS {
        if !r.has(c) || r.is_null(c) {
            bail!("InitPlayerInfo: column {c} is missing or NULL");
        }
    }
    for c in LENIENT_COLUMNS {
        if !r.has(c) {
            bail!("InitPlayerInfo: column {c} is missing");
        }
    }
    if r.dt("LastFindDate").date() == Local::now().date_naive() && (!r.has("FailedPasswordAttemptCount") || r.is_null("FailedPasswordAttemptCount")) {
        bail!("InitPlayerInfo: FailedPasswordAttemptCount is NULL");
    }
    Ok(PlayerInfo {
        id: r.i32("UserID"),
        user_name: Some(r.str("UserName")),
        nick_name: r.str("NickName"),
        grade: r.i32("Grade"),
        repute: r.i32("Repute"),
        sex: r.bool("Sex"),
        win: r.i32("Win"),
        total: r.i32("Total"),
        escape: r.i32("Escape"),
        consortia_name: Some(r.str("ConsortiaName")),
        rename: r.bool("Rename"),
        type_vip: r.i32("typeVIP"),
        vip_level: r.i32("VIPLevel"),
        consortia_rename: r.bool("ConsortiaRename"),
        chairman_name: Some(r.str("ChairmanName")),
        is_first: r.i32("IsFirst"),
        consortia_id: r.i32("ConsortiaID"),
        duty_name: Some(r.str("DutyName")),
        gp: r.i32("GP"),
        style: r.str("Style"),
        gold: r.i32("Gold"),
        colors: r.str("Colors"),
        attack: r.i32("Attack"),
        defence: r.i32("Defence"),
        agility: r.i32("Agility"),
        luck: r.i32("Luck"),
        hide: r.i32("Hide"),
        offer: r.i32("Offer"),
        skin: Some(r.str("Skin")),
        repute_offer: r.i32("ReputeOffer"),
        consortia_honor: r.i32("ConsortiaHonor"),
        consortia_level: r.i32("ConsortiaLevel"),
        consortia_repute: r.i32("ConsortiaRepute"),
        money: r.i32("Money"),
        money_lock: if r.is_null("MoneyLock") { 0 } else { r.i32("MoneyLock") },
        anti_addiction: r.i32("AntiAddiction"),
        is_married: r.bool("IsMarried"),
        spouse_id: r.i32("SpouseID"),
        spouse_name: Some(r.str("SpouseName")),
        marry_info_id: r.i32("MarryInfoID"),
        is_created_marry_room: r.bool("IsCreatedMarryRoom"),
        is_got_ring: r.bool("IsGotRing"),
        nimbus: r.i32("Nimbus"),
        fight_power: r.i32("FightPower"),
        answer_site: r.i32("AnswerSite"),
        weakless_guild_progress_str: Some(r.str("WeaklessGuildProgressStr")),
    })
}

/// A procedure returning players read with InitPlayerInfo. `Err` where GetReader failed (the C#
/// then dereferences a null reader); rows after one that fails to read are dropped with the error.
pub async fn read_players(db: &Db, proc_: &str, params: &[(&str, P)]) -> Result<(Vec<PlayerInfo>, Option<anyhow::Error>)> {
    let rows = db.call(DbName::Player, proc_, params).await?;
    let mut out = Vec::new();
    for r in rows.rows() {
        match init_player_info(r) {
            Ok(p) => out.push(p),
            Err(e) => return Ok((out, Some(e))),
        }
    }
    Ok((out, None))
}

/// PlayerBussiness.GetUserSingleByNickName (Bussiness/PlayerBussiness.cs:3250; rethrows any error).
pub async fn get_user_single_by_nick_name(db: &Db, nick: &str) -> Result<Option<PlayerInfo>> {
    let rows = db.call(DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", nick.into())]).await?;
    match rows.rows().first() {
        Some(r) => Ok(Some(init_player_info(r)?)),
        None => Ok(None),
    }
}

/// PlayerBussiness.GetUserSingleByUserName (Bussiness/PlayerBussiness.cs:3313; errors give null).
pub async fn get_user_single_by_user_name(db: &Db, user: &str) -> Option<PlayerInfo> {
    match read_players(db, "SP_Users_SingleByUserName", &[("@UserName", user.into())]).await {
        Ok((list, _)) => list.into_iter().next(),
        Err(e) => {
            tracing::error!("GetUserSingleByUserName: {e:#}");
            None
        }
    }
}

/// PlayerBussiness.GetUserSingleByUserID (Bussiness/PlayerBussiness.cs:3280): errors (and a row
/// InitPlayerInfo cannot read) give null.
pub async fn get_user_single_by_user_id(db: &Db, user_id: i32) -> Option<PlayerInfo> {
    match read_players(db, "SP_Users_SingleByUserID", &[("@UserID", user_id.into())]).await {
        Ok((list, err)) => {
            if let Some(e) = err {
                tracing::error!("Init: {e:#}");
            }
            list.into_iter().next()
        }
        Err(e) => {
            tracing::error!("Init: {e:#}");
            None
        }
    }
}
