//! Template lists the client loads as static XML (Tank.Request/<Name>.xml), rebuilt from the
//! database by these handlers (most of them admin-only).
//!
//! The C# Bussiness readers catch every exception and return the rows read so far, so a
//! database error still gives `value="true"` with an empty list; `rows()` does the same.

use chrono::NaiveDateTime;
use ddt_core::db::R;
use ddt_core::{DbName, El};

use crate::app::App;
use crate::ctx::{parse_net_int, Ctx, HandlerResult, Resp};
use crate::legacy::create_compress_xml;
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/BallList.ashx", crate::h!(ball_list));
    r.add("/Request/achievementlist.ashx", crate::h!(achievement_list));
    r.add("/Request/ActiveList.ashx", crate::h!(active_list));
    r.add("/Request/activitysystemitems.ashx", crate::h!(activity_system_items));
    r.add("/Request/bombconfig.ashx", crate::h!(bomb_config));
    r.add("/Request/CardUpdateCondition.ashx", crate::h!(card_update_condition));
    r.add("/Request/CardUpdateInfo.ashx", crate::h!(card_update_info));
    r.add("/Request/consortiabuffertemp.ashx", crate::h!(consortia_buffer_temp));
    r.add("/Request/ConsortiaLevelList.ashx", crate::h!(consortia_level_list));
    r.add("/Request/DailyAwardList.ashx", crate::h!(daily_award_list));
    r.add("/Request/DailyLeagueAwardList.ashx", crate::h!(daily_league_award_list));
    r.add("/Request/DailyLeagueLevelList.ashx", crate::h!(daily_league_level_list));
    r.add("/Request/eventrewarditemlist.ashx", crate::h!(event_reward_item_list));
    r.add("/Request/fightlabdropitemlist.ashx", crate::h!(fight_lab_drop_item_list));
    r.add("/Request/gmtipallbyids.ashx", crate::h!(gm_tip_all_by_ids));
    r.add("/Request/ItemStrengthenList.ashx", crate::h!(item_strengthen_list));
    r.add("/Request/LoadBoxTemp.ashx", crate::h!(load_box_temp));
    r.add("/Request/LoadItemsCategory.ashx", crate::h!(load_items_category));
    r.add("/Request/LoadMapsItems.ashx", crate::h!(load_maps_items));
    r.add("/Request/LoadPVEItems.ashx", crate::h!(load_pve_items));
    r.add("/Request/loadpetfightproperty.ashx", crate::h!(load_pet_fight_property));
    r.add("/Request/loadpetmoeproperty.ashx", crate::h!(load_pet_moe_property));
}

/// `if (ValidAdminIP) Write(Bulid()) else Write("IP is not valid!")`, the shape of every builder.
async fn admin_only(ctx: &Ctx, build: impl std::future::Future<Output = String>) -> HandlerResult {
    if ctx.admin_ip_ok() {
        Ok(Resp::text(build.await))
    } else {
        Ok(Resp::text("IP is not valid!"))
    }
}

/// Wraps a list of items as the builders do: value/message attributes after the items.
fn finish(mut result: El, ok: bool) -> El {
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result
}

/// A Bussiness `GetAll...` reader: the procedure's rows, or none when it fails (logged).
async fn rows(app: &App, db: DbName, procedure: &str) -> Vec<R> {
    match app.db.call(db, procedure, &[]).await {
        Ok(r) => r.into_rows(),
        Err(e) => {
            tracing::error!("{procedure}: {e:#}");
            Vec::new()
        }
    }
}

/// DateTime.ToString("yyyy-MM-dd HH:mm:ss").
fn ymd_hms(dt: &NaiveDateTime) -> String {
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// The common builder: one `<Item>` per row, then the compressed file (and, for some, an
/// uncompressed `<file>_out.xml` written first).
async fn simple_list(app: &App, db: DbName, procedure: &str, out: Option<&str>, file: &str, item: fn(&R) -> El) -> String {
    let mut result = El::new("Result");
    for r in rows(app, db, procedure).await.iter() {
        result.add(item(r));
    }
    let result = finish(result, true);
    if let Some(out) = out {
        create_compress_xml(app, &result, out, false);
    }
    create_compress_xml(app, &result, file, true)
}

// ---------------------------------------------------------------- BallList

async fn ball_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_ball_list(&app)).await
}

/// BallList.Bulid: SP_Ball_All -> FlashUtils.CreateBallInfo.
pub async fn build_ball_list(app: &App) -> String {
    let mut result = El::new("Result");
    let ok = match app.db.call(DbName::Game, "SP_Ball_All", &[]).await {
        Ok(rows) => {
            for b in rows.rows() {
                result.add(
                    El::new("Item")
                        .a("ID", b.i32("ID"))
                        .a("Power", b.f64("Power"))
                        .a("Radii", b.i32("Radii"))
                        .a("FlyingPartical", b.str("FlyingPartical"))
                        .a("BombPartical", b.str("BombPartical"))
                        .a("Crater", b.str("Crater"))
                        .a("AttackResponse", b.i32("AttackResponse"))
                        .a("IsSpin", b.bool("IsSpin"))
                        .a("SpinV", b.i32("SpinV"))
                        .a("SpinVA", b.f64("SpinVA"))
                        .a("Amount", b.i32("Amount"))
                        .a("Wind", b.i32("Wind"))
                        .a("DragIndex", b.i32("DragIndex"))
                        .a("Weight", b.i32("Weight"))
                        .a("Shake", b.bool("Shake"))
                        .a("ShootSound", b.str("ShootSound"))
                        .a("BombSound", b.str("BombSound"))
                        .a("ActionType", b.i32("ActionType"))
                        .a("Mass", b.i32("Mass")),
                );
            }
            true
        }
        Err(e) => {
            tracing::error!("BallList: {e:#}");
            false
        }
    };
    create_compress_xml(app, &finish(result, ok), "BallList", true)
}

// ---------------------------------------------------------------- achievementlist

async fn achievement_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_achievement_list(&app)).await
}

/// achievementlist.Bulid: each FlashUtils.CreateAchievement with its conditions, then rewards.
pub async fn build_achievement_list(app: &App) -> String {
    let achives = rows(app, DbName::Game, "SP_Achievement_All").await;
    let goods = rows(app, DbName::Game, "SP_Achievement_Reward_All").await;
    let conds = rows(app, DbName::Game, "SP_Achievement_Condition_All").await;
    let mut result = El::new("Result");
    for a in &achives {
        let id = a.i32("ID");
        let mut x = El::new("Item")
            .a("ID", id)
            .a("AchievementPoint", a.i32("AchievementPoint"))
            .a("AchievementType", a.i32("AchievementType"))
            .a("CanHide", a.bool("CanHide"))
            .a("Detail", a.str("Detail"))
            .a("EndDate", ymd_hms(&a.dt("EndDate")))
            .a("IsActive", a.i32("IsActive"))
            .a("IsOther", a.i32("IsOther"))
            .a("IsShare", a.bool("IsShare"))
            .a("NeedMaxLevel", a.i32("NeedMaxLevel"))
            .a("NeedMinLevel", a.i32("NeedMinLevel"))
            .a("PicID", a.i32("PicID"))
            .a("PlaceID", a.i32("PlaceID"))
            .a("PreAchievementID", a.str("PreAchievementID"))
            .a("StartDate", ymd_hms(&a.dt("StartDate")))
            .a("Title", a.str("Title"));
        for c in conds.iter().filter(|c| c.i32("AchievementID") == id) {
            x.add(
                El::new("Item_Condiction")
                    .a("AchievementID", c.i32("AchievementID"))
                    .a("CondictionID", c.i32("CondictionID"))
                    .a("CondictionType", c.i32("CondictionType"))
                    .a("Condiction_Para1", c.str("Condiction_Para1"))
                    .a("Condiction_Para2", c.i32("Condiction_Para2")),
            );
        }
        for g in goods.iter().filter(|g| g.i32("AchievementID") == id) {
            x.add(
                El::new("Item_Reward")
                    .a("AchievementID", g.i32("AchievementID"))
                    .a("RewardValueId", g.i32("RewardValueId"))
                    .a("RewardCount", g.i32("RewardCount"))
                    .a("RewardType", g.i32("RewardType"))
                    .a("RewardPara", g.str("RewardPara")),
            );
        }
        result.add(x);
    }
    let result = finish(result, true);
    create_compress_xml(app, &result, "achievementlist_out", false);
    create_compress_xml(app, &result, "achievementlist", true)
}

// ---------------------------------------------------------------- ActiveList

async fn active_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_active_list(&app)).await
}

/// ActiveList.Bulid: ActiveBussiness.GetAllActives -> FlashUtils.CreateActiveInfo(ActiveInfo).
pub async fn build_active_list(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Active_All", None, "ActiveList", |r| {
        // EndDate is DateTime?: left null when the column is NULL / empty.
        let end = r.opt_dt("EndDate").map(|d| ymd_hms(&d)).unwrap_or_default();
        El::new("Item")
            .a("ActiveID", r.i32("ActiveID"))
            .a("Description", r.str("Description"))
            .a("Content", r.str("Content"))
            .a("AwardContent", r.str("AwardContent"))
            .a("HasKey", r.i32("HasKey"))
            .a("EndDate", end)
            .a("IsOnly", r.i32("IsOnly"))
            .a("StartDate", ymd_hms(&r.dt("StartDate")))
            .a("Title", r.str("Title"))
            .a("Type", r.i32("Type"))
            .a("ActiveType", "0")
            .a("IsAdvance", false)
            .a("GoodsExchangeTypes", "")
            .a("GoodsExchangeNum", "")
            .a("limitType", "")
            .a("limitValue", "")
            .a("ActionTimeContent", r.str("ActionTimeContent"))
    })
    .await
}

// ---------------------------------------------------------------- activitysystemitems

async fn activity_system_items(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_activity_system_items(&app)).await
}

/// activitysystemitems.Build: SP_ActivitySystemItem_All -> FlashUtils.CreateActivitySystemItems.
pub async fn build_activity_system_items(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_ActivitySystemItem_All", Some("activitysystemitems_out"), "activitysystemitems", |r| {
        El::new("Item")
            .a("ActivityType", r.i32("ActivityType"))
            .a("Quality", r.i32("Quality"))
            .a("TemplateID", r.i32("TemplateID"))
            .a("ValidDate", r.i32("ValidDate"))
            .a("Count", r.i32("Count"))
            .a("IsBind", r.bool("IsBind"))
            .a("StrengthLevel", r.i32("StrengthLevel"))
            .a("AttackCompose", r.i32("AttackCompose"))
            .a("DefendCompose", r.i32("DefendCompose"))
            .a("AgilityCompose", r.i32("AgilityCompose"))
            .a("LuckCompose", r.i32("LuckCompose"))
    })
    .await
}

// ---------------------------------------------------------------- bombconfig

async fn bomb_config(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_bomb_config(&app)).await
}

/// bombconfig.Bulid: SP_Ball_Config_All -> FlashUtils.CreateBallConfigInfo.
pub async fn build_bomb_config(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Ball_Config_All", None, "bombconfig", |r| {
        El::new("Item")
            .a("TemplateID", r.i32("TemplateID"))
            .a("Common", r.i32("Common"))
            .a("CommonAddWound", r.i32("CommonAddWound"))
            .a("CommonMultiBall", r.i32("CommonMultiBall"))
            .a("Special", r.i32("Special"))
    })
    .await
}

// ---------------------------------------------------------------- CardUpdateCondition / Info

async fn card_update_condition(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_card_update_condition(&ctx.app.clone()).await))
}

/// CardUpdateCondition.Bulid (no admin check): SP_Get_CardUpdateCondiction.
pub async fn build_card_update_condition(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Get_CardUpdateCondiction", None, "CardUpdateCondition", |r| {
        El::new("Item")
            .a("Level", r.i32("Level"))
            .a("Exp", r.i32("Exp"))
            .a("MinExp", r.i32("MinExp"))
            .a("MaxExp", r.i32("MaxExp"))
            .a("UpdateCardCount", r.i32("UpdateCardCount"))
            .a("ResetCardCount", r.i32("ResetCardCount"))
            .a("ResetMoney", r.i32("ResetMoney"))
    })
    .await
}

async fn card_update_info(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_card_update_info(&ctx.app.clone()).await))
}

/// CardUpdateInfo.Bulid (no admin check): SP_Get_CardUpdateInfo.
pub async fn build_card_update_info(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Get_CardUpdateInfo", None, "CardUpdateInfo", |r| {
        El::new("Item")
            .a("Id", r.i32("Id"))
            .a("Level", r.i32("Level"))
            .a("Attack", r.i32("Attack"))
            .a("Defend", r.i32("Defend"))
            .a("Agility", r.i32("Agility"))
            .a("Lucky", r.i32("Lucky"))
            .a("Guard", r.i32("Guard"))
            .a("Damage", r.i32("Damage"))
    })
    .await
}

// ---------------------------------------------------------------- consortiabuffertemp

async fn consortia_buffer_temp(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_consortia_buffer_temp(&app)).await
}

/// consortiabuffertemp.Bulid: ProduceBussiness.GetAllConsortiaBuffTemp -> CreateConsortiaBuffer.
pub async fn build_consortia_buffer_temp(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Consortia_Buff_Temp_All", Some("consortiabuffertemp_out"), "consortiabuffertemp", |r| {
        El::new("Item")
            .a("id", r.i32("id"))
            .a("name", r.str("name"))
            .a("descript", r.str("descript"))
            .a("type", r.i32("type"))
            .a("level", r.i32("level"))
            .a("value", r.i32("value"))
            .a("riches", r.i32("riches"))
            .a("metal", r.i32("metal"))
            .a("pic", r.i32("pic"))
            .a("group", r.i32("group"))
    })
    .await
}

// ---------------------------------------------------------------- ConsortiaLevelList

async fn consortia_level_list(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::typed("text/plain", build_consortia_level_list(&ctx.app.clone()).await))
}

/// ConsortiaLevelList.Bulid (no admin check, text/plain): ConsortiaBussiness (Player database).
pub async fn build_consortia_level_list(app: &App) -> String {
    simple_list(app, DbName::Player, "SP_Consortia_Level_All", None, "ConsortiaLevelList", |r| {
        El::new("Item")
            .a("Level", r.i32("Level"))
            .a("Count", r.i32("Count"))
            .a("Deduct", r.i32("Deduct"))
            .a("NeedGold", r.i32("NeedGold"))
            .a("NeedItem", r.i32("NeedItem"))
            .a("Reward", r.i32("Reward"))
            .a("ShopRiches", r.i32("ShopRiches"))
            .a("SmithRiches", r.i32("SmithRiches"))
            .a("StoreRiches", r.i32("StoreRiches"))
            .a("BufferRiches", r.i32("BufferRiches"))
            .a("Riches", r.i32("Riches"))
    })
    .await
}

// ---------------------------------------------------------------- DailyAwardList

async fn daily_award_list(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_daily_award_list(&ctx.app.clone()).await))
}

/// DailyAwardList.Bulid (no admin check): SP_Daily_Award_All -> CreateActiveInfo(DailyAwardInfo).
pub async fn build_daily_award_list(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Daily_Award_All", None, "DailyAwardList", |r| {
        El::new("Item")
            .a("ID", r.i32("ID"))
            .a("Count", r.i32("Count"))
            .a("CountRemark", r.str("CountRemark"))
            .a("IsBinds", r.bool("IsBinds"))
            .a("Remark", r.str("Remark"))
            .a("Sex", r.i32("Sex"))
            .a("TemplateID", r.i32("TemplateID"))
            .a("Type", r.i32("Type"))
            .a("ValidDate", r.i32("ValidDate"))
            .a("GetWay", r.i32("GetWay"))
            .a("AwardDays", r.i32("AwardDays"))
    })
    .await
}

// ---------------------------------------------------------------- DailyLeagueAwardList / LevelList

async fn daily_league_award_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_daily_league_award_list(&app)).await
}

/// DailyLeagueAwardList.Bulid: writes dailyleagueaward(_out).xml.
pub async fn build_daily_league_award_list(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Daily_League_Award_All", Some("dailyleagueaward_out"), "dailyleagueaward", |r| {
        let mut x = El::new("item");
        for k in ["Level", "Class", "Count", "TemplateID", "RewardID", "StrengthenLevel", "ItemValid"] {
            x.set(k, r.i32(k));
        }
        x.set("IsBind", r.bool("IsBind"));
        for k in [
            "AgilityCompose", "AttackCompose", "DefendCompose", "LuckCompose", "Hole1", "Hole2", "Hole3", "Hole4", "Hole5",
            "Hole5Exp", "Hole5Level", "Hole6", "Hole6Exp", "Hole6Level",
        ] {
            x.set(k, r.i32(k));
        }
        x
    })
    .await
}

async fn daily_league_level_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_daily_league_level_list(&app)).await
}

/// DailyLeagueLevelList.Bulid: SP_FairBattleReward_All -> CreateFairBattleReward,
/// writes dailyleaguelevel(_out).xml.
pub async fn build_daily_league_level_list(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_FairBattleReward_All", Some("dailyleaguelevel_out"), "dailyleaguelevel", |r| {
        El::new("item").a("Score", r.i32("Prestige")).a("Name", r.str("Name")).a("Level", r.i32("Level"))
    })
    .await
}

// ---------------------------------------------------------------- eventrewarditemlist

async fn event_reward_item_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_event_reward_item_list(&app)).await
}

/// eventrewarditemlist.Bulid: rewards grouped by ActivityType then SubActivityType, in first-seen
/// order (Dictionary enumeration order without removals); duplicates keep the first entry.
pub async fn build_event_reward_item_list(app: &App) -> String {
    struct Sub {
        sub: i32,
        condition: i32,
        goods: Vec<El>,
    }
    let infos = rows(app, DbName::Game, "SP_Get_EventRewardInfo").await;
    let goods = rows(app, DbName::Game, "SP_Get_EventRewardGoods").await;
    let mut types: Vec<(i32, Vec<Sub>)> = Vec::new();
    for i in &infos {
        let (at, sat) = (i.i32("ActivityType"), i.i32("SubActivityType"));
        let sub = Sub { sub: sat, condition: i.i32("Condition"), goods: Vec::new() };
        match types.iter_mut().find(|(t, _)| *t == at) {
            None => types.push((at, vec![sub])),
            Some((_, subs)) => {
                if !subs.iter().any(|s| s.sub == sat) {
                    subs.push(sub);
                }
            }
        }
    }
    for g in &goods {
        let (at, sat) = (g.i32("ActivityType"), g.i32("SubActivityType"));
        if let Some(s) = types.iter_mut().find(|(t, _)| *t == at).and_then(|(_, subs)| subs.iter_mut().find(|s| s.sub == sat)) {
            s.goods.push(
                El::new("Item")
                    .a("TemplateId", g.i32("TemplateId"))
                    .a("StrengthLevel", g.i32("StrengthLevel"))
                    .a("AttackCompose", g.i32("AttackCompose"))
                    .a("DefendCompose", g.i32("DefendCompose"))
                    .a("LuckCompose", g.i32("LuckCompose"))
                    .a("AgilityCompose", g.i32("AgilityCompose"))
                    .a("IsBind", g.bool("IsBind"))
                    .a("ValidDate", g.i32("ValidDate"))
                    .a("Count", g.i32("Count")),
            );
        }
    }
    let mut result = El::new("Result");
    for (at, subs) in types {
        let mut active = El::new("ActivityType").a("value", at);
        for s in subs {
            let mut items = El::new("Items").a("SubActivityType", s.sub).a("Condition", s.condition);
            for g in s.goods {
                items.add(g);
            }
            active.add(items);
        }
        result.add(active);
    }
    let result = finish(result, true);
    create_compress_xml(app, &result, "eventrewarditemlist_out", false);
    create_compress_xml(app, &result, "eventrewarditemlist", true)
}

// ---------------------------------------------------------------- fightlabdropitemlist

async fn fight_lab_drop_item_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_fight_lab_drop_item_list(&app)).await
}

/// fightlabdropitemlist.Bulid: drops of the fight-lab copies; only writes the uncompressed
/// fightlabdropitemlist_out.xml.
pub async fn build_fight_lab_drop_item_list(app: &App) -> String {
    const COPY_IDS: [i32; 15] = [10000, 10001, 10002, 10010, 10011, 10012, 10020, 10021, 10022, 10030, 10031, 10032, 10040, 10041, 10042];
    let mut result = El::new("Result");
    for r in rows(app, DbName::Game, "SP_Drop_Item_All").await.iter() {
        let drop_id = r.i32("DropId");
        if COPY_IDS.contains(&drop_id) {
            let s = drop_id.to_string();
            result.add(
                El::new("Item")
                    .a("ID", &s[0..4])
                    .a("Easy", &s[4..5])
                    .a("AwardItem", r.i32("ItemId"))
                    .a("Count", r.i32("BeginData")),
            );
        }
    }
    create_compress_xml(app, &finish(result, true), "fightlabdropitemlist_out", false)
}

// ---------------------------------------------------------------- gmtipallbyids

/// gmtipallbyids: the edicts in force today, each with ID replaced by the first of `ids`.
async fn gm_tip_all_by_ids(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let mut value = false;
    let mut message = "Fail!".to_string();
    let ids: Option<Vec<String>> = ctx.req("ids").filter(|p| !p.is_empty()).map(|p| p.split(',').map(str::to_string).collect());
    if let Some(ids) = ids {
        let edicts = rows(&ctx.app, DbName::Game, "SP_Edictum_All").await;
        let today = crate::legacy::now().date();
        let mut failed = false;
        for e in &edicts {
            let Some(id) = parse_net_int(&ids[0]) else {
                // int.Parse throws; the C# writes ex.ToString() (a .NET stack trace) as the message.
                message = "System.FormatException: Input string was not in a correct format.".into();
                failed = true;
                break;
            };
            let (begin, end) = (e.dt("BeginDate"), e.dt("EndDate"));
            if end.date() > today && begin.date() <= today {
                result.add(
                    El::new("Item")
                        .a("ID", id)
                        .a("Title", e.str("Title"))
                        .a("BeginDate", ymd_hms(&begin))
                        .a("BeginTime", ymd_hms(&e.dt("BeginTime")))
                        .a("EndDate", ymd_hms(&end))
                        .a("EndTime", ymd_hms(&e.dt("EndTime")))
                        .a("Text", e.str("Text"))
                        .a("IsExist", e.bool("IsExist")),
                );
            }
        }
        if !failed {
            value = true;
            message = "Success!".into();
        }
    }
    result.set("value", value);
    result.set("message", message);
    Ok(Resp::typed("text/plain", result.to_xml()))
}

// ---------------------------------------------------------------- ItemStrengthenList

async fn item_strengthen_list(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_item_strengthen_list(&ctx.app.clone()).await))
}

/// ItemStrengthenList.Bulid (no admin check): SP_Item_Strengthen_All -> CreateStrengthenInfo.
pub async fn build_item_strengthen_list(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Item_Strengthen_All", None, "ItemStrengthenList", |r| {
        El::new("Item")
            .a("StrengthenLevel", r.i32("StrengthenLevel"))
            .a("Rock", r.i32("Rock"))
            .a("Rock1", r.i32("Rock1"))
            .a("Rock2", r.i32("Rock2"))
            .a("Rock3", r.i32("Rock3"))
            .a("StoneLevelMin", r.i32("StoneLevelMin"))
    })
    .await
}

// ---------------------------------------------------------------- LoadBoxTemp

async fn load_box_temp(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_load_box_temp(&app)).await
}

/// LoadBoxTemp.Bulid: SP_ItemsBox_All -> CreateItemBoxInfo.
pub async fn build_load_box_temp(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_ItemsBox_All", None, "LoadBoxTemp", |r| {
        El::new("Item")
            .a("ID", r.i32("ID"))
            .a("TemplateId", r.i32("TemplateId"))
            .a("StrengthenLevel", r.i32("StrengthenLevel"))
            .a("IsBind", r.bool("IsBind"))
            .a("ItemCount", r.i32("ItemCount"))
            .a("LuckCompose", r.i32("LuckCompose"))
            .a("DefendCompose", r.i32("DefendCompose"))
            .a("AttackCompose", r.i32("AttackCompose"))
            .a("AgilityCompose", r.i32("AgilityCompose"))
            .a("ItemValid", r.i32("ItemValid"))
            .a("IsTips", r.i32("IsTips"))
    })
    .await
}

// ---------------------------------------------------------------- LoadItemsCategory

async fn load_items_category(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_load_items_category(&ctx.app.clone()).await))
}

/// LoadItemsCategory.Bulid (no admin check): SP_Items_Category_All -> CreateCategoryInfo.
pub async fn build_load_items_category(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Items_Category_All", None, "LoadItemsCategory", |r| {
        El::new("Item").a("ID", r.i32("ID")).a("Name", r.str("Name")).a("Place", r.i32("Place")).a("Remark", r.str("Remark"))
    })
    .await
}

// ---------------------------------------------------------------- LoadMapsItems

async fn load_maps_items(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_load_maps_items(&app)).await
}

/// LoadMapsItems.Bulid: MapBussiness.GetAllMap -> CreateMapInfo.
pub async fn build_load_maps_items(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_Maps_All", None, "LoadMapsItems", |r| {
        El::new("Item")
            .a("ID", r.i32("ID"))
            .a("Name", r.str("Name"))
            .a("Description", r.str("Description"))
            .a("ForegroundWidth", r.i32("ForegroundWidth"))
            .a("ForegroundHeight", r.i32("ForegroundHeight"))
            .a("BackroundWidht", r.i32("BackroundWidht"))
            .a("BackroundHeight", r.i32("BackroundHeight"))
            .a("DeadWidth", r.i32("DeadWidth"))
            .a("DeadHeight", r.i32("DeadHeight"))
            .a("Weight", r.i32("Weight"))
            .a("DragIndex", r.i32("DragIndex"))
            .a("ForePic", r.str("ForePic"))
            .a("BackPic", r.str("BackPic"))
            .a("DeadPic", r.str("DeadPic"))
            .a("Pic", r.str("Pic"))
            .a("BackMusic", r.str("BackMusic"))
            .a("Remark", r.str("Remark"))
            .a("Type", r.i32("Type") as u8)
    })
    .await
}

// ---------------------------------------------------------------- LoadPVEItems

async fn load_pve_items(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_load_pve_items(&app)).await
}

/// LoadPVEItems.Bulid: PveBussiness.GetAllPveInfos -> CreatePveInfo.
pub async fn build_load_pve_items(app: &App) -> String {
    simple_list(app, DbName::Game, "SP_PveInfos_All", None, "LoadPVEItems", |r| {
        El::new("Item")
            .a("ID", r.i32("Id"))
            .a("Name", r.str("Name"))
            .a("Type", r.i32("Type"))
            .a("LevelLimits", r.i32("LevelLimits"))
            .a("SimpleTemplateIds", r.str("SimpleTemplateIds"))
            .a("NormalTemplateIds", r.str("NormalTemplateIds"))
            .a("HardTemplateIds", r.str("HardTemplateIds"))
            .a("TerrorTemplateIds", r.str("TerrorTemplateIds"))
            .a("Pic", r.str("Pic"))
            .a("Description", r.str("Description"))
            .a("Ordering", r.i32("Ordering"))
            .a("AdviceTips", r.str("AdviceTips"))
            .a("BossFightNeedMoney", r.str("BossFightNeedMoney"))
    })
    .await
}

// ---------------------------------------------------------------- loadpetfightproperty / moe

/// The pet builders nest the items in `<ItemTemplate>`.
async fn pet_list(app: &App, procedure: &str, file: &str, item: fn(&R) -> El) -> String {
    let mut template = El::new("ItemTemplate");
    for r in rows(app, DbName::Game, procedure).await.iter() {
        template.add(item(r));
    }
    let result = finish(El::new("Result").c(template), true);
    create_compress_xml(app, &result, &format!("{file}_out"), false);
    create_compress_xml(app, &result, file, true)
}

async fn load_pet_fight_property(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_load_pet_fight_property(&app)).await
}

/// loadpetfightproperty.Bulid: SP_PetFightProperty_All -> CreatePetFightProterpy.
pub async fn build_load_pet_fight_property(app: &App) -> String {
    pet_list(app, "SP_PetFightProperty_All", "loadpetfightproperty", |r| {
        let mut x = El::new("Item");
        for k in ["ID", "Exp", "Attack", "Agility", "Defence", "Lucky", "Blood"] {
            x.set(k, r.i32(k));
        }
        x
    })
    .await
}

async fn load_pet_moe_property(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_load_pet_moe_property(&app)).await
}

/// loadpetmoeproperty.Bulid: SP_Pet_Moe_Property_All -> CreatePetMoePropertyItems.
pub async fn build_load_pet_moe_property(app: &App) -> String {
    pet_list(app, "SP_Pet_Moe_Property_All", "loadpetmoeproperty", |r| {
        let mut x = El::new("Item");
        for k in ["Level", "Attack", "Lucky", "Agility", "Blood", "Defence", "Guard", "Exp"] {
            x.set(k, r.i32(k));
        }
        x
    })
    .await
}
