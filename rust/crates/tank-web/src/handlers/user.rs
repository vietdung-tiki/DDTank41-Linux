//! Player data and rankings: LoadUserEquip / LoadUserItems / UserGoodsInfo / UserQuestList /
//! LoadUsersSort / luckstaractivityrank, the LoadUserBox and elitematchplayerlist builders, the
//! CelebList ranking builders (csFunction.BuildCeleb*) and StaticsMgr's daily ranking rebuild.

use std::sync::Arc;
use std::time::Duration;

use chrono::{Datelike, Timelike};
use ddt_core::{DbName, El, R};

use crate::app::App;
use crate::ctx::{Ctx, HandlerResult, Resp};
use crate::legacy::{create_compress_xml, now};
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/LoadUserBox.ashx", crate::h!(load_user_box));
    r.add("/Request/LoadUserEquip.ashx", crate::h!(load_user_equip));
    r.add("/Request/LoadUserItems.ashx", crate::h!(load_user_items));
    r.add("/Request/UserGoodsInfo.ashx", crate::h!(user_goods_info));
    r.add("/Request/UserQuestList.ashx", crate::h!(user_quest_list));
    r.add("/Request/LoadUsersSort.ashx", crate::h!(load_users_sort));
    r.add("/Request/AdvanceQuestTime.ashx", crate::h!(advance_quest_time));
    // AdvanceQuestionRead.ashx names Class="Tank.Request.IMListLoad": it is the friend list
    // handler (social area), to be registered there.
    r.add("/Request/luckstaractivityrank.ashx", crate::h!(luckstar_activity_rank));
    r.add("/Request/elitematchplayerlist.ashx", crate::h!(elite_match_player_list));

    r.add("/Request/CelebList/CelebByGpList.ashx", crate::h!(celeb_by_gp_list));
    r.add("/Request/CelebList/CelebByDayGPList.ashx", crate::h!(celeb_by_day_gp_list));
    r.add("/Request/CelebList/CelebByWeekGPList.ashx", crate::h!(celeb_by_week_gp_list));
    r.add("/Request/CelebList/CelebByOfferList.ashx", crate::h!(celeb_by_offer_list));
    r.add("/Request/CelebList/CelebByDayOfferList.ashx", crate::h!(celeb_by_day_offer_list));
    r.add("/Request/CelebList/CelebByWeekOfferList.ashx", crate::h!(celeb_by_week_offer_list));
    r.add("/Request/CelebList/CelebByDayFightPowerList.ashx", crate::h!(celeb_by_day_fight_power_list));
    r.add("/Request/CelebList/CelebByConsortiaRiches.ashx", crate::h!(celeb_by_consortia_riches));
    r.add("/Request/CelebList/CelebByConsortiaDayRiches.ashx", crate::h!(celeb_by_consortia_day_riches));
    r.add("/Request/CelebList/CelebByConsortiaWeekRiches.ashx", crate::h!(celeb_by_consortia_week_riches));
    r.add("/Request/CelebList/CelebByConsortiaHonor.ashx", crate::h!(celeb_by_consortia_honor));
    r.add("/Request/CelebList/CelebByConsortiaDayHonor.ashx", crate::h!(celeb_by_consortia_day_honor));
    r.add("/Request/CelebList/CelebByConsortiaWeekHonor.ashx", crate::h!(celeb_by_consortia_week_honor));
    r.add("/Request/CelebList/CelebByConsortiaLevel.ashx", crate::h!(celeb_by_consortia_level));
    r.add("/Request/CelebList/CelebByDayBestEquip.ashx", crate::h!(celeb_by_day_best_equip));
    r.add("/Request/CelebList/celebbyconsortiafightpower.ashx", crate::h!(celeb_by_consortia_fight_power));
    r.add("/Request/CelebList/CreateAllCeleb.ashx", crate::h!(create_all_celeb));
    // The class of CelebList/UserRankDate.ashx.cs is Tank.Request.UserRankDate, which the
    // top-level UserRankDate.ashx names. CelebList/UserRankDate.ashx names
    // Tank.Request.CelebList.UserRankDate and CelebList/celebbyweekleaguescore.ashx a class that
    // does not exist: the .NET host skips both (404).
    r.add("/Request/UserRankDate.ashx", crate::h!(user_rank_date));
}

// ---------------------------------------------------------------- shared readers

/// True when every column exists and is not NULL: the C# readers unbox these directly
/// (`(int)reader["X"]`), so a NULL or missing column throws there.
fn strict(r: &R, cols: &[&str]) -> bool {
    cols.iter().all(|c| r.has(c) && !r.is_null(c))
}

/// Columns read with `reader["X"] == null ? "" : reader["X"].ToString()` (NULL is fine, a
/// missing column throws).
fn present(r: &R, cols: &[&str]) -> bool {
    cols.iter().all(|c| r.has(c))
}

fn fmt_date(d: &chrono::NaiveDateTime) -> String {
    d.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn today_str() -> String {
    now().format("%Y-%m-%d").to_string()
}

/// `new XElement(...)` for a DB-sourced string property that the C# code never leaves null.
fn s(r: &R, c: &str) -> String {
    r.str(c)
}

/// The fields of PlayerInfo the handlers here write.
#[derive(Default, Clone)]
struct Player {
    id: i32,
    agility: i32,
    attack: i32,
    colors: String,
    skin: String,
    defence: i32,
    gp: i32,
    grade: i32,
    luck: i32,
    hide: i32,
    repute: i32,
    offer: i32,
    nick_name: String,
    user_name: String,
    consortia_name: String,
    consortia_id: i32,
    repute_offer: i32,
    consortia_honor: i32,
    consortia_level: i32,
    consortia_repute: i32,
    store_level: i32,
    shop_level: i32,
    smith_level: i32,
    win: i32,
    total: i32,
    escape: i32,
    sex: bool,
    style: String,
    fight_power: i32,
    type_vip: i32,
    vip_level: i32,
    add_day_gp: i32,
    add_day_offer: i32,
    add_week_gp: i32,
    add_week_offer: i32,
    consortia_riches: i32,
    nimbus: i32,
    achievement_point: i32,
    elite_score: i32,
}

/// Convert.ToByte: throws for values outside 0..=255.
fn to_byte(r: &R, c: &str) -> Option<i32> {
    let v = r.i64(c);
    (0..=255).contains(&v).then_some(v as i32)
}

const PLAYER_STRICT: &[&str] = &[
    "Password", "IsConsortia", "Agility", "Attack", "hp", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck",
    "Money", "NickName", "Sex", "State", "Hide", "Repute", "Offer", "Win", "Total", "Escape", "IsBanChat", "ReputeOffer",
    "ConsortiaRepute", "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor", "RichesOffer", "RichesRob",
    "AntiAddiction", "DutyLevel", "Right", "AddDayGP", "AddDayOffer", "AddWeekGP", "AddWeekOffer", "ConsortiaRiches",
    "CheckCount", "IsMarried", "SpouseID", "MarryInfoID", "IsCreatedMarryRoom", "DayLoginCount", "SelfMarryRoomID", "IsGotRing",
    "Rename", "ConsortiaRename", "IsFirst", "Nimbus", "LastAward", "GiftToken", "QuestSite", "FightPower", "LastFindDate",
    "AnswerSite", "Medal", "ChatCount", "SpaPubGoldRoomLimit", "LastSpaDate", "FightLabPermission", "SpaPubMoneyRoomLimit",
    "IsInSpaPubGoldToday", "IsInSpaPubMoneyToday", "AchievementPoint", "LastWeekly", "LastWeeklyVersion", "BadgeID", "typeVIP",
    "VIPLevel", "VIPExp", "VIPExpireDay", "VIPNextLevelDaysNeeded", "LastVIPPackTime", "CanTakeVipReward",
    "WeaklessGuildProgressStr", "IsOldPlayer", "LastDate", "VIPLastDate", "Score", "OptionOnOff",
    "isOldPlayerHasValidEquitAtLogin", "badLuckNumber", "OnlineTime", "luckyNum", "lastLuckyNumDate", "lastLuckNum",
    "IsShowConsortia", "NewDay", "Honor", "BoxGetDate", "AlreadyGetBox", "BoxProgression", "GetBoxLevel", "IsRecharged",
    "IsGetAward", "apprenticeshipState", "masterID", "graduatesCount", "evolutionGrade", "evolutionExp", "hardCurrency",
    "EliteScore", "LastGetEgg", "IsFistGetPet", "LastRefreshPet", "petScore", "accumulativeLoginDays", "accumulativeAwardDays",
    "honorId", "damageScores", "totemId", "myHonor", "MaxBuyHonor", "necklaceExp", "necklaceExpAdd",
];

const PLAYER_PRESENT: &[&str] = &[
    "Colors", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "SpouseName", "PasswordTwo",
    "PvePermission", "PasswordQuestion1", "PasswordQuestion2", "masterOrApprentices", "honourOfMaster", "freezesDate", "charmGP",
    "ShopFinallyGottenTime", "MoneyLock",
];

/// PlayerBussiness.InitPlayerInfo (None where it would throw).
fn init_player_info(r: &R) -> Option<Player> {
    if !strict(r, PLAYER_STRICT) || !present(r, PLAYER_PRESENT) {
        return None;
    }
    if r.dt("LastFindDate") == now().date().and_hms_opt(0, 0, 0)? && !strict(r, &["FailedPasswordAttemptCount"]) {
        return None;
    }
    Some(Player {
        id: r.i32("UserID"),
        agility: r.i32("Agility"),
        attack: r.i32("Attack"),
        colors: s(r, "Colors"),
        skin: s(r, "Skin"),
        defence: r.i32("Defence"),
        gp: r.i32("GP"),
        grade: r.i32("Grade"),
        luck: r.i32("Luck"),
        hide: r.i32("Hide"),
        repute: r.i32("Repute"),
        offer: r.i32("Offer"),
        nick_name: s(r, "NickName"),
        user_name: s(r, "UserName"),
        consortia_name: s(r, "ConsortiaName"),
        consortia_id: r.i32("ConsortiaID"),
        repute_offer: r.i32("ReputeOffer"),
        consortia_honor: r.i32("ConsortiaHonor"),
        consortia_level: r.i32("ConsortiaLevel"),
        consortia_repute: r.i32("ConsortiaRepute"),
        store_level: r.i32("StoreLevel"),
        shop_level: r.i32("ShopLevel"),
        smith_level: r.i32("SmithLevel"),
        win: r.i32("Win"),
        total: r.i32("Total"),
        escape: r.i32("Escape"),
        sex: r.bool("Sex"),
        style: s(r, "Style"),
        fight_power: r.i32("FightPower"),
        type_vip: to_byte(r, "typeVIP")?,
        vip_level: r.i32("VIPLevel"),
        add_day_gp: r.i32("AddDayGP"),
        add_day_offer: r.i32("AddDayOffer"),
        add_week_gp: r.i32("AddWeekGP"),
        add_week_offer: r.i32("AddWeekOffer"),
        consortia_riches: r.i32("ConsortiaRiches"),
        nimbus: r.i32("Nimbus"),
        achievement_point: r.i32("AchievementPoint"),
        elite_score: r.i32("EliteScore"),
    })
}

/// PlayerBussiness.GetUserSingleByUserID: null on any error.
async fn get_user_single_by_user_id(app: &App, user_id: i32) -> Option<Player> {
    match app.db.call(DbName::Player, "SP_Users_SingleByUserID", &[("@UserID", user_id.into())]).await {
        Ok(res) => res.rows().first().and_then(init_player_info),
        Err(e) => {
            tracing::error!("GetUserSingleByUserID: {e:#}");
            None
        }
    }
}

const PAGE_STRICT: &[&str] = &[
    "Agility", "Attack", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck", "Money", "Sex", "State", "Hide",
    "Repute", "Offer", "IsBanChat", "ReputeOffer", "ConsortiaRepute", "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel",
    "ConsortiaHonor", "RichesOffer", "RichesRob", "DutyLevel", "Right", "Win", "Total", "Escape", "AddDayGP", "AddDayOffer",
    "AddWeekGP", "AddWeekOffer", "ConsortiaRiches", "CheckCount", "Nimbus", "GiftToken", "QuestSite", "FightPower",
    "AchievementPoint", "Honor", "IsShowConsortia", "OptionOnOff", "badgeID", "EliteScore", "apprenticeshipState", "masterID",
    "graduatesCount", "IsMarried", "typeVIP", "VIPLevel", "SpouseID",
];

const PAGE_PRESENT: &[&str] = &[
    "Colors", "NickName", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "PvePermission",
    "FightLabPermission", "masterOrApprentices", "honourOfMaster", "SpouseName",
];

fn page_player(r: &R) -> Option<Player> {
    if !strict(r, PAGE_STRICT) || !present(r, PAGE_PRESENT) {
        return None;
    }
    Some(Player {
        id: r.i32("UserID"),
        agility: r.i32("Agility"),
        attack: r.i32("Attack"),
        colors: s(r, "Colors"),
        skin: s(r, "Skin"),
        defence: r.i32("Defence"),
        gp: r.i32("GP"),
        grade: r.i32("Grade"),
        luck: r.i32("Luck"),
        hide: r.i32("Hide"),
        repute: r.i32("Repute"),
        offer: r.i32("Offer"),
        nick_name: s(r, "NickName"),
        user_name: s(r, "UserName"),
        consortia_name: s(r, "ConsortiaName"),
        consortia_id: r.i32("ConsortiaID"),
        repute_offer: r.i32("ReputeOffer"),
        consortia_honor: r.i32("ConsortiaHonor"),
        consortia_level: r.i32("ConsortiaLevel"),
        consortia_repute: r.i32("ConsortiaRepute"),
        store_level: r.i32("StoreLevel"),
        shop_level: r.i32("ShopLevel"),
        smith_level: r.i32("SmithLevel"),
        win: r.i32("Win"),
        total: r.i32("Total"),
        escape: r.i32("Escape"),
        sex: r.bool("Sex"),
        style: s(r, "Style"),
        fight_power: r.i32("FightPower"),
        type_vip: to_byte(r, "typeVIP")?,
        vip_level: r.i32("VIPLevel"),
        add_day_gp: r.i32("AddDayGP"),
        add_day_offer: r.i32("AddDayOffer"),
        add_week_gp: r.i32("AddWeekGP"),
        add_week_offer: r.i32("AddWeekOffer"),
        consortia_riches: r.i32("ConsortiaRiches"),
        nimbus: r.i32("Nimbus"),
        achievement_point: r.i32("AchievementPoint"),
        elite_score: r.i32("EliteScore"),
    })
}

/// BaseBussiness.GetPage (SP_CustomPage): rows and @TotalRow; an empty table on error.
async fn get_page(
    app: &App,
    db: DbName,
    query: &str,
    where_: &str,
    page: i32,
    size: i32,
    order: &str,
    key: &str,
    total: &mut i32,
) -> Vec<R> {
    let params = [
        ("@QueryStr", query.into()),
        ("@QueryWhere", where_.into()),
        ("@PageSize", size.into()),
        ("@PageCurrent", page.into()),
        ("@FdShow", "*".into()),
        ("@FdOrder", order.into()),
        ("@FdKey", key.into()),
        ("@TotalRow", (*total).into()),
    ];
    match app.db.call(db, "SP_CustomPage", &params).await {
        Ok(res) => {
            match res.out_i32("@TotalRow") {
                Some(t) => *total = t,
                None => {
                    tracing::error!("GetPage {query}: no TotalRow");
                    return Vec::new();
                }
            }
            res.into_rows()
        }
        Err(e) => {
            tracing::error!("GetPage {query}: {e:#}");
            Vec::new()
        }
    }
}

/// PlayerBussiness.GetPlayerPage(page, size, ref total, order, userID, ref resultValue) with
/// where = 0. Returns (players read before any error, resultValue).
async fn get_player_page(app: &App, page: i32, size: i32, total: &mut i32, order: i32, user_id: i32) -> (Vec<Player>, bool) {
    let mut query_where = String::from(" IsExist=1 and IsFirst<> 0 ");
    if user_id != -1 {
        query_where.push_str(&format!(" and UserID ={user_id} "));
    }
    let str_ = match order {
        1 => "Offer desc",
        2 => "AddDayGP desc",
        3 => "AddWeekGP desc",
        4 => "AddDayOffer desc",
        5 => "AddWeekOffer desc",
        6 => "FightPower desc",
        7 => "EliteScore desc",
        8 => "State desc, graduatesCount desc, FightPower desc",
        9 => "NEWID()",
        10 => "State desc, GP asc, FightPower desc",
        _ => "GP desc",
    };
    query_where.push(' ');
    let fd_order = format!("{str_},UserID");
    let rows = get_page(app, DbName::Player, "V_Sys_Users_Detail", &query_where, page, size, &fd_order, "UserID", total).await;
    let mut list = Vec::new();
    for r in &rows {
        match page_player(r) {
            Some(p) => list.push(p),
            None => {
                tracing::error!("GetPlayerPage: bad row");
                return (list, false);
            }
        }
    }
    (list, true)
}

/// FlashUtils.CreateCelebInfo.
fn celeb_info(p: &Player) -> El {
    El::new("Item")
        .a("ID", p.id)
        .a("UserName", &p.user_name)
        .a("NickName", &p.nick_name)
        .a("typeVIP", p.type_vip)
        .a("VIPLevel", p.vip_level)
        .a("Grade", p.grade)
        .a("Colors", &p.colors)
        .a("Skin", &p.skin)
        .a("Sex", p.sex)
        .a("Style", &p.style)
        .a("ConsortiaName", &p.consortia_name)
        .a("Hide", p.hide)
        .a("Offer", p.offer)
        .a("ReputeOffer", p.repute_offer)
        .a("ConsortiaHonor", p.consortia_honor)
        .a("ConsortiaLevel", p.consortia_level)
        .a("StoreLevel", p.store_level)
        .a("ShopLevel", p.shop_level)
        .a("SmithLevel", p.smith_level)
        .a("ConsortiaRepute", p.consortia_repute)
        .a("WinCount", p.win)
        .a("TotalCount", p.total)
        .a("EscapeCount", p.escape)
        .a("Repute", p.repute)
        .a("AddDayGP", p.add_day_gp)
        .a("AddDayOffer", p.add_day_offer)
        .a("AddWeekGP", p.add_week_gp)
        .a("AddWeekOffer", p.add_week_offer)
        .a("ConsortiaRiches", p.consortia_riches)
        .a("Nimbus", p.nimbus)
        .a("GP", p.gp)
        .a("FightPower", p.fight_power)
        .a("AchievementPoint", p.achievement_point)
        .a("Rank", "")
        .a("AddDayAchievementPoint", 0)
        .a("AddWeekAchievementPoint", 0)
        .a("GiftGp", 0)
        .a("GiftLevel", 1)
        .a("AddDayGiftGp", 0)
        .a("AddWeekGiftGp", 0)
        .a("ApprenticeshipState", 0)
        .a("AddWeekLeagueScore", 0)
}

const ITEM_STRICT: &[&str] = &[
    "TemplateID", "AgilityCompose", "AttackCompose", "Count", "DefendCompose", "ItemID", "LuckCompose", "Place",
    "StrengthenLevel", "UserID", "ValidDate", "IsExist", "IsBinds", "IsUsed", "BeginDate", "IsJudge", "BagType", "RemoveDate",
    "RemoveType", "Hole1", "Hole2", "Hole3", "Hole4", "Hole5", "Hole6", "Hole5Level", "Hole5Exp", "Hole6Level", "Hole6Exp",
    "StrengthenTimes", "goldBeginTime", "goldValidDate", "StrengthenExp", "Blood", "latentEnergyCurStr", "latentEnergyNewStr",
    "latentEnergyEndTime",
];

/// PlayerBussiness.InitItem + FlashUtils.CreateGoodsInfo (None where InitItem would throw).
fn goods_info(r: &R) -> Option<El> {
    if !strict(r, ITEM_STRICT) || !present(r, &["Color", "Skin"]) {
        return None;
    }
    Some(
        El::new("Item")
            .a("AgilityCompose", r.i32("AgilityCompose"))
            .a("AttackCompose", r.i32("AttackCompose"))
            .a("BeginDate", fmt_date(&r.dt("BeginDate")))
            .a("Color", r.str("Color"))
            .a("Skin", r.str("Skin"))
            .a("Count", r.i32("Count"))
            .a("DefendCompose", r.i32("DefendCompose"))
            .a("IsBinds", r.bool("IsBinds"))
            .a("IsUsed", r.bool("IsUsed"))
            .a("IsJudge", r.bool("IsJudge"))
            .a("ItemID", r.i32("ItemID"))
            .a("LuckCompose", r.i32("LuckCompose"))
            .a("Place", r.i32("Place"))
            .a("StrengthenLevel", r.i32("StrengthenLevel"))
            .a("TemplateID", r.i32("TemplateID"))
            .a("UserID", r.i32("UserID"))
            .a("BagType", r.i32("BagType"))
            .a("ValidDate", r.i32("ValidDate"))
            .a("Hole1", r.i32("Hole1"))
            .a("Hole2", r.i32("Hole2"))
            .a("Hole3", r.i32("Hole3"))
            .a("Hole4", r.i32("Hole4"))
            .a("Hole5", r.i32("Hole5"))
            .a("Hole6", r.i32("Hole6")),
    )
}

/// GetUserItem / GetUserEuqip: the items read before any error.
async fn user_items(app: &App, procedure: &str, user_id: i32) -> Vec<El> {
    let mut list = Vec::new();
    match app.db.call(DbName::Player, procedure, &[("@UserID", user_id.into())]).await {
        Ok(res) => {
            for r in res.rows() {
                match goods_info(r) {
                    Some(e) => list.push(e),
                    None => {
                        tracing::error!("{procedure}: bad item row");
                        break;
                    }
                }
            }
        }
        Err(e) => tracing::error!("{procedure}: {e:#}"),
    }
    list
}

/// `result` with value/message, written as `ToString(false)` in a text/plain response.
fn plain_result(mut result: El, ok: bool) -> Resp {
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Resp::typed("text/plain", result.to_xml())
}

// ---------------------------------------------------------------- LoadUserBox

async fn load_user_box(ctx: &mut Ctx) -> HandlerResult {
    if ctx.admin_ip_ok() {
        Ok(Resp::text(build_load_user_box(&ctx.app).await))
    } else {
        Ok(Resp::text("IP is not valid!"))
    }
}

/// LoadUserBox.Bulid: ProduceBussiness.GetAllUserBox (SP_TimeBox_Award_All).
pub async fn build_load_user_box(app: &App) -> String {
    let mut result = El::new("Result");
    match app.db.call(DbName::Game, "SP_TimeBox_Award_All", &[]).await {
        Ok(res) => {
            for r in res.rows() {
                if !strict(r, &["ID", "Type", "Level", "Condition", "TemplateID"]) {
                    tracing::error!("GetAllUserBox: bad row");
                    break;
                }
                result.add(
                    El::new("Item")
                        .a("ID", r.i32("ID"))
                        .a("Type", r.i32("Type"))
                        .a("Level", r.i32("Level"))
                        .a("Condition", r.i32("Condition"))
                        .a("TemplateID", r.i32("TemplateID")),
                );
            }
        }
        Err(e) => tracing::error!("GetAllUserBox: {e:#}"),
    }
    result.set("value", true);
    result.set("message", "Success!");
    create_compress_xml(app, &result, "LoadUserBox", true)
}

// ---------------------------------------------------------------- LoadUserEquip

async fn load_user_equip(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let mut ok = false;
    match ctx.req_i32("ID") {
        Err(e) => tracing::error!("LoadUserEquip: {e:#}"),
        Ok(user_id) => match get_user_single_by_user_id(&ctx.app, user_id).await {
            None => tracing::error!("LoadUserEquip: no player {user_id}"),
            Some(p) => {
                result.set("Agility", p.agility);
                result.set("Attack", p.attack);
                result.set("Colors", &p.colors);
                result.set("Skin", &p.skin);
                result.set("Defence", p.defence);
                result.set("GP", p.gp);
                result.set("Grade", p.grade);
                result.set("Luck", p.luck);
                result.set("Hide", p.hide);
                result.set("Repute", p.repute);
                result.set("Offer", p.offer);
                result.set("NickName", &p.nick_name);
                result.set("ConsortiaName", &p.consortia_name);
                result.set("ConsortiaID", p.consortia_id);
                result.set("ReputeOffer", p.repute_offer);
                result.set("ConsortiaHonor", p.consortia_honor);
                result.set("ConsortiaLevel", p.consortia_level);
                result.set("ConsortiaRepute", p.consortia_repute);
                result.set("WinCount", p.win);
                result.set("TotalCount", p.total);
                result.set("EscapeCount", p.escape);
                result.set("Sex", p.sex);
                result.set("Style", &p.style);
                result.set("FightPower", p.fight_power);
                for item in user_items(&ctx.app, "SP_Users_Items_Equip", user_id).await {
                    result.add(item);
                }
                ok = true;
            }
        },
    }
    Ok(plain_result(result, ok))
}

// ---------------------------------------------------------------- LoadUserItems / UserGoodsInfo

async fn load_user_items(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let ok = match ctx.req_i32("ID") {
        Ok(user_id) => {
            for item in user_items(&ctx.app, "SP_Users_Items_All", user_id).await {
                result.add(item);
            }
            true
        }
        Err(e) => {
            tracing::error!("LoadUserItems: {e:#}");
            false
        }
    };
    Ok(plain_result(result, ok))
}

async fn user_goods_info(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let mut ok = false;
    match ctx.req_i32("ID") {
        Ok(id) => match ctx.app.db.call(DbName::Player, "SP_Users_Items_Single", &[("@ID", id.into())]).await {
            Ok(res) => match res.rows().first().and_then(goods_info) {
                Some(item) => {
                    result.add(item);
                    ok = true;
                }
                // GetUserItemSingle returned null: CreateGoodsInfo(null) throws.
                None => tracing::error!("UserGoodsInfo: no item {id}"),
            },
            Err(e) => tracing::error!("UserGoodsInfo: {e:#}"),
        },
        Err(e) => tracing::error!("UserGoodsInfo: {e:#}"),
    }
    Ok(plain_result(result, ok))
}

// ---------------------------------------------------------------- UserQuestList

const QUEST_STRICT: &[&str] = &[
    "CompletedDate", "IsComplete", "Condition1", "Condition2", "Condition3", "Condition4", "QuestID", "UserId", "IsExist",
    "RandDobule", "RepeatFinish",
];

async fn user_quest_list(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let ok = match ctx.req_i32("ID") {
        Ok(user_id) => {
            match ctx.app.db.call(DbName::Player, "SP_QuestData_All", &[("@UserID", user_id.into())]).await {
                Ok(res) => {
                    for r in res.rows() {
                        if !strict(r, QUEST_STRICT) {
                            tracing::error!("GetUserQuest: bad row");
                            break;
                        }
                        result.add(
                            El::new("Item")
                                .a("CompletedDate", r.dt("CompletedDate"))
                                .a("IsComplete", r.bool("IsComplete"))
                                .a("Condition1", r.i32("Condition1"))
                                .a("Condition2", r.i32("Condition2"))
                                .a("Condition3", r.i32("Condition3"))
                                .a("Condition4", r.i32("Condition4"))
                                .a("QuestID", r.i32("QuestID"))
                                .a("UserID", r.i32("UserId"))
                                .a("RepeatFinish", r.i32("RepeatFinish")),
                        );
                    }
                }
                Err(e) => tracing::error!("GetUserQuest: {e:#}"),
            }
            true
        }
        Err(e) => {
            tracing::error!("UserQuestList: {e:#}");
            false
        }
    };
    Ok(plain_result(result, ok))
}

// ---------------------------------------------------------------- LoadUsersSort

async fn load_users_sort(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let mut total = 0;
    let mut ok = false;
    match ctx.req_i32("order") {
        Ok(order) => {
            let (infos, result_value) = get_player_page(&ctx.app, 1, 10, &mut total, order, -1).await;
            if result_value {
                for p in &infos {
                    result.add(
                        El::new("Item")
                            .a("ID", p.id)
                            .a("NickName", &p.nick_name)
                            .a("Grade", p.grade)
                            .a("Colors", &p.colors)
                            .a("Skin", &p.skin)
                            .a("Sex", p.sex)
                            .a("Style", &p.style)
                            .a("ConsortiaName", &p.consortia_name)
                            .a("Hide", p.hide)
                            .a("Offer", p.offer)
                            .a("ReputeOffer", p.repute_offer)
                            .a("ConsortiaHonor", p.consortia_honor)
                            .a("ConsortiaLevel", p.consortia_level)
                            .a("ConsortiaRepute", p.consortia_repute)
                            .a("WinCount", p.win)
                            .a("TotalCount", p.total)
                            .a("EscapeCount", p.escape)
                            .a("Repute", p.repute)
                            .a("GP", p.gp),
                    );
                }
                ok = true;
            }
        }
        Err(e) => tracing::error!("LoadUsersSort: {e:#}"),
    }
    result.set("total", total);
    Ok(plain_result(result, ok))
}

// ---------------------------------------------------------------- AdvanceQuestTime / AdvanceQuestionRead

async fn advance_quest_time(_ctx: &mut Ctx) -> HandlerResult {
    // The parsed useid and the Result element are unused: the answer is only the time.
    Ok(Resp::typed("text/plain", format!("0,{},0", ddt_core::netfmt::dt_str(&now()))))
}

// ---------------------------------------------------------------- UserRankDate

const RANK_DATE_COLUMNS: &[&str] = &[
    "UserID", "ConsortiaID", "FightPower", "PrevFightPower", "GP", "PrevGP", "AchievementPoint", "PrevAchievementPoint",
    "charmGP", "PrecharmGP", "LeagueAddWeek", "PrevLeagueAddWeek", "ConsortiaFightPower", "ConsortiaPrevFightPower",
    "ConsortiaLevel", "ConsortiaPrevLevel", "ConsortiaRiches", "ConsortiaPrevRiches", "ConsortiacharmGP", "ConsortiaPrevcharmGP",
];

/// UserRankDate: writes the user's rank snapshot, or nothing at all (no player, bad id, error).
async fn user_rank_date(ctx: &mut Ctx) -> HandlerResult {
    let id = ctx.req("userID").map(crate::legacy::url_decode).and_then(|v| crate::ctx::parse_net_int(&v));
    let Some(id) = id else {
        tracing::error!("UserRankDate: bad userID");
        return Ok(Resp::text(""));
    };
    let row = match ctx.app.db.call(DbName::Player, "SP_Sys_Users_Rank_Date", &[("@UserID", id.into())]).await {
        Ok(res) => res.into_rows().into_iter().next(),
        Err(e) => {
            tracing::error!("GetUserRankDateByID: {e:#}");
            None
        }
    };
    let Some(r) = row.filter(|r| strict(r, RANK_DATE_COLUMNS)) else {
        return Ok(Resp::text(""));
    };
    let mut item = El::new("Item");
    for c in RANK_DATE_COLUMNS {
        item.set(c, r.i32(c));
    }
    let mut node = El::new("Result").c(item);
    node.set("value", true);
    node.set("message", "Success!");
    Ok(Resp::typed("text/plain", node.to_xml()))
}

// ---------------------------------------------------------------- luckstaractivityrank

/// Convert.ToInt32(string): 0 for null, int.Parse otherwise (throws -> HTTP 500).
fn convert_to_int32(v: Option<&str>) -> anyhow::Result<i32> {
    match v {
        None => Ok(0),
        Some(v) => crate::ctx::parse_net_int(v).ok_or_else(|| anyhow::anyhow!("not an int: {v:?}")),
    }
}

async fn luckstar_activity_rank(ctx: &mut Ctx) -> HandlerResult {
    let selfid = convert_to_int32(ctx.req("selfid"))?;
    let mut ranks = El::new("Ranks");
    let (mut my_rank, mut my_num, mut my_nick) = (0, 0, String::new());
    match ctx.app.db.call(DbName::Player, "SP_Luckstar_Activity_Rank_All", &[]).await {
        Ok(res) => {
            for (i, r) in res.rows().iter().enumerate() {
                if !strict(r, &["UserID", "useStarNum", "isVip", "nickName"]) {
                    tracing::error!("GetAllLuckstarActivityRank: bad row");
                    break;
                }
                let rank = i as i32 + 1;
                ranks.add(
                    El::new("rankInfo")
                        .a("rank", rank)
                        .a("useStarNum", r.i32("useStarNum"))
                        .a("nickName", r.str("nickName"))
                        .a("isVip", r.i32("isVip")),
                );
                if r.i32("UserID") == selfid {
                    my_rank = rank;
                    my_num = r.i32("useStarNum");
                    my_nick = r.str("nickName");
                }
            }
        }
        Err(e) => tracing::error!("GetAllLuckstarActivityRank: {e:#}"),
    }
    ranks.add(El::new("myRank").a("rank", my_rank).a("useStarNum", my_num).a("nickName", my_nick));
    ranks.set("lastUpdateTime", now().format("%m-%d %I:%M").to_string());
    ranks.set("value", true);
    ranks.set("message", "Success!");
    Ok(Resp::typed("text/plain", ranks.to_xml()))
}

// ---------------------------------------------------------------- elitematchplayerlist

async fn elite_match_player_list(ctx: &mut Ctx) -> HandlerResult {
    if !ctx.admin_ip_ok() {
        return Ok(Resp::text("elitematchplayerlist Fail!"));
    }
    Ok(Resp::text(build_elite_match_player_list(&ctx.app).await))
}

/// csFunction.BuildEliteMatchPlayerList.
pub async fn build_elite_match_player_list(app: &App) -> String {
    let file = "elitematchplayerlist";
    let mut result = El::new("Result");
    let mut total = 0;
    let (infos, result_value) = get_player_page(app, 1, 50, &mut total, 7, -1).await;
    let ok = result_value;
    if result_value {
        let (mut rank1, mut rank2) = (1, 1);
        let mut set1 = El::new("ItemSet").a("value", 1);
        let mut set2 = El::new("ItemSet").a("value", 2);
        for p in &infos {
            let item = |rank: i32| {
                El::new("Item").a("PlayerID", p.id).a("PlayerName", &p.nick_name).a("PlayerScore", p.elite_score).a("PlayerRank", rank)
            };
            if p.grade <= 40 {
                set1.add(item(rank1));
                rank1 += 1;
            } else {
                set2.add(item(rank2));
                rank2 += 1;
            }
        }
        result.add(set1);
        result.add(set2);
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result.set("lastUpdateTime", ddt_core::netfmt::dt_str(&now()));
    create_compress_xml(app, &result, file, true)
}

// ---------------------------------------------------------------- Celeb builders

/// Writes the uncompressed `_Out` copy (when named) and then the compressed list.
fn write_celeb(app: &App, result: &El, file: &str, file_not_compress: &str) -> String {
    if !file_not_compress.is_empty() {
        create_compress_xml(app, result, file_not_compress, false);
    }
    create_compress_xml(app, result, file, true)
}

/// csFunction.BuildCelebUsers.
pub async fn build_celeb_users(app: &App, file: &str, order: i32, file_not_compress: &str) -> String {
    let mut result = El::new("Result");
    // PlayerBussiness.UpdateUserReputeFightPower: its result is ignored.
    if let Err(e) = app.db.call(DbName::Player, "SP_Update_Repute_FightPower", &[]).await {
        tracing::error!("UpdateUserReputeFightPower: {e:#}");
    }
    let mut total = 0;
    let (infos, ok) = get_player_page(app, 1, 50, &mut total, order, -1).await;
    if ok {
        for p in &infos {
            result.add(celeb_info(p));
        }
    } else {
        tracing::error!("{file} is fail!");
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result.set("date", today_str());
    write_celeb(app, &result, file, file_not_compress)
}

const CONSORTIA_STRICT: &[&str] = &[
    "ConsortiaID", "BuildDate", "CelebCount", "ChairmanID", "CreatorID", "Honor", "IsExist", "Level", "MaxCount", "Port",
    "Repute", "Count", "Riches", "DeductDate", "AddDayHonor", "AddDayRiches", "AddWeekHonor", "AddWeekRiches", "LastDayRiches",
    "OpenApply", "StoreLevel", "SmithLevel", "ShopLevel", "SkillLevel", "BadgeID", "ValidDate",
];

const CONSORTIA_PRESENT: &[&str] =
    &["ChairmanName", "ConsortiaName", "CreatorName", "Description", "Placard", "IP", "BadgeBuyTime"];

/// ConsortiaInfo as read by GetConsortiaPage (`page`: BadgeType/BadgeName read, FightPower not)
/// or UpdateConsortiaFightPower, then FlashUtils.CreateConsortiaInfo. None where the reader throws.
fn consortia_info(r: &R, page: bool) -> Option<(i32, El)> {
    if !strict(r, CONSORTIA_STRICT) || !present(r, CONSORTIA_PRESENT) {
        return None;
    }
    if page && (!strict(r, &["BadgeType"]) || !present(r, &["BadgeName"])) {
        return None;
    }
    if !page && !strict(r, &["FightPower"]) {
        return None;
    }
    let chairman = r.i32("ChairmanID");
    let el = El::new("Item")
        .a("ConsortiaID", r.i32("ConsortiaID"))
        .a("BuildDate", fmt_date(&r.dt("BuildDate")))
        .a("CelebCount", r.i32("CelebCount"))
        .a("ChairmanID", chairman)
        .a("ChairmanName", r.str("ChairmanName"))
        .a("ChairmanTypeVIP", 0)
        .a("ChairmanVIPLevel", 0)
        .a("ConsortiaName", r.str("ConsortiaName"))
        .a("CreatorID", r.i32("CreatorID"))
        .a("CreatorName", r.str("CreatorName"))
        .a("Description", r.str("Description"))
        .a("Honor", r.i32("Honor"))
        .a("IP", r.str("IP"))
        .a("Level", r.i32("Level"))
        .a("MaxCount", r.i32("MaxCount"))
        .a("Placard", r.str("Placard"))
        .a("Repute", r.i32("Repute"))
        .a("Count", r.i32("Count"))
        .a("Riches", r.i32("Riches"))
        .a("FightPower", if page { 0 } else { r.i32("FightPower") })
        .a("DeductDate", fmt_date(&r.dt("DeductDate")))
        .a("AddDayHonor", r.i32("AddDayHonor"))
        .a("AddDayRiches", r.i32("AddDayRiches"))
        .a("AddWeekHonor", r.i32("AddWeekHonor"))
        .a("AddWeekRiches", r.i32("AddWeekRiches"))
        .a("LastDayRiches", r.i32("LastDayRiches"))
        .a("OpenApply", r.bool("OpenApply"))
        .a("StoreLevel", r.i32("StoreLevel"))
        .a("SmithLevel", r.i32("SmithLevel"))
        .a("ShopLevel", r.i32("ShopLevel"))
        .a("BufferLevel", r.i32("SkillLevel"))
        .a("ConsortiaGiftGp", 0)
        .a("ConsortiaAddDayGiftGp", 0)
        .a("ConsortiaAddWeekGiftGp", 0)
        .a("Port", r.i32("Port"))
        .a("IsVoting", false)
        .a("VoteRemainDay", 3)
        .a("CharmGP", 0)
        .a("BadgeBuyTime", r.str("BadgeBuyTime"))
        .a("BadgeID", r.i32("BadgeID"))
        .a("ValidDate", r.i32("ValidDate"));
    Some((chairman, el))
}

/// Adds the consortia rows (with their chairman's celeb item) to `result`; false when a row
/// could not be read (the rows before it stay, as in the C# loop).
async fn add_consortia(app: &App, result: &mut El, rows: &[R], page: bool) -> bool {
    for r in rows {
        let Some((chairman, mut node)) = consortia_info(r, page) else {
            tracing::error!("consortia: bad row");
            return false;
        };
        if chairman != 0 {
            if let Some(p) = get_user_single_by_user_id(app, chairman).await {
                node.add(celeb_info(&p));
            }
        }
        result.add(node);
    }
    true
}

/// csFunction.BuildCelebConsortia.
pub async fn build_celeb_consortia(app: &App, file: &str, order: i32, file_not_compress: &str) -> String {
    let mut result = El::new("Result");
    let mut total = 0;
    // ConsortiaBussiness.GetConsortiaPage(1, 50, ref total, order, "", -1, -1, -1).
    let str_ = match order {
        1 => "ReputeSort",
        2 => "ChairmanName",
        3 => "Count desc",
        4 => "Level desc",
        5 => "Honor desc",
        10 => "Riches desc",
        11 => "AddDayRiches desc",
        12 => "AddWeekRiches desc",
        13 => "LastDayHonor desc",
        14 => "AddDayHonor desc",
        15 => "AddWeekHonor desc",
        16 => "level desc,LastDayRiches desc",
        _ => "ConsortiaName",
    };
    let fd_order = format!("{str_},ConsortiaID ");
    let rows = get_page(app, DbName::Player, "V_Consortia", " IsExist=1 ", 1, 50, &fd_order, "ConsortiaID", &mut total).await;
    // A bad row ends GetConsortiaPage's loop (it returns the rows read so far), so it is not
    // an error of the builder.
    let mut ok_rows = Vec::new();
    for r in rows {
        if consortia_info(&r, true).is_none() {
            tracing::error!("GetConsortiaPage: bad row");
            break;
        }
        ok_rows.push(r);
    }
    add_consortia(app, &mut result, &ok_rows, true).await;
    result.set("total", total);
    result.set("value", true);
    result.set("message", "Success!");
    result.set("date", today_str());
    write_celeb(app, &result, file, file_not_compress)
}

/// csFunction.BuildCelebConsortiaFightPower: ConsortiaBussiness.UpdateConsortiaFightPower.
pub async fn build_celeb_consortia_fight_power(app: &App, file: &str, file_not_compress: &str) -> String {
    let mut result = El::new("Result");
    let mut rows = Vec::new();
    match app.db.call(DbName::Player, "SP_Consortia_Update_FightPower", &[]).await {
        Ok(res) => {
            for r in res.into_rows() {
                if consortia_info(&r, false).is_none() {
                    tracing::error!("UpdateConsortiaFightPower: bad row");
                    break;
                }
                rows.push(r);
            }
        }
        Err(e) => tracing::error!("UpdateConsortiaFightPower: {e:#}"),
    }
    let total = rows.len() as i32;
    add_consortia(app, &mut result, &rows, false).await;
    result.set("total", total);
    result.set("value", true);
    result.set("message", "Success!");
    result.set("date", today_str());
    write_celeb(app, &result, file, file_not_compress)
}

/// CelebByDayBestEquip.Build: PlayerBussiness.GetCelebByDayBestEquip (SP_Users_BestEquip).
pub async fn build_celeb_by_day_best_equip(app: &App) -> String {
    let mut result = El::new("Result");
    match app.db.call(DbName::Player, "SP_Users_BestEquip", &[]).await {
        Ok(res) => {
            for r in res.rows() {
                if !strict(r, &["RemoveDate", "GP", "Grade", "Sex", "Strengthenlevel"]) || !present(r, &["Name", "NickName", "UserName"]) {
                    tracing::error!("GetCelebByDayBestEquip: bad row");
                    break;
                }
                result.add(
                    El::new("Item")
                        .a("Date", fmt_date(&r.dt("RemoveDate")))
                        .a("GP", r.i32("GP"))
                        .a("Grade", r.i32("Grade"))
                        .a("ItemName", r.str("Name"))
                        .a("NickName", r.str("NickName"))
                        .a("Sex", r.bool("Sex"))
                        .a("Strengthenlevel", r.i32("Strengthenlevel"))
                        .a("Type", r.str("UserName")),
                );
            }
        }
        Err(e) => tracing::error!("GetCelebByDayBestEquip: {e:#}"),
    }
    result.set("value", true);
    result.set("message", "Success!");
    create_compress_xml(app, &result, "CelebForBestEquip", false)
}

pub async fn build_celeb_by_gp_list(app: &App) -> String {
    build_celeb_users(app, "CelebByGpList", 0, "CelebForUsers").await
}
pub async fn build_celeb_by_day_gp_list(app: &App) -> String {
    build_celeb_users(app, "CelebByDayGPList", 2, "CelebForUsersByDay").await
}
pub async fn build_celeb_by_week_gp_list(app: &App) -> String {
    build_celeb_users(app, "CelebByWeekGPList", 3, "CelebByWeekGPList_Out").await
}
pub async fn build_celeb_by_offer_list(app: &App) -> String {
    build_celeb_users(app, "CelebByOfferList", 1, "CelebByOfferList_Out").await
}
pub async fn build_celeb_by_day_offer_list(app: &App) -> String {
    build_celeb_users(app, "CelebByDayOfferList", 4, "CelebByDayOfferList_Out").await
}
pub async fn build_celeb_by_week_offer_list(app: &App) -> String {
    build_celeb_users(app, "CelebByWeekOfferList", 5, "CelebByWeekOfferList_Out").await
}
pub async fn build_celeb_by_day_fight_power_list(app: &App) -> String {
    build_celeb_users(app, "CelebByDayFightPowerList", 6, "CelebByDayFightPowerList_Out").await
}
pub async fn build_celeb_by_consortia_riches(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaRiches", 10, "CelebByConsortiaRiches_Out").await
}
pub async fn build_celeb_by_consortia_day_riches(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaDayRiches", 11, "CelebByConsortiaDayRiches_Out").await
}
pub async fn build_celeb_by_consortia_week_riches(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaWeekRiches", 12, "CelebByConsortiaWeekRiches_Out").await
}
pub async fn build_celeb_by_consortia_honor(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaHonor", 13, "CelebByConsortiaHonor_Out").await
}
pub async fn build_celeb_by_consortia_day_honor(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaDayHonor", 14, "CelebByConsortiaDayHonor_Out").await
}
pub async fn build_celeb_by_consortia_week_honor(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaWeekHonor", 15, "CelebByConsortiaWeekHonor_Out").await
}
pub async fn build_celeb_by_consortia_level(app: &App) -> String {
    build_celeb_consortia(app, "CelebByConsortiaLevel", 16, "CelebForConsortia").await
}
pub async fn build_celeb_by_consortia_fight_power(app: &App) -> String {
    build_celeb_consortia_fight_power(app, "celebbyconsortiafightpower", "celebbyconsortiafightpower_Out").await
}

/// The celeb handlers: `if (!ValidAdminIP) "<Name> Fail!" else Build()`.
macro_rules! celeb_handler {
    ($name:ident, $build:ident, $fail:literal) => {
        async fn $name(ctx: &mut Ctx) -> HandlerResult {
            if !ctx.admin_ip_ok() {
                return Ok(Resp::text($fail));
            }
            Ok(Resp::text($build(&ctx.app).await))
        }
    };
}

celeb_handler!(celeb_by_gp_list, build_celeb_by_gp_list, "CelebByGpList Fail!");
celeb_handler!(celeb_by_day_gp_list, build_celeb_by_day_gp_list, "CelebByDayGPList Fail!");
celeb_handler!(celeb_by_week_gp_list, build_celeb_by_week_gp_list, "CelebByWeekGPList Fail!");
celeb_handler!(celeb_by_offer_list, build_celeb_by_offer_list, "CelebByOfferList Fail!");
celeb_handler!(celeb_by_day_offer_list, build_celeb_by_day_offer_list, "CelebByDayOfferList Fail!");
celeb_handler!(celeb_by_week_offer_list, build_celeb_by_week_offer_list, "CelebByWeekOfferList Fail!");
celeb_handler!(celeb_by_day_fight_power_list, build_celeb_by_day_fight_power_list, "CelebByDayFightPowerList Fail!");
celeb_handler!(celeb_by_consortia_riches, build_celeb_by_consortia_riches, "CelebByConsortiaRiches Fail!");
celeb_handler!(celeb_by_consortia_day_riches, build_celeb_by_consortia_day_riches, "CelebByConsortiaDayRiches Fail!");
celeb_handler!(celeb_by_consortia_week_riches, build_celeb_by_consortia_week_riches, "CelebByConsortiaWeekRiches Fail!");
celeb_handler!(celeb_by_consortia_honor, build_celeb_by_consortia_honor, "CelebByConsortiaHonor Fail!");
celeb_handler!(celeb_by_consortia_day_honor, build_celeb_by_consortia_day_honor, "CelebByConsortiaDayHonor Fail!");
celeb_handler!(celeb_by_consortia_week_honor, build_celeb_by_consortia_week_honor, "CelebByConsortiaWeekHonor Fail!");
celeb_handler!(celeb_by_consortia_level, build_celeb_by_consortia_level, "CelebByConsortiaLevel Fail!");
// CelebByDayBestEquip's check says "CelebByDayGPList Fail!" (copied in the C#).
celeb_handler!(celeb_by_day_best_equip, build_celeb_by_day_best_equip, "CelebByDayGPList Fail!");
celeb_handler!(celeb_by_consortia_fight_power, build_celeb_by_consortia_fight_power, "celebbyconsortiafightpower Fail!");

/// The ranking lists StaticsMgr rebuilds every night (CreateAllCeleb adds the guild fight power).
async fn build_daily_celeb(app: &App) -> String {
    let mut out = String::new();
    out.push_str(&build_celeb_by_gp_list(app).await);
    out.push_str(&build_celeb_by_day_gp_list(app).await);
    out.push_str(&build_celeb_by_week_gp_list(app).await);
    out.push_str(&build_celeb_by_offer_list(app).await);
    out.push_str(&build_celeb_by_day_offer_list(app).await);
    out.push_str(&build_celeb_by_week_offer_list(app).await);
    out.push_str(&build_celeb_by_day_fight_power_list(app).await);
    out.push_str(&build_celeb_by_consortia_riches(app).await);
    out.push_str(&build_celeb_by_consortia_day_riches(app).await);
    out.push_str(&build_celeb_by_consortia_week_riches(app).await);
    out.push_str(&build_celeb_by_consortia_honor(app).await);
    out.push_str(&build_celeb_by_consortia_day_honor(app).await);
    out.push_str(&build_celeb_by_consortia_week_honor(app).await);
    out.push_str(&build_celeb_by_consortia_level(app).await);
    out.push_str(&build_celeb_by_day_best_equip(app).await);
    out
}

/// CreateAllCeleb.Build: every celeb list.
pub async fn build_all_celeb(app: &App) -> String {
    let mut out = build_daily_celeb(app).await;
    out.push_str(&build_celeb_by_consortia_fight_power(app).await);
    out
}

async fn create_all_celeb(ctx: &mut Ctx) -> HandlerResult {
    if ctx.admin_ip_ok() {
        Ok(Resp::typed("text/plain", build_all_celeb(&ctx.app).await))
    } else {
        Ok(Resp::text(format!("IP is not valid!{}", ctx.remote_ip)))
    }
}

// ---------------------------------------------------------------- StaticsMgr timer

/// StaticsMgr.Setup's timer: fires at once and then every LogInterval minutes. The payment/reg
/// log lists it flushes are only filled by code not ported here, so that part does nothing;
/// the celeb lists are rebuilt once a day, on the first tick after 03:00 and before 06:00.
pub fn start_background(app: Arc<App>) {
    let minutes = app.settings.get_i64("LogInterval", 5).max(1) as u64;
    tokio::spawn(async move {
        let mut celeb_build_day = now().day();
        let mut tick = tokio::time::interval(Duration::from_secs(minutes * 60));
        loop {
            tick.tick().await;
            let t = now();
            if celeb_build_day != t.day() && t.hour() > 2 && t.hour() < 6 {
                celeb_build_day = t.day();
                let _ = build_daily_celeb(&app).await;
                tracing::info!("Complete auto update Celeb in {}", ddt_core::netfmt::dt_str(&now()));
            }
        }
    });
}
