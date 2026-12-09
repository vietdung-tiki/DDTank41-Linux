//! GameAdmin.Web/UsersBussiness.cs: the Users page (Admin/users.aspx), a read-only, paged list of
//! the characters in Sys_Users_Detail.

use chrono::NaiveDateTime;
use ddt_core::{DbName, P, R};
use mysql_async::Value;

use crate::app::App;
use crate::json::{obj, Json};

/// UsersBussiness.cs:12 PageSize.
pub const PAGE_SIZE: i32 = 50;

/// UsersBussiness.cs:15 Orders: ORDER BY of each sort the page offers; anything else sorts by UserID.
fn order_by(order: &str) -> &'static str {
    match order.to_lowercase().as_str() {
        "new" => "u.UserID DESC",
        "last" => "u.LastDate DESC, u.UserID DESC",
        "grade" => "u.Grade DESC, u.GP DESC, u.UserID ASC",
        "power" => "u.FightPower DESC, u.UserID ASC",
        "money" => "u.Money DESC, u.UserID ASC",
        "gold" => "u.Gold DESC, u.UserID ASC",
        "online" => "u.State DESC, u.LastDate DESC, u.UserID DESC",
        _ => "u.UserID ASC",
    }
}

/// Db.GetDataTableBySqlcomm: a failed query logs and gives an empty table.
async fn table(app: &App, sql: &str, params: Vec<P>) -> Vec<R> {
    match app.db.query(DbName::Player, sql, params).await {
        Ok(rows) => rows,
        Err(e) => {
            tracing::error!("Sql {sql}: {e:#}");
            Vec::new()
        }
    }
}

/// UsersBussiness.cs:30 Search. `keyword`: part of the user name or nickname, or a UserID (empty
/// for everyone); `online_only`: only characters marked online (State <> 0).
pub async fn search(app: &App, keyword: Option<&str>, order: Option<&str>, page: i32, online_only: bool) -> Json {
    let keyword = keyword.unwrap_or("").trim();
    let page = page.max(1);
    let mut where_ = String::from(" WHERE 1=1");
    let mut params: Vec<P> = Vec::new();
    if !keyword.is_empty() {
        let like = format!("%{}%", keyword.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        let id = crate::json::parse_net_int(keyword);
        where_ += &format!(" AND (u.UserName LIKE ? OR u.NickName LIKE ?{})", if id.is_some() { " OR u.UserID = ?" } else { "" });
        params.push(P::from(&like));
        params.push(P::from(&like));
        if let Some(id) = id {
            params.push(id.into());
        }
    }
    if online_only {
        where_ += " AND u.State <> 0";
    }

    let count = table(app, &format!("SELECT COUNT(*) AS Total FROM Sys_Users_Detail u{where_}"), params.clone()).await;
    let total = count.first().map(|r| r.i32("Total")).unwrap_or(0);

    let mut page_params = params;
    page_params.push((page - 1).wrapping_mul(PAGE_SIZE).into());
    page_params.push(PAGE_SIZE.into());
    let rows = table(
        app,
        &format!(
            "SELECT u.UserID, u.UserName, u.NickName, u.Sex, u.Grade, u.GP, u.Gold, u.Money, u.GiftToken, u.FightPower, \
             u.State, u.IsExist, u.IsFirst, u.LoginCount, u.OnlineTime, u.Date, u.LastDate, u.ActiveIP, u.ForbidDate, \
             c.ConsortiaName \
             FROM Sys_Users_Detail u LEFT JOIN Consortia c ON c.ConsortiaID = u.ConsortiaID AND u.ConsortiaID <> 0{where_} ORDER BY {} LIMIT ?, ?",
            order_by(order.unwrap_or(""))
        ),
        page_params,
    )
    .await;

    let now = chrono::Local::now().naive_local();
    let list: Vec<Json> = rows
        .iter()
        .map(|r| {
            let forbid = date(r, "ForbidDate");
            let banned = forbid.map(|f| f > now).unwrap_or(false);
            obj(vec![
                ("ID", r.i32("UserID").into()),
                ("UserName", r.str("UserName").into()),
                ("NickName", r.str("NickName").into()),
                ("Sex", r.bool("Sex").into()),
                ("Grade", r.i32("Grade").into()),
                ("GP", r.i32("GP").into()),
                ("Gold", r.i32("Gold").into()),
                ("Money", r.i32("Money").into()),
                ("GiftToken", r.i32("GiftToken").into()),
                ("FightPower", r.i32("FightPower").into()),
                ("Online", (r.i32("State") != 0).into()),
                ("Deleted", (!r.bool("IsExist")).into()),
                ("Created", (r.i32("IsFirst") != 0).into()),
                ("LoginCount", r.i32("LoginCount").into()),
                ("OnlineTime", r.i32("OnlineTime").into()),
                ("Date", format(date(r, "Date")).into()),
                ("LastDate", format(date(r, "LastDate")).into()),
                ("ActiveIP", r.str("ActiveIP").into()),
                ("Banned", banned.into()),
                ("ForbidDate", if banned { format(forbid) } else { String::new() }.into()),
                ("Guild", r.str("ConsortiaName").into()),
            ])
        })
        .collect();
    obj(vec![("Total", total.into()), ("Page", page.into()), ("PageSize", PAGE_SIZE.into()), ("Rows", Json::Arr(list))])
}

/// UsersBussiness.cs:107 Date: a DateTime value, else null. ConvertZeroDateTime=true reads a zero
/// date as DateTime.MinValue.
fn date(r: &R, name: &str) -> Option<NaiveDateTime> {
    match r.value(name) {
        Some(Value::Date(0, 0, 0, ..)) => Some(ddt_core::netfmt::dt_min()),
        Some(Value::Date(..)) => r.opt_dt(name),
        _ => None,
    }
}

/// UsersBussiness.cs:109 Format: "yyyy-MM-dd HH:mm".
fn format(d: Option<NaiveDateTime>) -> String {
    d.map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}
