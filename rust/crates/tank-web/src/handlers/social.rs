//! Guild (Consortia*), friends (IM*), marriage / apprenticeship lists, mail, gifts, daily log,
//! auction and farm handlers of Tank.Request.
//!
//! The C# readers unbox columns directly (`(int)reader["X"]`): a NULL or missing column throws,
//! the Bussiness method catches it and returns what it had read so far (a list stops at that row,
//! a single read gives null). `row_ok` mirrors that with each reader's list of such columns.

use chrono::{Datelike, Local, NaiveDateTime, Timelike};
use ddt_core::netfmt::dt_str;
use ddt_core::{DbName, El, P, R};

use crate::app::App;
use crate::ctx::{parse_net_bool, parse_net_int, Ctx, HandlerResult, Resp};
use crate::legacy::{convert_sql, now, url_decode};
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/ConsortiaAllyList.ashx", crate::h!(consortia_ally_list));
    r.add("/Request/ConsortiaApplyAllyList.ashx", crate::h!(consortia_apply_ally_list));
    r.add("/Request/ConsortiaApplyUsersList.ashx", crate::h!(consortia_apply_users_list));
    r.add("/Request/ConsortiaDutyList.ashx", crate::h!(consortia_duty_list));
    r.add("/Request/ConsortiaEquipControl.ashx", crate::h!(consortia_equip_control));
    r.add("/Request/ConsortiaEquipControlList.ashx", crate::h!(consortia_equip_control_list));
    r.add("/Request/ConsortiaEventList.ashx", crate::h!(consortia_event_list));
    r.add("/Request/ConsortiaIMList.ashx", crate::h!(consortia_im_list));
    r.add("/Request/ConsortiaInviteUsersList.ashx", crate::h!(consortia_invite_users_list));
    r.add("/Request/ConsortiaList.ashx", crate::h!(consortia_list));
    r.add("/Request/ConsortiaNameCheck.ashx", crate::h!(consortia_name_check));
    r.add("/Request/ConsortiaUsersList.ashx", crate::h!(consortia_users_list));
    r.add("/Request/RenameConsortiaName.ashx", crate::h!(rename_consortia_name));
    r.add("/Request/IMFriendsBbs.ashx", crate::h!(im_friends_bbs));
    r.add("/Request/IMFriendsGood.ashx", crate::h!(im_friends_good));
    r.add("/Request/IMListLoad.ashx", crate::h!(im_list_load));
    // AdvanceQuestionRead.ashx names Class="Tank.Request.IMListLoad".
    r.add("/Request/AdvanceQuestionRead.ashx", crate::h!(im_list_load));
    r.add("/Request/IMRecentContactsList.ashx", crate::h!(im_recent_contacts_list));
    r.add("/Request/MarryInfoPageList.ashx", crate::h!(marry_info_page_list));
    r.add("/Request/ApprenticeshipClubList.ashx", crate::h!(apprenticeship_club_list));
    r.add("/Request/UserApprenticeshipInfoList.ashx", crate::h!(user_apprenticeship_info_list));
    r.add("/Request/MailSenderList.ashx", crate::h!(mail_sender_list));
    r.add("/Request/LoadUserMail.ashx", crate::h!(load_user_mail));
    r.add("/Request/GiftRecieveLog.ashx", crate::h!(gift_recieve_log));
    r.add("/Request/giftsendlog.ashx", crate::h!(gift_send_log));
    r.add("/Request/dailyloglist.ashx", crate::h!(daily_log_list));
    r.add("/Request/AuctionPageList.ashx", crate::h!(auction_page_list));
    r.add("/Request/FarmGetUserFieldInfos.ashx", crate::h!(farm_get_user_field_infos));
    r.add("/Request/FarmGetUserFieldInfosSingle.ashx", crate::h!(farm_get_user_field_infos_single));
}

// ---------------------------------------------------------------- shared helpers

const PLAIN: &str = "text/plain";

fn plain(result: &El) -> Resp {
    Resp::typed(PLAIN, result.to_xml())
}

/// `context.Response.BinaryWrite(StaticFunction.Compress(result.ToString(false)))`.
fn compressed(result: &El) -> Resp {
    Resp::bytes(PLAIN, ddt_core::zlib::compress(result.to_xml().as_bytes()))
}

/// `int.Parse(context.Request[name])` inside a try: None when it would throw.
fn int_param(ctx: &Ctx, name: &str) -> Option<i32> {
    ctx.req(name).and_then(parse_net_int)
}

fn bool_param(ctx: &Ctx, name: &str) -> Option<bool> {
    ctx.req(name).and_then(parse_net_bool)
}

/// `csFunction.ConvertSql(HttpUtility.UrlDecode(value))`: None (a NullReferenceException) when
/// the parameter is missing.
fn sql_text(v: Option<&str>) -> Option<String> {
    v.map(|s| convert_sql(&url_decode(s)))
}

/// `DateTime.ToString("yyyy-MM-dd HH:mm:ss")`.
fn ymd_hms(dt: &NaiveDateTime) -> String {
    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// `new XAttribute(name, DateTime.Now)`: a Local DateTime, so XmlConvert adds the UTC offset.
fn now_xml_local() -> String {
    let n = Local::now();
    let ticks = n.nanosecond() / 100;
    let frac = if ticks == 0 { String::new() } else { format!(".{}", format!("{ticks:07}").trim_end_matches('0')) };
    format!("{}{}{}", n.format("%Y-%m-%dT%H:%M:%S"), frac, n.format("%:z"))
}

/// Whether a C# reader gets through this row: `hard` columns are unboxed (throw on NULL or when
/// missing), `soft` ones only read with ToString() (throw when missing).
fn row_ok(r: &R, hard: &[&str], soft: &[&str]) -> bool {
    hard.iter().all(|c| r.has(c) && !r.is_null(c)) && soft.iter().all(|c| r.has(c))
}

/// The rows a C# list reader keeps: everything before the first row it throws on.
fn rows_until<'a>(rows: &'a [R], hard: &[&str], soft: &[&str]) -> &'a [R] {
    let n = rows.iter().position(|r| !row_ok(r, hard, soft)).unwrap_or(rows.len());
    &rows[..n]
}

/// BaseBussiness.GetPage: SP_CustomPage, giving the rows and the total (empty and 0 on errors).
async fn get_page(
    app: &App,
    query: &str,
    where_: &str,
    page: i32,
    size: i32,
    show: &str,
    order: &str,
    key: &str,
) -> (Vec<R>, i32) {
    let res = app
        .db
        .call(
            DbName::Player,
            "SP_CustomPage",
            &[
                ("@QueryStr", query.into()),
                ("@QueryWhere", where_.into()),
                ("@PageSize", size.into()),
                ("@PageCurrent", page.into()),
                ("@FdShow", show.into()),
                ("@FdOrder", order.into()),
                ("@FdKey", key.into()),
                ("@TotalRow", 0.into()),
            ],
        )
        .await;
    match res {
        Ok(res) => match res.out_i32("@TotalRow") {
            Some(total) => (res.into_rows(), total),
            None => (Vec::new(), 0),
        },
        Err(e) => {
            tracing::error!("SP_CustomPage {query}: {e:#}");
            (Vec::new(), 0)
        }
    }
}

/// The shape of the paged list handlers: items, then total/value/message (written first).
fn paged(items: Vec<El>, total: i32, ok: bool) -> El {
    let mut result = El::new("Result");
    for i in items {
        result.add(i);
    }
    result.set("total", total);
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result
}

async fn proc_rows(app: &App, db: DbName, name: &str, params: &[(&str, P)]) -> Vec<R> {
    match app.db.call(db, name, params).await {
        Ok(r) => r.into_rows(),
        Err(e) => {
            tracing::error!("{name}: {e:#}");
            Vec::new()
        }
    }
}

// ---------------------------------------------------------------- Consortia lists

/// ConsortiaBussiness.GetConsortiaByAlly: SP_Consortia_Ally_Neutral as (other guild, state), in
/// reading order; a duplicate key throws (Dictionary.Add) and ends the reading.
async fn consortia_by_ally(app: &App, consortia_id: i32) -> Vec<(i32, i32)> {
    let rows = proc_rows(app, DbName::Player, "SP_Consortia_Ally_Neutral", &[("@ConsortiaID", consortia_id.into())]).await;
    let mut out: Vec<(i32, i32)> = Vec::new();
    for r in &rows {
        if !row_ok(r, &["Consortia1ID", "State"], &[]) {
            break;
        }
        let c1 = r.i32("Consortia1ID");
        let key = if c1 != consortia_id {
            c1
        } else {
            if !row_ok(r, &["Consortia2ID"], &[]) {
                break;
            }
            r.i32("Consortia2ID")
        };
        if out.iter().any(|(k, _)| *k == key) {
            break;
        }
        out.push((key, r.i32("State")));
    }
    out
}

async fn consortia_ally_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            int_param(ctx, "state")?,
        ))
    })();
    if let Some((page, size, _order, consortia_id, state)) = params {
        let name = convert_sql(&url_decode(ctx.req("name").unwrap_or("")));
        let ally = consortia_by_ally(&app, consortia_id).await;
        let mut where_ = format!(" IsExist=1 and ConsortiaID<>{consortia_id}");
        if state != -1 {
            let mut ids = String::new();
            for (k, _) in &ally {
                ids.push_str(&format!("{k},"));
            }
            ids.push('0');
            if state != 0 {
                where_ = format!("{where_} and ConsortiaID in ({ids}) ");
            } else {
                where_ = format!("{where_} and ConsortiaID not in ({ids}) ");
            }
        }
        if !name.is_empty() {
            where_ = format!("{where_} and ConsortiaName like '%{name}%' ");
        }
        let (rows, t) = get_page(&app, "Consortia", &where_, page, size, "*", "ConsortiaID", "ConsortiaID").await;
        total = t;
        let date = ymd_hms(&now());
        for r in rows_until(&rows, &["ConsortiaID", "Count", "Repute", "Level", "Honor", "Riches"], &["ConsortiaName", "ChairmanName", "Description"]) {
            let id = r.i32("ConsortiaID");
            let state = ally.iter().find(|(k, _)| *k == id).map(|(_, s)| *s).unwrap_or(0);
            items.push(
                El::new("Item")
                    .a("ID", 0)
                    .a("ChairmanName", r.str("ChairmanName"))
                    .a("ConsortiaID", id)
                    .a("ConsortiaName", r.str("ConsortiaName"))
                    .a("Count", r.i32("Count"))
                    .a("Honor", r.i32("Honor"))
                    .a("State", state)
                    .a("Date", &date)
                    .a("Level", r.i32("Level"))
                    .a("IsApply", false)
                    .a("Description", r.str("Description"))
                    .a("Riches", r.i32("Riches"))
                    .a("Repute", r.i32("Repute")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_apply_ally_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            int_param(ctx, "applyID")?,
            int_param(ctx, "state")?,
        ))
    })();
    if let Some((page, size, order, consortia_id, apply_id, state)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if consortia_id != -1 {
            where_.push_str(&format!(" and Consortia2ID ={consortia_id} "));
        }
        if apply_id != -1 {
            where_.push_str(&format!(" and ID ={apply_id} "));
        }
        if state != -1 {
            where_.push_str(&format!(" and State ={state} "));
        }
        let mut fd = match order {
            1 => "Repute",
            2 => "ChairmanName",
            3 => "Count",
            4 => "Level",
            5 => "Honor",
            _ => "ConsortiaName",
        }
        .to_string();
        fd.push_str(",ID ");
        let (rows, t) = get_page(&app, "V_Consortia_Apply_Ally", &where_, page, size, "*", &fd, "ID").await;
        total = t;
        let hard = ["ID", "CelebCount", "Consortia1ID", "Consortia2ID", "Count", "Date", "Honor", "IsExist", "Repute", "State", "Level"];
        let soft = ["ChairmanName", "ConsortiaName", "Remark", "Description"];
        for r in rows_until(&rows, &hard, &soft) {
            items.push(
                El::new("Item")
                    .a("ID", r.i32("ID"))
                    .a("CelebCount", r.i32("CelebCount"))
                    .a("ChairmanName", r.str("ChairmanName"))
                    .a("ConsortiaID", r.i32("Consortia1ID"))
                    .a("ConsortiaName", r.str("ConsortiaName"))
                    .a("Count", r.i32("Count"))
                    .a("Date", ymd_hms(&r.dt("Date")))
                    .a("Honor", r.i32("Honor"))
                    .a("Remark", r.str("Remark"))
                    .a("Level", r.i32("Level"))
                    .a("Description", r.str("Description"))
                    .a("Repute", r.i32("Repute")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_apply_users_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            int_param(ctx, "applyID")?,
            int_param(ctx, "userID")?,
        ))
    })();
    if let Some((page, size, order, consortia_id, apply_id, user_id)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if consortia_id != -1 {
            where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
        }
        if apply_id != -1 {
            where_.push_str(&format!(" and ID ={apply_id} "));
        }
        if user_id != -1 {
            where_.push_str(&format!(" and UserID ='{user_id}' "));
        }
        let fd = match order {
            1 => "UserName,ID",
            2 => "ApplyDate,ID",
            _ => "ID",
        };
        let (rows, t) = get_page(&app, "V_Consortia_Apply_Users", &where_, page, size, "*", fd, "ID").await;
        total = t;
        let hard = [
            "ID", "ApplyDate", "ConsortiaID", "ChairmanID", "IsExist", "UserID", "Grade", "typeVIP", "Win", "Total", "Repute", "FightPower",
            "IsOldPlayer", "Offer",
        ];
        let soft = ["ConsortiaName", "ChairmanName", "Remark", "UserName"];
        for r in rows_until(&rows, &hard, &soft) {
            items.push(
                El::new("Item")
                    .a("ID", r.i32("ID"))
                    .a("ApplyDate", ymd_hms(&r.dt("ApplyDate")))
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("ConsortiaName", r.str("ConsortiaName"))
                    .a("Remark", r.str("Remark"))
                    .a("UserID", r.i32("UserID"))
                    .a("UserName", r.str("UserName"))
                    .a("UserLevel", r.i32("Grade"))
                    .a("Win", r.i32("Win"))
                    .a("Total", r.i32("Total"))
                    .a("Repute", r.i32("Repute")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_duty_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            int_param(ctx, "dutyID")?,
        ))
    })();
    if let Some((page, size, order, consortia_id, duty_id)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if consortia_id != -1 {
            where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
        }
        if duty_id != -1 {
            where_.push_str(&format!(" and DutyID ={duty_id} "));
        }
        let fd = if order == 1 { "DutyName,DutyID " } else { "Level,DutyID " };
        let (rows, t) = get_page(&app, "Consortia_Duty", &where_, page, size, "*", fd, "DutyID").await;
        total = t;
        for r in rows_until(&rows, &["DutyID", "ConsortiaID", "IsExist", "Right", "Level"], &["DutyName"]) {
            items.push(
                El::new("Item")
                    .a("DutyID", r.i32("DutyID"))
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("DutyName", r.str("DutyName"))
                    .a("Right", r.i32("Right"))
                    .a("Level", r.i32("Level")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

/// ConsortiaEquipControl: GetConsortiaEuqipRiches for types 1-2 and levels 1-10 (100 riches
/// when the guild has no row).
async fn consortia_equip_control(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    if let Some(consortia_id) = int_param(ctx, "consortiaID") {
        for t in 1..3 {
            for level in 1..11 {
                let rows = proc_rows(
                    &app,
                    DbName::Player,
                    "SP_Consortia_Equip_Control_Single",
                    &[("@ConsortiaID", consortia_id.into()), ("@Level", level.into()), ("@Type", t.into())],
                )
                .await;
                let (ty, lv, riches) = match rows.first() {
                    Some(r) if row_ok(r, &["ConsortiaID", "Level", "Riches", "Type"], &[]) => (r.i32("Type"), r.i32("Level"), r.i32("Riches")),
                    _ => (t, level, 100),
                };
                items.push(El::new("Item").a("type", ty).a("level", lv).a("riches", riches));
                total += 1;
            }
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_equip_control_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| Some((int_param(ctx, "consortiaID")?, int_param(ctx, "level")?, int_param(ctx, "type")?)))();
    if let Some((consortia_id, level, ty)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if consortia_id != -1 {
            where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
        }
        if level != -1 {
            where_.push_str(&format!(" and Level ={level} "));
        }
        if ty != -1 {
            where_.push_str(&format!(" and Type ={ty} "));
        }
        let (rows, t) = get_page(&app, "Consortia_Equip_Control", &where_, 1, 10, "*", "ConsortiaID ", "ConsortiaID").await;
        total = t;
        for r in rows_until(&rows, &["ConsortiaID", "Level", "Riches", "Type"], &[]) {
            items.push(
                El::new("Item")
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("Level", r.i32("Level"))
                    .a("Riches", r.i32("Riches"))
                    .a("Type", r.i32("Type")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_event_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| Some((int_param(ctx, "page")?, int_param(ctx, "size")?, int_param(ctx, "order")?, int_param(ctx, "consortiaID")?)))();
    if let Some((page, size, _order, consortia_id)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if consortia_id != -1 {
            where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
        }
        let (rows, t) = get_page(&app, "Consortia_Event", &where_, page, size, "*", "Date desc,ID ", "ID").await;
        total = t;
        for r in rows_until(&rows, &["ID", "ConsortiaID", "Date", "Type", "EventValue"], &["NickName", "ManagerName"]) {
            items.push(
                El::new("Item")
                    .a("ID", r.i32("ID"))
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("Date", ymd_hms(&r.dt("Date")))
                    .a("Type", r.i32("Type"))
                    .a("Remark", dt_str(&now()))
                    .a("NickName", r.str("NickName"))
                    .a("EventValue", r.i32("EventValue"))
                    .a("ManagerName", r.str("ManagerName")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

const CONSORTIA_USER_HARD: &[&str] = &[
    "ID", "ConsortiaID", "DutyID", "IsExist", "RatifierID", "UserID", "Grade", "GP", "Repute", "State", "Right", "Offer", "Hide", "Level",
    "LastDate", "Sex", "IsBanChat", "Win", "Total", "Escape", "RichesOffer", "RichesRob", "AchievementPoint", "Honor", "Nimbus",
    "FightPower", "typeVIP", "VIPLevel",
];
const CONSORTIA_USER_SOFT: &[&str] = &["DutyName", "RatifierName", "Remark", "UserName", "Colors", "Style", "Skin", "LoginName"];

/// ConsortiaBussiness.GetConsortiaUsersPage over V_Consortia_Users.
async fn consortia_users_page(app: &App, page: i32, size: i32, order: i32, consortia_id: i32, user_id: i32, state: i32) -> (Vec<R>, i32) {
    let mut where_ = String::from(" IsExist=1 ");
    if consortia_id != -1 {
        where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
    }
    if user_id != -1 {
        where_.push_str(&format!(" and UserID ={user_id} "));
    }
    if state != -1 {
        where_.push_str(&format!(" and state ={state} "));
    }
    let col = match order {
        1 => "DutyID",
        2 => "Grade",
        3 => "Repute",
        4 => "GP",
        5 => "State",
        6 => "Offer",
        _ => "UserName",
    };
    let fd = format!("{col},ID ");
    let (rows, total) = get_page(app, "V_Consortia_Users", &where_, page, size, "*", &fd, "ID").await;
    let n = rows_until(&rows, CONSORTIA_USER_HARD, CONSORTIA_USER_SOFT).len();
    let mut rows = rows;
    rows.truncate(n);
    (rows, total)
}

/// FlashUtils.CreateConsortiaUserInfo.
fn consortia_user_info(r: &R) -> El {
    let state = if r.i32("State") == 1 { 1 } else { 0 };
    El::new("Item")
        .a("ID", r.i32("ID"))
        .a("ConsortiaID", r.i32("ConsortiaID"))
        .a("DutyID", r.i32("DutyID"))
        .a("DutyName", r.str("DutyName"))
        .a("GP", r.i32("GP"))
        .a("Level", r.i32("Level"))
        .a("Grade", r.i32("Grade"))
        .a("Right", r.i32("Right"))
        .a("DutyLevel", r.i32("Level"))
        .a("Offer", r.i32("Offer"))
        .a("RatifierID", r.i32("RatifierID"))
        .a("RatifierName", r.str("RatifierName"))
        .a("Remark", r.str("Remark"))
        .a("Repute", r.i32("Repute"))
        .a("State", state)
        .a("UserID", r.i32("UserID"))
        .a("Hide", r.i32("Hide"))
        .a("Colors", r.str("Colors"))
        // GetConsortiaUsersPage assigns Skin to itself, so it stays null.
        .a("Skin", "")
        .a("Style", r.str("Style"))
        .a("LastDate", ymd_hms(&r.dt("LastDate")))
        .a("Sex", r.bool("Sex"))
        .a("IsBanChat", r.bool("IsBanChat"))
        .a("WinCount", r.i32("Win"))
        .a("TotalCount", r.i32("Total"))
        .a("EscapeCount", r.i32("Escape"))
        .a("RichesOffer", r.i32("RichesOffer"))
        .a("RichesRob", r.i32("RichesRob"))
        .a("Nimbus", r.i32("Nimbus"))
        .a("LoginName", r.str("LoginName"))
        .a("UserName", r.str("UserName"))
        .a("FightPower", r.i32("FightPower"))
        .a("Rank", r.str("Honor"))
        .a("AchievementPoint", r.i32("AchievementPoint"))
        .a("IsDiplomatism", true)
        .a("IsDownGrade", true)
        .a("IsEditorPlacard", true)
        .a("IsEditorDescription", true)
        .a("IsExpel", true)
        .a("IsEditorUser", true)
        .a("IsInvite", false)
        .a("IsManageDuty", true)
        .a("IsUpGrade", false)
        .a("typeVIP", r.i32("typeVIP") as u8)
        .a("VIPLevel", r.i32("VIPLevel"))
        .a("IsRatify", true)
        .a("IsChat", true)
        .a("TotalRichesOffer", r.i32("RichesOffer").wrapping_add(r.i32("RichesRob")))
}

/// FlashUtils.CreateConsortiaIMInfo.
fn consortia_im_info(r: &R) -> El {
    let state = if r.i32("State") == 1 { 1 } else { 0 };
    El::new("Item")
        .a("ID", r.i32("ID"))
        .a("ConsortiaID", r.i32("ConsortiaID"))
        .a("DutyID", r.i32("DutyID"))
        .a("DutyName", r.str("DutyName"))
        .a("GP", r.i32("GP"))
        .a("Grade", r.i32("Grade"))
        .a("Level", r.i32("Level"))
        .a("Offer", r.i32("Offer"))
        .a("Remark", r.str("Remark"))
        .a("Repute", r.i32("Repute"))
        .a("State", state)
        .a("UserID", r.i32("UserID"))
        .a("Hide", r.i32("Hide"))
        .a("Colors", r.str("Colors"))
        .a("Skin", "")
        .a("Style", r.str("Style"))
        .a("LastDate", ymd_hms(&r.dt("LastDate")))
        .a("Sex", r.bool("Sex"))
        .a("LoginName", r.str("LoginName"))
        .a("NickName", r.str("UserName"))
}

async fn consortia_im_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let Some(id) = int_param(ctx, "id") {
        // GetConsortiaSingle: null when the row is missing or a column throws.
        let rows = proc_rows(&app, DbName::Player, "SP_Consortia_Single", &[("@ID", id.into())]).await;
        let hard = [
            "ConsortiaID", "BuildDate", "CelebCount", "ChairmanID", "typeVIP", "VIPLevel", "CreatorID", "Honor", "IsExist", "Level", "MaxCount",
            "Port", "Repute", "Count", "Riches", "DeductDate", "StoreLevel", "SmithLevel", "ShopLevel", "SkillLevel",
        ];
        let soft = ["ChairmanName", "ConsortiaName", "CreatorName", "Description", "Placard", "IP", "DateOpenTask"];
        if let Some(r) = rows.first().filter(|r| row_ok(r, &hard, &soft)) {
            result.set("Level", r.i32("Level"));
            result.set("Repute", r.i32("Repute"));
        }
        let (rows, _) = consortia_users_page(&app, 1, 1000, -1, id, -1, -1).await;
        for r in &rows {
            result.add(consortia_im_info(r));
        }
        ok = true;
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(Resp::text(result.to_xml()))
}

async fn consortia_invite_users_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "userID")?,
            int_param(ctx, "inviteID")?,
        ))
    })();
    if let Some((page, size, order, user_id, invite_id)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if user_id != -1 {
            where_.push_str(&format!(" and UserID ={user_id} "));
        }
        if invite_id != -1 {
            // sic: the C# filters on UserID again.
            where_.push_str(&format!(" and UserID ={invite_id} "));
        }
        let mut fd = match order {
            1 => "Repute",
            2 => "ChairmanName",
            3 => "Count",
            4 => "CelebCount",
            5 => "Honor",
            _ => "ConsortiaName",
        }
        .to_string();
        fd.push_str(",ID ");
        let (rows, t) = get_page(&app, "V_Consortia_Invite", &where_, page, size, "*", &fd, "ID").await;
        total = t;
        let hard = ["ID", "CelebCount", "ConsortiaID", "Count", "Honor", "InviteDate", "InviteID", "IsExist", "Repute", "UserID"];
        let soft = ["ChairmanName", "ConsortiaName", "InviteName", "Remark", "UserName"];
        for r in rows_until(&rows, &hard, &soft) {
            items.push(
                El::new("Item")
                    .a("ID", r.i32("ID"))
                    .a("CelebCount", r.i32("CelebCount"))
                    .a("ChairmanName", r.str("ChairmanName"))
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("ConsortiaName", r.str("ConsortiaName"))
                    .a("Count", r.i32("Count"))
                    .a("Honor", r.i32("Honor"))
                    .a("InviteDate", r.dt("InviteDate"))
                    .a("InviteID", r.i32("InviteID"))
                    .a("InviteName", r.str("InviteName"))
                    .a("Remark", r.str("Remark"))
                    .a("Repute", r.i32("Repute"))
                    .a("UserID", r.i32("UserID"))
                    .a("UserName", r.str("UserName")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

async fn consortia_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            sql_text(ctx.req("name"))?,
            int_param(ctx, "level")?,
            int_param(ctx, "openApply")?,
        ))
    })();
    if let Some((page, size, order, consortia_id, name, level, open_apply)) = params {
        let mut where_ = String::from(" IsExist=1 ");
        if !name.is_empty() {
            where_.push_str(&format!(" and ConsortiaName like '%{name}%' "));
        }
        if consortia_id != -1 {
            where_.push_str(&format!(" and ConsortiaID ={consortia_id} "));
        }
        if level != -1 {
            where_.push_str(&format!(" and Level ={level} "));
        }
        if open_apply != -1 {
            where_.push_str(&format!(" and OpenApply ={open_apply} "));
        }
        let col = match order {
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
        let fd = format!("{col},ConsortiaID ");
        let (rows, t) = get_page(&app, "V_Consortia", &where_, page, size, "*", &fd, "ConsortiaID").await;
        total = t;
        let hard = [
            "ConsortiaID", "BuildDate", "CelebCount", "ChairmanID", "CreatorID", "Honor", "IsExist", "Level", "MaxCount", "Port", "Repute",
            "Count", "Riches", "DeductDate", "AddDayHonor", "AddDayRiches", "AddWeekHonor", "AddWeekRiches", "LastDayRiches", "OpenApply",
            "StoreLevel", "SmithLevel", "ShopLevel", "SkillLevel", "BadgeType", "BadgeID", "ValidDate",
        ];
        let soft = ["ChairmanName", "ConsortiaName", "CreatorName", "Description", "Placard", "IP", "BadgeName", "BadgeBuyTime"];
        for r in rows_until(&rows, &hard, &soft) {
            items.push(
                El::new("Item")
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("BuildDate", ymd_hms(&r.dt("BuildDate")))
                    .a("CelebCount", r.i32("CelebCount"))
                    .a("ChairmanID", r.i32("ChairmanID"))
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
                    .a("FightPower", 0)
                    .a("DeductDate", ymd_hms(&r.dt("DeductDate")))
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
                    .a("ValidDate", r.i32("ValidDate")),
            );
        }
        ok = true;
    }
    Ok(compressed(&paged(items, total, ok)))
}

async fn consortia_name_check(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut ok = false;
    let mut message = app.lang.t("Tank.Request.ConsortiaCheck.Exist", &[]);
    if let Some(name) = sql_text(ctx.req("NickName")) {
        // Encoding.Default is UTF-8 on .NET Core.
        if name.len() <= 14 {
            if !name.is_empty() {
                let res = app.db.call(DbName::Player, "SP_Consortia_CheckByName", &[("@ConsortiaName", name.as_str().into())]).await;
                // Any error is rethrown and caught: value false, the "Exist" message stays.
                if let Ok(res) = res {
                    if res.rows().is_empty() {
                        ok = true;
                        message = app.lang.t("Tank.Request.ConsortiaCheck.Right", &[]);
                    }
                }
            }
        } else {
            message = app.lang.t("Tank.Request.ConsortiaCheck.Long", &[]);
        }
    }
    let result = El::new("Result").a("value", ok).a("message", message);
    Ok(plain(&result))
}

async fn consortia_users_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            int_param(ctx, "size")?,
            int_param(ctx, "order")?,
            int_param(ctx, "consortiaID")?,
            int_param(ctx, "userID")?,
            int_param(ctx, "state")?,
        ))
    })();
    if let Some((page, size, order, consortia_id, user_id, state)) = params {
        let (rows, t) = consortia_users_page(&app, page, size, order, consortia_id, user_id, state).await;
        total = t;
        for r in &rows {
            items.push(consortia_user_info(r));
        }
        ok = true;
    }
    let mut result = paged(items, total, ok);
    result.set("currentDate", ymd_hms(&now()));
    Ok(plain(&result))
}

// ---------------------------------------------------------------- RenameConsortiaName

/// CryptoHelper.RsaDecryt2(StaticFunction.RsaCryptor, src): base64, padded to the key size,
/// RSA PKCS#1 v1.5 with the "privateKey" setting (an RSAKeyValue XML).
fn rsa_decrypt2(app: &App, src: &str) -> anyhow::Result<Vec<u8>> {
    use base64::Engine;
    use num_bigint::BigUint;
    let key = app.setting("privateKey").ok_or_else(|| anyhow::anyhow!("no privateKey"))?;
    let field = |name: &str| -> anyhow::Result<BigUint> {
        let open = format!("<{name}>");
        let close = format!("</{name}>");
        let s = key.find(&open).ok_or_else(|| anyhow::anyhow!("privateKey has no {name}"))? + open.len();
        let e = key[s..].find(&close).ok_or_else(|| anyhow::anyhow!("privateKey has no {name}"))? + s;
        let b = base64::engine::general_purpose::STANDARD.decode(key[s..e].trim())?;
        Ok(BigUint::from_bytes_be(&b))
    };
    let n = field("Modulus")?;
    let d = field("D")?;
    let k = (n.bits() as usize).div_ceil(8);
    let cleaned: String = src.chars().filter(|c| !c.is_whitespace()).collect();
    let data = base64::engine::general_purpose::STANDARD.decode(cleaned)?;
    if data.len() > k {
        anyhow::bail!("data longer than the key");
    }
    let c = BigUint::from_bytes_be(&data);
    if c >= n {
        anyhow::bail!("data out of range");
    }
    let m = c.modpow(&d, &n).to_bytes_be();
    let mut em = vec![0u8; k - m.len()];
    em.extend_from_slice(&m);
    if em.len() < 11 || em[0] != 0 || em[1] != 2 {
        anyhow::bail!("bad padding");
    }
    let sep = em[2..].iter().position(|b| *b == 0).ok_or_else(|| anyhow::anyhow!("bad padding"))? + 2;
    if sep < 10 {
        anyhow::bail!("bad padding");
    }
    Ok(em[sep + 1..].to_vec())
}

async fn rename_consortia_name(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut ok = false;
    let mut message = app.lang.t("Tank.Request.RenameConsortiaName.Fail1", &[]);
    let p = ctx.req("p").map(str::to_string);
    if let Some(p) = p.filter(|p| !p.is_empty()) {
        match rsa_decrypt2(&app, &p).and_then(|bytes| {
            if bytes.len() < 7 {
                anyhow::bail!("decrypted text too short");
            }
            Ok(String::from_utf8_lossy(&bytes[7..]).into_owned())
        }) {
            Ok(text) => {
                let parts: Vec<&str> = text.split(',').collect();
                if parts.len() == 5 && app.players.login(parts[0], parts[1]) {
                    app.players.update(parts[0], parts[2]);
                    ok = true;
                    message = app.lang.t("Tank.Request.RenameConsortiaName.Success", &[]);
                }
            }
            Err(e) => {
                tracing::error!("RenameConsortiaName: {e:#}");
                ok = false;
                message = app.lang.t("Tank.Request.RenameConsortiaName.Fail2", &[]);
            }
        }
    }
    let result = El::new("Result").a("value", ok).a("message", message);
    Ok(plain(&result))
}

// ---------------------------------------------------------------- friends

/// The `item` rows of an XML document as DataSet.ReadXml infers them: (column, text) pairs.
fn xml_items(xml: &str) -> Option<Vec<Vec<(String, String)>>> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut items: Vec<Vec<(String, String)>> = Vec::new();
    let mut current: Option<Vec<(String, String)>> = None;
    let mut field: Option<String> = None;
    let mut text = String::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if current.is_none() && name == "item" {
                    current = Some(Vec::new());
                } else if current.is_some() {
                    field = Some(name);
                    text.clear();
                }
            }
            Event::Empty(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if current.is_none() && name == "item" {
                    items.push(Vec::new());
                } else if let Some(c) = current.as_mut() {
                    c.push((name, String::new()));
                }
            }
            Event::Text(t) => {
                if field.is_some() {
                    text.push_str(&t.unescape().ok()?);
                }
            }
            Event::CData(t) => {
                if field.is_some() {
                    text.push_str(&String::from_utf8_lossy(&t));
                }
            }
            Event::End(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).into_owned();
                if let Some(f) = field.take() {
                    if let Some(c) = current.as_mut() {
                        c.push((f, std::mem::take(&mut text)));
                    }
                } else if name == "item" {
                    if let Some(c) = current.take() {
                        items.push(c);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if items.is_empty() {
        None
    } else {
        Some(items)
    }
}

/// IMFriendsBbs: the agent's friend list (FriendInterface, POSTed as WebsResponse.GetPage does),
/// matched against SP_Users_FriendsBbs.
async fn im_friends_bbs(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let fail = |mut result: El| {
        result.set("value", false);
        result.set("message", "Fail!");
        Ok(plain(&result))
    };
    let uid = ctx.req("Uid").unwrap_or("").to_string();
    let xml = match app.setting("FriendInterface") {
        Some(url) if !url.is_empty() => {
            let url = crate::legacy::net_format(url, &[&uid]);
            match app.http.post(&url).header("Content-Type", "application/x-www-form-urlencoded").body("").send().await {
                Ok(r) if r.status().is_success() => r.text().await.unwrap_or_default(),
                _ => String::new(),
            }
        }
        _ => String::new(),
    };
    if xml.is_empty() {
        return fail(result);
    }
    let table = xml_items(&xml).unwrap_or_default();
    let mut names = String::new();
    for row in &table {
        match row.iter().find(|(k, _)| k == "UserName") {
            Some((_, v)) => names.push_str(&format!("{v},")),
            None => break,
        }
    }
    if names.chars().count() <= 1 {
        return fail(result);
    }
    let friends: Vec<&str> = names.split(',').collect();
    let mut conditions: Vec<String> = Vec::new();
    let mut temp = String::new();
    for f in &friends {
        if f.is_empty() {
            break;
        }
        if temp.chars().count() + f.chars().count() < 4000 {
            temp.push_str(f);
            temp.push(',');
        } else {
            conditions.push(std::mem::take(&mut temp));
        }
    }
    conditions.push(temp);
    let col = |row: &Vec<(String, String)>, name: &str| -> Option<String> { row.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()) };
    let mut ok = true;
    'outer: for cond in &conditions {
        let rows = proc_rows(&app, DbName::Player, "SP_Users_FriendsBbs", &[("@SearchUserName", cond.as_str().into())]).await;
        for r in rows_until(&rows, &["UserID"], &["NickName", "UserName"]) {
            let user_name = r.str("UserName");
            let Some(row) = table.iter().find(|row| col(row, "UserName").map(|v| v.to_lowercase() == user_name.to_lowercase()).unwrap_or(false)) else {
                ok = false;
                break 'outer;
            };
            let (Some(photo), Some(web), Some(other)) = (col(row, "Photo"), col(row, "PersonWeb"), col(row, "OtherName")) else {
                ok = false;
                break 'outer;
            };
            result.add(
                El::new("Item")
                    .a("NickName", r.str("NickName"))
                    .a("UserName", &user_name)
                    .a("UserId", r.i32("UserID"))
                    .a("Photo", photo)
                    .a("PersonWeb", web)
                    .a("IsExist", r.i32("UserID") > 0)
                    .a("OtherName", other),
            );
        }
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(plain(&result))
}

async fn im_friends_good(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let user_name: P = ctx.req("UserName").map(str::to_string).into();
    let rows = proc_rows(&app, DbName::Player, "SP_Users_Friends_Good", &[("@UserName", user_name)]).await;
    let mut result = El::new("Result");
    for r in rows_until(&rows, &[], &["UserName"]) {
        result.add(El::new("Item").a("UserName", r.str("UserName")));
    }
    result.set("value", true);
    result.set("message", "Success!");
    Ok(plain(&result))
}

const FRIEND_HARD: &[&str] = &[
    "AddDate", "FriendID", "Grade", "Hide", "ID", "IsExist", "Sex", "State", "UserID", "Offer", "Win", "Total", "Escape", "Relation", "Repute",
    "Nimbus", "apprenticeshipState",
];
const FRIEND_SOFT: &[&str] = &["Colors", "NickName", "Remark", "Style", "ConsortiaName", "UserName", "DutyName"];

/// PlayerBussiness.GetFriendsAll: SP_Users_Friends.
async fn friends_all(app: &App, user_id: i32) -> Vec<R> {
    let rows = proc_rows(app, DbName::Player, "SP_Users_Friends", &[("@UserID", user_id.into())]).await;
    let n = rows_until(&rows, FRIEND_HARD, FRIEND_SOFT).len();
    let mut rows = rows;
    rows.truncate(n);
    rows
}

async fn im_list_load(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let Some(id) = int_param(ctx, "id") {
        let rows = friends_all(&app, id).await;
        result.add(El::new("customList").a("ID", 0).a("Name", "Bạn bè"));
        for g in &rows {
            result.add(
                El::new("Item")
                    .a("ID", g.i32("FriendID"))
                    .a("NickName", g.str("NickName"))
                    .a("Birthday", now_xml_local())
                    .a("ApprenticeshipState", 0)
                    .a("LoginName", g.str("UserName"))
                    .a("Style", g.str("Style"))
                    .a("Sex", g.bool("Sex"))
                    .a("Colors", g.str("Colors"))
                    .a("Grade", g.i32("Grade"))
                    .a("Hide", g.i32("Hide"))
                    .a("ConsortiaName", g.str("ConsortiaName"))
                    .a("TotalCount", g.i32("Total"))
                    .a("EscapeCount", g.i32("Escape"))
                    .a("WinCount", g.i32("Win"))
                    .a("Offer", g.i32("Offer"))
                    .a("Relation", g.i32("Relation"))
                    .a("Repute", g.i32("Repute"))
                    .a("State", if g.i32("State") == 1 { 1 } else { 0 })
                    .a("Nimbus", g.i32("Nimbus"))
                    .a("DutyName", g.str("DutyName")),
            );
        }
        ok = true;
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(plain(&result))
}

async fn im_recent_contacts_list(_ctx: &mut Ctx) -> HandlerResult {
    Ok(plain(&El::new("Result").a("value", true).a("message", "Success!")))
}

// ---------------------------------------------------------------- marriage / apprenticeship

async fn marry_info_page_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        let page = int_param(ctx, "page")?;
        let name = sql_text(ctx.req("name"));
        let sex = bool_param(ctx, "sex")?;
        Some((page, name, sex))
    })();
    if let Some((page, name, sex)) = params {
        let mut where_ = if sex { " IsExist=1 and Sex=1 and UserExist=1" } else { " IsExist=1 and Sex=0 and UserExist=1" }.to_string();
        if let Some(name) = name.filter(|n| !n.is_empty()) {
            where_.push_str(&format!(" and NickName like '%{name}%' "));
        }
        let (rows, t) = get_page(&app, "V_Sys_Marry_Info", &where_, page, 12, "*", "State desc,IsMarried", "ID").await;
        total = t;
        let hard = [
            "ID", "UserID", "IsPublishEquip", "IsConsortia", "ConsortiaID", "Sex", "Win", "Total", "Escape", "GP", "Hide", "Grade", "State",
            "Repute", "Offer", "IsMarried", "Nimbus", "FightPower", "typeVIP", "VIPLevel",
        ];
        let soft = ["Introduction", "NickName", "Honor", "Style", "Colors", "Skin", "ConsortiaName", "DutyName"];
        for r in rows_until(&rows, &hard, &soft) {
            items.push(
                El::new("Info")
                    .a("ID", r.i32("ID"))
                    .a("UserID", r.i32("UserID"))
                    .a("IsPublishEquip", r.bool("IsPublishEquip"))
                    .a("Introduction", r.str("Introduction"))
                    .a("NickName", r.str("NickName"))
                    .a("IsConsortia", r.bool("IsConsortia"))
                    .a("ConsortiaID", r.i32("ConsortiaID"))
                    .a("Sex", r.bool("Sex"))
                    .a("Win", r.i32("Win"))
                    .a("Total", r.i32("Total"))
                    .a("Escape", r.i32("Escape"))
                    .a("GP", r.i32("GP"))
                    .a("Honor", r.str("Honor"))
                    .a("Style", r.str("Style"))
                    .a("Colors", r.str("Colors"))
                    .a("Hide", r.i32("Hide"))
                    .a("Grade", r.i32("Grade"))
                    .a("State", r.i32("State"))
                    .a("Repute", r.i32("Repute"))
                    .a("Skin", r.str("Skin"))
                    .a("Offer", r.i32("Offer"))
                    .a("IsMarried", r.bool("IsMarried"))
                    .a("ConsortiaName", r.str("ConsortiaName"))
                    .a("DutyName", r.str("DutyName"))
                    .a("Nimbus", r.i32("Nimbus"))
                    .a("FightPower", r.i32("FightPower")),
            );
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

/// Columns PlayerBussiness.InitPlayerInfo unboxes / reads with ToString.
const PLAYER_HARD: &[&str] = &[
    "Password", "IsConsortia", "Agility", "Attack", "hp", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck", "Money",
    "NickName", "Sex", "State", "Hide", "Repute", "Offer", "Win", "Total", "Escape", "IsBanChat", "ReputeOffer", "ConsortiaRepute",
    "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor", "RichesOffer", "RichesRob", "AntiAddiction", "DutyLevel",
    "Right", "AddDayGP", "AddDayOffer", "AddWeekGP", "AddWeekOffer", "ConsortiaRiches", "CheckCount", "IsMarried", "SpouseID",
    "MarryInfoID", "IsCreatedMarryRoom", "DayLoginCount", "SelfMarryRoomID", "IsGotRing", "Rename", "ConsortiaRename", "IsFirst", "Nimbus",
    "LastAward", "GiftToken", "QuestSite", "FightPower", "LastFindDate", "AnswerSite", "Medal", "ChatCount", "SpaPubGoldRoomLimit",
    "LastSpaDate", "FightLabPermission", "SpaPubMoneyRoomLimit", "IsInSpaPubGoldToday", "IsInSpaPubMoneyToday", "AchievementPoint",
    "LastWeekly", "LastWeeklyVersion", "BadgeID", "typeVIP", "VIPLevel", "VIPExp", "VIPExpireDay", "VIPNextLevelDaysNeeded",
    "LastVIPPackTime", "CanTakeVipReward", "WeaklessGuildProgressStr", "IsOldPlayer", "LastDate", "VIPLastDate", "Score", "OptionOnOff",
    "isOldPlayerHasValidEquitAtLogin", "badLuckNumber", "OnlineTime", "luckyNum", "lastLuckyNumDate", "lastLuckNum", "IsShowConsortia",
    "NewDay", "Honor", "BoxGetDate", "AlreadyGetBox", "BoxProgression", "GetBoxLevel", "IsRecharged", "IsGetAward", "apprenticeshipState",
    "masterID", "graduatesCount", "evolutionGrade", "evolutionExp", "hardCurrency", "EliteScore", "LastGetEgg", "IsFistGetPet",
    "LastRefreshPet", "petScore", "accumulativeLoginDays", "accumulativeAwardDays", "honorId", "damageScores", "totemId", "myHonor",
    "MaxBuyHonor", "necklaceExp", "necklaceExpAdd",
];
const PLAYER_SOFT: &[&str] = &[
    "Colors", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "SpouseName", "PasswordTwo", "PvePermission",
    "PasswordQuestion1", "PasswordQuestion2", "FailedPasswordAttemptCount", "masterOrApprentices", "honourOfMaster", "freezesDate",
    "charmGP", "ShopFinallyGottenTime", "MoneyLock",
];

/// A player read by InitPlayerInfo, or None where the C# gets null / an exception.
fn init_player(rows: &[R]) -> Option<&R> {
    let r = rows.first()?;
    // FailedPasswordAttemptCount is unboxed only when LastFindDate is today.
    let today = now().date();
    let failed_ok = r.dt("LastFindDate").date() != today || (r.has("FailedPasswordAttemptCount") && !r.is_null("FailedPasswordAttemptCount"));
    if row_ok(r, PLAYER_HARD, PLAYER_SOFT) && failed_ok {
        Some(r)
    } else {
        None
    }
}

async fn user_single_by_id(app: &App, id: i32) -> Option<R> {
    let rows = proc_rows(app, DbName::Player, "SP_Users_SingleByUserID", &[("@UserID", id.into())]).await;
    init_player(&rows).cloned()
}

/// PlayerInfo.MasterOrApprenticesArr: "id|name,id|name", stopping at the first bad entry.
fn master_or_apprentices(v: &str) -> Vec<(i32, String)> {
    let mut out: Vec<(i32, String)> = Vec::new();
    if v.is_empty() {
        return out;
    }
    for part in v.split(',') {
        let mut it = part.split('|');
        let id = match it.next().and_then(parse_net_int) {
            Some(id) => id,
            None => break,
        };
        let name = match it.next() {
            Some(n) => n.to_string(),
            None => break,
        };
        if out.iter().any(|(k, _)| *k == id) {
            break;
        }
        out.push((id, name));
    }
    out
}

/// FlashUtils.CreateUserApprenticeshipInfo.
fn user_apprenticeship_info(p: &R) -> El {
    El::new("Item")
        .a("UserID", p.i32("UserID"))
        .a("NickName", p.str("NickName"))
        .a("typeVIP", p.i32("typeVIP") as u8)
        .a("VIPLevel", p.i32("VIPLevel"))
        .a("Skin", p.str("Skin"))
        .a("Sex", p.bool("Sex"))
        .a("Grade", p.i32("Grade"))
        .a("Hide", p.i32("Hide"))
        .a("ConsortiaName", p.str("ConsortiaName"))
        .a("WinCount", p.i32("Win"))
        .a("TotalCount", p.i32("Total"))
        .a("EscapeCount", p.i32("Escape"))
        .a("Offer", p.i32("Offer"))
        .a("State", p.i32("State"))
        .a("Repute", p.i32("Repute"))
        .a("DutyName", p.str("DutyName"))
        .a("AchievementPoint", p.i32("AchievementPoint"))
        .a("Rank", p.str("Honor"))
        .a("FightPower", p.i32("FightPower"))
        .a("ApprenticeshipState", p.i32("apprenticeshipState"))
        .a("GraduatesCount", p.i32("graduatesCount"))
        .a("IsMarried", p.bool("IsMarried"))
        .a("HonourOfMaster", p.str("honourOfMaster"))
        .a("Style", p.str("Style"))
        .a("Colors", p.str("Colors"))
        .a("LastDate", dt_str(&p.dt("LastDate")))
}

async fn user_apprenticeship_info_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut message = "true!";
    if let (Some(self_id), Some(mut rel_id)) = (int_param(ctx, "selfid"), int_param(ctx, "RelationshipID")) {
        if rel_id == 0 {
            rel_id = self_id;
        }
        let rel = user_single_by_id(&app, rel_id).await;
        let me = user_single_by_id(&app, self_id).await;
        if let (Some(rel), Some(me)) = (rel, me) {
            if me.i32("masterID") == rel.i32("UserID") {
                result.add(user_apprenticeship_info(&rel));
            }
            for (id, _) in master_or_apprentices(&rel.str("masterOrApprentices")) {
                if let Some(p) = user_single_by_id(&app, id).await {
                    if p.i32("UserID") != self_id {
                        result.add(user_apprenticeship_info(&p));
                    }
                }
            }
        }
        message = "Success!";
    }
    result.set("total", 0);
    result.set("value", true);
    result.set("message", message);
    Ok(plain(&result))
}

const PAGE_PLAYER_HARD: &[&str] = &[
    "Agility", "Attack", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck", "Money", "Sex", "State", "Hide", "Repute", "Offer",
    "IsBanChat", "ReputeOffer", "ConsortiaRepute", "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor",
    "RichesOffer", "RichesRob", "DutyLevel", "Right", "Win", "Total", "Escape", "AddDayGP", "AddDayOffer", "AddWeekGP", "AddWeekOffer",
    "ConsortiaRiches", "CheckCount", "Nimbus", "GiftToken", "QuestSite", "FightPower", "AchievementPoint", "Honor", "IsShowConsortia",
    "OptionOnOff", "badgeID", "EliteScore", "apprenticeshipState", "masterID", "graduatesCount", "IsMarried", "typeVIP", "VIPLevel",
    "SpouseID",
];
const PAGE_PLAYER_SOFT: &[&str] = &[
    "Colors", "NickName", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "PvePermission", "FightLabPermission",
    "masterOrApprentices", "honourOfMaster", "SpouseName",
];

async fn apprenticeship_club_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut total = 0;
    let mut message = "true!";
    let params = (|| {
        let page = int_param(ctx, "page")?;
        int_param(ctx, "selfid")?;
        bool_param(ctx, "isReturnSelf")?;
        let name = ctx.req("name").unwrap_or("").to_string();
        let state_type = bool_param(ctx, "appshipStateType")?;
        let request_type = bool_param(ctx, "requestType")?;
        Some((page, name, state_type, request_type))
    })();
    if let Some((page, name, state_type, request_type)) = params {
        let size = if request_type { 9 } else { 3 };
        let (mut where_, mut order) = if state_type { (2, 10) } else { (1, 8) };
        if !request_type && !state_type {
            where_ = 3;
            order = 9;
        } else if !request_type && state_type {
            where_ = 4;
            order = 9;
        }
        let mut user_id = -1;
        let mut failed = false;
        if !name.is_empty() {
            // GetUserSingleByNickName rethrows any error.
            match app.db.call(DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", name.as_str().into())]).await {
                Ok(res) => {
                    let rows = res.rows();
                    if rows.is_empty() {
                        user_id = 0;
                    } else {
                        match init_player(rows) {
                            Some(p) => user_id = p.i32("UserID"),
                            None => failed = true,
                        }
                    }
                }
                Err(_) => failed = true,
            }
        }
        if !failed {
            let mut q = String::from(" IsExist=1 and IsFirst<> 0 ");
            if user_id != -1 {
                q.push_str(&format!(" and UserID ={user_id} "));
            }
            let col = match order {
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
            q.push_str(match where_ {
                0 => " ",
                1 => " and Grade >= 20 ",
                2 => " and Grade > 5 and Grade < 17 ",
                3 => " and Grade >= 20 and apprenticeshipState != 3 and State = 1 ",
                4 => " and Grade > 5 and Grade < 17 and masterID = 0 and State = 1 ",
                _ => "",
            });
            let fd = format!("{col},UserID");
            let (rows, t) = get_page(&app, "V_Sys_Users_Detail", &q, page, size, "*", &fd, "UserID").await;
            total = t;
            let badge_time = dt_str(&now());
            for p in rows_until(&rows, PAGE_PLAYER_HARD, PAGE_PLAYER_SOFT) {
                result.add(
                    El::new("Info")
                        .a("UserID", p.i32("UserID"))
                        .a("ApplyFor", false)
                        .a("IsPublishEquip", true)
                        .a("NickName", p.str("NickName"))
                        .a("typeVIP", p.i32("typeVIP") as u8)
                        .a("VIPLevel", p.i32("VIPLevel"))
                        .a("IsConsortia", false)
                        .a("ConsortiaID", p.i32("ConsortiaID"))
                        .a("Sex", p.bool("Sex"))
                        .a("Win", p.i32("Win"))
                        .a("Total", p.i32("Total"))
                        .a("Escape", p.i32("Escape"))
                        .a("GP", p.i32("GP"))
                        .a("Honor", p.str("Honor"))
                        .a("Style", p.str("Style"))
                        .a("Colors", p.str("Colors"))
                        .a("Hide", p.i32("Hide"))
                        .a("Grade", p.i32("Grade"))
                        .a("State", p.i32("State"))
                        .a("Repute", p.i32("Repute"))
                        .a("Skin", p.str("Skin"))
                        .a("Offer", p.i32("Offer"))
                        .a("IsMarried", p.bool("IsMarried"))
                        .a("ConsortiaName", p.str("ConsortiaName"))
                        .a("DutyName", p.str("DutyName"))
                        .a("Nimbus", p.i32("Nimbus"))
                        .a("FightPower", p.i32("FightPower"))
                        .a("AchievementPoint", p.i32("AchievementPoint"))
                        .a("Rank", p.str("Honor"))
                        .a("ApprenticeshipState", p.i32("apprenticeshipState"))
                        .a("GraduatesCount", p.i32("graduatesCount"))
                        .a("HonourOfMaster", p.str("honourOfMaster"))
                        .a("SpouseID", p.i32("SpouseID"))
                        .a("SpouseName", p.str("SpouseName"))
                        .a("BadgeID", p.i32("badgeID"))
                        .a("BadgeBuyTime", &badge_time)
                        .a("ValidDate", 0),
                );
            }
            message = "Success!";
        }
    }
    result.set("total", total);
    result.set("value", true);
    result.set("message", message);
    result.set("isPlayerRegeisted", false);
    result.set("isSelfPublishEquip", false);
    Ok(plain(&result))
}

// ---------------------------------------------------------------- mail, items, gifts

const MAIL_HARD: &[&str] = &["Gold", "ID", "IsExist", "Money", "GiftToken", "ReceiverID", "SenderID", "Type", "ValidDate", "IsRead", "SendTime"];
const MAIL_SOFT: &[&str] = &[
    "Annex1", "Annex2", "Content", "Receiver", "Sender", "Title", "Annex1Name", "Annex2Name", "Annex3", "Annex4", "Annex5", "Annex3Name",
    "Annex4Name", "Annex5Name", "AnnexRemark",
];

async fn mails(app: &App, procedure: &str, user_id: i32) -> Vec<R> {
    let rows = proc_rows(app, DbName::Player, procedure, &[("@UserID", user_id.into())]).await;
    let n = rows_until(&rows, MAIL_HARD, MAIL_SOFT).len();
    let mut rows = rows;
    rows.truncate(n);
    rows
}

async fn mail_sender_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let Some(id) = ctx.query("selfID").and_then(parse_net_int) {
        if id != 0 {
            for m in mails(&app, "SP_Mail_BySenderID", id).await {
                result.add(
                    El::new("Item")
                        .a("ID", m.i32("ID"))
                        .a("Title", m.str("Title"))
                        .a("Content", m.str("Content"))
                        .a("Sender", m.str("Sender"))
                        .a("Receiver", m.str("Receiver"))
                        .a("SendTime", ymd_hms(&m.dt("SendTime")))
                        .a("ValidDate", m.i32("ValidDate"))
                        .a("Gold", m.i32("Gold"))
                        .a("Money", m.i32("Money"))
                        .a("Annex1ID", m.str("Annex1"))
                        .a("Annex2ID", m.str("Annex2"))
                        .a("Annex3ID", m.str("Annex3"))
                        .a("Annex4ID", m.str("Annex4"))
                        .a("Annex5ID", m.str("Annex5"))
                        .a("Annex1Name", m.str("Annex1Name"))
                        .a("Annex2Name", m.str("Annex2Name"))
                        .a("Annex3Name", m.str("Annex3Name"))
                        .a("Annex4Name", m.str("Annex4Name"))
                        .a("Annex5Name", m.str("Annex5Name"))
                        .a("AnnexRemark", m.str("AnnexRemark"))
                        .a("Type", m.i32("Type"))
                        .a("IsRead", m.bool("IsRead")),
                );
            }
            ok = true;
        }
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(compressed(&result))
}

const ITEM_HARD: &[&str] = &[
    "TemplateID", "AgilityCompose", "AttackCompose", "Count", "DefendCompose", "ItemID", "LuckCompose", "Place", "StrengthenLevel", "UserID",
    "ValidDate", "IsExist", "IsBinds", "IsUsed", "BeginDate", "IsJudge", "BagType", "RemoveDate", "RemoveType", "Hole1", "Hole2", "Hole3",
    "Hole4", "Hole5", "Hole6", "Hole5Level", "Hole5Exp", "Hole6Level", "Hole6Exp", "StrengthenTimes", "goldBeginTime", "goldValidDate",
    "StrengthenExp", "Blood", "latentEnergyCurStr", "latentEnergyNewStr", "latentEnergyEndTime",
];

/// PlayerBussiness.GetUserItemSingle -> FlashUtils.CreateGoodsInfo (None when the C# gets null).
async fn goods_info(app: &App, item_id: i32) -> Option<El> {
    let rows = proc_rows(app, DbName::Player, "SP_Users_Items_Single", &[("@ID", item_id.into())]).await;
    let r = rows.first().filter(|r| row_ok(r, ITEM_HARD, &["Color", "Skin"]))?;
    Some(
        El::new("Item")
            .a("AgilityCompose", r.i32("AgilityCompose"))
            .a("AttackCompose", r.i32("AttackCompose"))
            .a("BeginDate", ymd_hms(&r.dt("BeginDate")))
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

async fn load_user_mail(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let Some(id) = ctx.query("selfid").and_then(parse_net_int) {
        if id != 0 {
            ok = true;
            'mails: for m in mails(&app, "SP_Mail_ByUserID", id).await {
                let mut node = El::new("Item")
                    .a("ID", m.i32("ID"))
                    .a("Title", m.str("Title"))
                    .a("Content", m.str("Content"))
                    .a("Sender", m.str("Sender"))
                    .a("SendTime", ymd_hms(&m.dt("SendTime")))
                    .a("Gold", m.i32("Gold"))
                    .a("Money", m.i32("Money"))
                    .a("Annex1ID", m.str("Annex1"))
                    .a("Annex2ID", m.str("Annex2"))
                    .a("Annex3ID", m.str("Annex3"))
                    .a("Annex4ID", m.str("Annex4"))
                    .a("Annex5ID", m.str("Annex5"))
                    .a("Type", m.i32("Type"))
                    .a("ValidDate", m.i32("ValidDate"))
                    .a("IsRead", m.bool("IsRead"));
                for col in ["Annex1", "Annex2", "Annex3", "Annex4", "Annex5"] {
                    let annex = m.str(col);
                    if annex.is_empty() {
                        continue;
                    }
                    // int.Parse of a non-number throws out of the handler's loop.
                    let Some(item_id) = parse_net_int(&annex) else {
                        ok = false;
                        break 'mails;
                    };
                    if let Some(goods) = goods_info(&app, item_id).await {
                        node.add(goods);
                    }
                }
                result.add(node);
            }
        }
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(compressed(&result))
}

async fn gift_log(ctx: &Ctx, receive: bool) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let (Some(_), Some(user_id)) = (int_param(ctx, "selfid"), int_param(ctx, "userID")) {
        let rows = proc_rows(&app, DbName::Player, "SP_Users_Gift_Single", &[("@UserID", user_id.into()), ("@IsReceive", receive.into())]).await;
        for g in rows_until(&rows, &["ID", "ReceiverID", "SenderID", "TemplateID", "Count", "CreateDate", "LastUpdate"], &[]) {
            result.add(El::new("Item").a("playerID", g.i32("ReceiverID")).a("TemplateID", g.i32("TemplateID")).a("count", g.i32("Count")));
        }
        ok = true;
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(compressed(&result))
}

async fn gift_recieve_log(ctx: &mut Ctx) -> HandlerResult {
    gift_log(ctx, true).await
}

async fn gift_send_log(ctx: &mut Ctx) -> HandlerResult {
    gift_log(ctx, false).await
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let first_next = chrono::NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    first_next.pred_opt().unwrap().day()
}

/// dailyloglist: the sign-in calendar; pads DayLog with ",False" up to yesterday and writes it
/// back (SP_DailyLogList_Update).
async fn daily_log_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut ok = false;
    if let Some(user_id) = int_param(ctx, "selfid") {
        let rows = proc_rows(&app, DbName::Player, "SP_DailyLogList_Single", &[("@UserID", user_id.into())]).await;
        let found = rows.first().filter(|r| row_ok(r, &["ID", "UserID", "UserAwardLog", "DayLog", "LastDate"], &[]));
        let n = now();
        let (mut day_log, mut award, mut last) = match found {
            Some(r) => (r.str("DayLog"), r.i32("UserAwardLog"), r.dt("LastDate")),
            None => (String::new(), 0, n),
        };
        let length = day_log.split(',').count();
        let (month, year, day) = (n.month(), n.year(), n.day());
        let dim = days_in_month(year, month) as usize;
        if month != last.month() || year != last.year() {
            day_log = String::new();
            award = 0;
            last = n;
        }
        if length < dim {
            if day_log.is_empty() && length > 1 {
                day_log = "False".into();
            }
            let mut index = length;
            while index + 1 < day as usize {
                day_log.push_str(",False");
                index += 1;
            }
        }
        let _ = app
            .db
            .call(
                DbName::Player,
                "SP_DailyLogList_Update",
                &[("@UserID", user_id.into()), ("@UserAwardLog", award.into()), ("@DayLog", day_log.as_str().into()), ("@LastDate", last.into())],
            )
            .await
            .map_err(|e| tracing::error!("SP_DailyLogList_Update: {e:#}"));
        result.add(El::new("DailyLogList").a("UserAwardLog", award).a("DayLog", &day_log).a("luckyNum", 0).a("myLuckyNum", 0));
        ok = true;
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result.set("nowDate", ymd_hms(&now()));
    Ok(compressed(&result))
}

// ---------------------------------------------------------------- auction

fn auction_where(name: &str, ty: i32, pay: i32, user_id: i32, buy_id: i32, auction_ids: &str) -> String {
    let mut s = String::from(" IsExist=1 ");
    if !name.is_empty() {
        s.push_str(&format!(" and Name like '%{name}%' "));
    }
    match ty {
        0..=17 | 19 => s.push_str(&format!(" and Category ={ty} ")),
        21 => s.push_str(" and Category in(1,2,5,8,9) "),
        22 => s.push_str(" and Category in(13,15,6,4,3) "),
        23 => s.push_str(" and Category in(16,11,10) "),
        24 => s.push_str(" and Category in(8,9) "),
        25 => s.push_str(" and Category in (7,17) "),
        26 => s.push_str(" and TemplateId>=311000 and TemplateId<=313999"),
        27 => s.push_str(" and TemplateId>=311000 and TemplateId<=311999 "),
        28 => s.push_str(" and TemplateId>=312000 and TemplateId<=312999 "),
        29 => s.push_str(" and TemplateId>=313000 and TempLateId<=313999"),
        35 => s.push_str(" and TemplateID in (11560,11561,11562)"),
        1100 => s.push_str(" and TemplateID in (11019,11021,11022,11023) "),
        1101 => s.push_str(" and TemplateID='11019' "),
        1102 => s.push_str(" and TemplateID='11021' "),
        1103 => s.push_str(" and TemplateID='11022' "),
        1104 => s.push_str(" and TemplateID='11023' "),
        1105 => s.push_str(" and TemplateID in (11001,11002,11003,11004,11005,11006,11007,11008,11009,11010,11011,11012,11013,11014,11015,11016) "),
        1106 => s.push_str(" and TemplateID in (11001,11002,11003,11004) "),
        1107 => s.push_str(" and TemplateID in (11005,11006,11007,11008) "),
        1108 => s.push_str(" and TemplateID in (11009,11010,11011,11012) "),
        1109 => s.push_str(" and TemplateID in (11013,11014,11015,11016) "),
        1110 => s.push_str(" and TemplateID='11024' "),
        1111 => s.push_str("and TemplateID in (11039,11041,11043,11047,11040,11042,11044,11048)"),
        1112 => s.push_str("and TemplateID in (11037,11038,11045,11046)"),
        1113 => s.push_str(
            " and TemplateID in (314101,314102,314103,314104,314105,314106,314107,314108,314109,314110,314111,314112,314113,314114,314115,314116,314121,314122,314123,314124,314125,314126,314127,314128,314129,314130,314131,314132,314133,314134) ",
        ),
        1114 => s.push_str(" and TemplateID in (314117,314118,314119,314120,314135,314136,314137,314138,314139) "),
        1116 => s.push_str(" and TemplateID='11035' "),
        1117 => s.push_str(" and TemplateID='11036' "),
        1118 => s.push_str(" and TemplateID='11026' "),
        1119 => s.push_str(" and TemplateID='11027' "),
        _ => {}
    }
    if pay != -1 {
        s.push_str(&format!(" and PayType ={pay} "));
    }
    if user_id != -1 {
        s.push_str(&format!(" and AuctioneerID ={user_id} "));
    }
    if buy_id != -1 {
        s.push_str(&format!(" and (BuyerID ={buy_id} or AuctionID in ({auction_ids})) "));
    }
    s
}

async fn auction_page_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut items = Vec::new();
    let mut total = 0;
    let mut ok = false;
    let params = (|| {
        Some((
            int_param(ctx, "page")?,
            sql_text(ctx.req("name"))?,
            int_param(ctx, "type")?,
            int_param(ctx, "pay")?,
            int_param(ctx, "userID")?,
            int_param(ctx, "buyID")?,
            int_param(ctx, "order")?,
            bool_param(ctx, "sort")?,
            sql_text(ctx.req("Auctions"))?,
        ))
    })();
    if let Some((page, name, ty, pay, user_id, buy_id, order, sort, auctions)) = params {
        let auctions = if auctions.is_empty() { "0".to_string() } else { auctions };
        let where_ = auction_where(&name, ty, pay, user_id, buy_id, &auctions);
        let col = match order {
            0 => "Name",
            2 => "dd",
            3 => "AuctioneerName",
            4 => "Price",
            5 => "BuyerName",
            _ => "Category,Name,Price,dd,AuctioneerID",
        };
        let fd = format!("{col}{},AuctionID ", if sort { " desc" } else { "" });
        let (rows, t) = get_page(&app, "V_Auction_Scan", &where_, page, 50, "*", &fd, "AuctionID").await;
        total = t;
        let hard = ["AuctioneerID", "AuctionID", "BeginDate", "BuyerID", "Category", "IsExist", "ItemID", "Mouthful", "PayType", "Price", "Rise", "ValidDate"];
        for r in rows_until(&rows, &hard, &["AuctioneerName", "BuyerName", "Name"]) {
            let mut temp = El::new("Item")
                .a("AuctionID", r.i32("AuctionID"))
                .a("AuctioneerID", r.i32("AuctioneerID"))
                .a("AuctioneerName", r.str("AuctioneerName"))
                .a("BeginDate", ymd_hms(&r.dt("BeginDate")))
                .a("BuyerID", r.i32("BuyerID"))
                .a("BuyerName", r.str("BuyerName"))
                .a("ItemID", r.i32("ItemID"))
                .a("Mouthful", r.i32("Mouthful"))
                .a("PayType", r.i32("PayType"))
                .a("Price", r.i32("Price"))
                .a("Rise", r.i32("Rise"))
                .a("ValidDate", r.i32("ValidDate"));
            if let Some(goods) = goods_info(&app, r.i32("ItemID")).await {
                temp.add(goods);
            }
            items.push(temp);
        }
        ok = true;
    }
    Ok(plain(&paged(items, total, ok)))
}

// ---------------------------------------------------------------- farm

/// FarmGetUserFieldInfos.AccelerateTimeFields: minutes since planting (clock time only), capped.
fn accelerate_time(plant: &NaiveDateTime, valid: i32) -> i32 {
    let n = now();
    let mut h = n.hour() as i32 - plant.hour() as i32;
    let mut m = n.minute() as i32 - plant.minute() as i32;
    if h < 0 {
        h += 24;
    }
    if m < 0 {
        m += 60;
    }
    let mut t = h * 60 + m;
    if t > valid {
        t = valid;
    }
    t
}

async fn farm_get_user_field_infos(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    // Convert.ToInt32(null) is 0; a non-number throws out of the handler.
    let self_id = match ctx.req("selfid") {
        None => 0,
        Some(v) => parse_net_int(v).ok_or_else(|| anyhow::anyhow!("selfid is not an int: {v:?}"))?,
    };
    let mut result = El::new("Result");
    for f in friends_all(&app, self_id).await {
        let friend_id = f.i32("FriendID");
        let mut node = El::new("Item");
        let rows = proc_rows(&app, DbName::Player, "SP_Get_SingleFields", &[("@ID", friend_id.into())]).await;
        let hard = [
            "ID", "FarmID", "FieldID", "SeedID", "PlantTime", "AccelerateTime", "FieldValidDate", "PayTime", "GainCount", "AutoSeedID",
            "AutoFertilizerID", "AutoSeedIDCount", "AutoFertilizerCount", "isAutomatic", "AutomaticTime", "IsExit", "payFieldTime",
        ];
        for field in rows_until(&rows, &hard, &[]) {
            let seed = field.i32("SeedID");
            let plant = field.dt("PlantTime");
            let acc = if seed > 0 { accelerate_time(&plant, field.i32("FieldValidDate")) } else { 0 };
            node.add(
                El::new("Item")
                    .a("SeedID", seed)
                    .a("AcclerateDate", acc)
                    .a("GrowTime", plant.format("%Y-%m-%dT%H:%M:%S").to_string()),
            );
        }
        node.set("UserID", friend_id);
        result.add(node);
    }
    result.set("value", true);
    result.set("message", "Success!");
    Ok(plain(&result))
}

async fn farm_get_user_field_infos_single(ctx: &mut Ctx) -> HandlerResult {
    let mut result = El::new("Result");
    let (ok, message) = match ctx.req("friendID") {
        Some(id) => {
            result.add(El::new("Item").a("UserID", id).a("isFeed", false));
            (true, "Success!")
        }
        None => (false, "fail!"),
    };
    result.set("value", ok);
    result.set("message", message);
    Ok(plain(&result))
}
