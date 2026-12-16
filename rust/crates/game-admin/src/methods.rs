//! GameAdmin.Web/AdminMethods.cs: the page methods of GameAdmin/Admin/mainRequest.ashx.cs (jQuery
//! POSTs to mainRequest.ashx/<Method>). Each is called by name (ignoring case) with its arguments
//! bound by parameter name; most return HTML fragments that the pages insert as they are.

use chrono::NaiveDateTime;
use ddt_core::html::html_encode;
use ddt_core::player::PlayerInfo;
use game_logic::data::item_template_info::ItemTemplateInfo;
use unicode_normalization::UnicodeNormalization;

use crate::app::App;
use crate::bussiness::{self, EdictumInfo, MailInfo, NewItem};
use crate::item_html;
use crate::json::{obj, parse_net_int, Json};

/// A parameter type of a page method (what JToken.ToObject converts to).
#[derive(Clone, Copy)]
enum Kind {
    Int,
    Bool,
    Str,
}

impl Kind {
    /// ParameterType.Name, for the "Cannot convert" message.
    fn type_name(self) -> &'static str {
        match self {
            Kind::Int => "Int32",
            Kind::Bool => "Boolean",
            Kind::Str => "String",
        }
    }
}

enum Arg {
    Int(i32),
    Bool(bool),
    Str(Option<String>),
}

/// The bound arguments, in parameter order.
struct Args(Vec<Arg>);

impl Args {
    fn int(&self, i: usize) -> i32 {
        match self.0[i] {
            Arg::Int(v) => v,
            _ => unreachable!("parameter {i} is not an int"),
        }
    }
    fn bool(&self, i: usize) -> bool {
        match self.0[i] {
            Arg::Bool(v) => v,
            _ => unreachable!("parameter {i} is not a bool"),
        }
    }
    fn str(&self, i: usize) -> Option<&str> {
        match &self.0[i] {
            Arg::Str(v) => v.as_deref(),
            _ => unreachable!("parameter {i} is not a string"),
        }
    }
}

/// The page methods: (name, parameters). `typeof(AdminMethods).GetMethods(Public | Static)`.
const METHODS: &[(&str, &[(&str, Kind)])] = &[
    ("SelectFunc", &[("request", Kind::Int), ("requestID", Kind::Int)]),
    ("Search_Item", &[("GoodsID", Kind::Int)]),
    ("SendMoney", &[("UserName", Kind::Str), ("Gold", Kind::Int), ("Money", Kind::Int), ("GiftToken", Kind::Int)]),
    ("SendMailByAdmin", &[("title", Kind::Str), ("content", Kind::Str), ("UserName", Kind::Str), ("param", Kind::Str)]),
    ("Load_ItemIcon", &[("CategoryID", Kind::Int), ("page_number", Kind::Int), ("show_smartpaginator", Kind::Bool)]),
    ("Load_ItemIconFilter", &[("CategoryID", Kind::Int), ("Keyword", Kind::Str), ("page_number", Kind::Int), ("show_smartpaginator", Kind::Bool)]),
    ("GetUsers", &[("Keyword", Kind::Str), ("Order", Kind::Str), ("Page", Kind::Int), ("OnlineOnly", Kind::Bool)]),
    ("Load_ItemIcon2", &[("Slot", Kind::Int), ("page_number", Kind::Int), ("show_smartpaginator", Kind::Bool)]),
    ("AddItemsMail", &[("GoodIDs", Kind::Int), ("Keys", Kind::Str), ("isPopup", Kind::Int)]),
    ("GetGameOptions", &[]),
    ("SetGameOption", &[("Name", Kind::Str), ("Value", Kind::Bool)]),
    ("GetEdictums", &[]),
    ("SaveEdictum", &[("ID", Kind::Int), ("Title", Kind::Str), ("Text", Kind::Str), ("BeginDate", Kind::Str), ("EndDate", Kind::Str)]),
    ("DeleteEdictum", &[("ID", Kind::Int)]),
    ("GetShopItems", &[]),
    ("SaveShopItem", &[("Data", Kind::Str), ("IsUpdate", Kind::Bool)]),
    ("DeleteShopItem", &[("ID", Kind::Int)]),
    ("GetItemTemplates", &[("Keyword", Kind::Str), ("CategoryID", Kind::Int), ("Sex", Kind::Int), ("Sale", Kind::Int), ("Page", Kind::Int), ("PageSize", Kind::Int)]),
    ("ReloadShop", &[]),
    ("GetItemTemplate", &[("TemplateID", Kind::Int)]),
    ("SaveItemTemplate", &[("TemplateID", Kind::Int), ("Data", Kind::Str)]),
    ("ReloadItems", &[]),
];

/// How a call ended, as Program.cs:CallPageMethod answers it.
pub enum Outcome {
    /// 200 `{"d": result}`.
    Ok(Json),
    /// `{"Message": ...}` with this status.
    Error(u16, String),
}

/// Program.cs:159 CallPageMethod, after authorization: finds the method, parses the body (loose
/// JSON), binds the arguments by name and runs it.
pub async fn call(app: &App, method: &str, body: &str) -> Outcome {
    let Some((name, params)) = METHODS.iter().find(|(n, _)| n.eq_ignore_ascii_case(method)) else {
        return Outcome::Error(404, format!("Unknown web method {method}."));
    };
    let args = if body.trim().is_empty() {
        Json::Obj(Vec::new())
    } else {
        match crate::json::parse_object(body) {
            Ok(v) => v,
            Err(e) => return Outcome::Error(500, format!("Invalid JSON primitive: {e}")),
        }
    };
    let mut values = Vec::new();
    for (pname, kind) in params.iter() {
        let Some(token) = args.get_ignore_case(pname) else {
            return Outcome::Error(500, format!("Invalid web service call, missing value for parameter: '{pname}'."));
        };
        let v = match kind {
            Kind::Int => token.to_int().map(Arg::Int),
            Kind::Bool => token.to_bool().map(Arg::Bool),
            Kind::Str => token.to_net_string().ok().map(Arg::Str),
        };
        match v {
            Some(v) => values.push(v),
            None => return Outcome::Error(500, format!("Cannot convert {} to {}.", token.token_string(), kind.type_name())),
        }
    }
    let a = Args(values);
    let result: Result<Json, String> = match *name {
        "SelectFunc" => Ok(select_func(a.int(0), a.int(1)).into()),
        "Search_Item" => Ok(search_item(app, a.int(0)).await.into()),
        "SendMoney" => send_money(app, a.str(0), a.int(1), a.int(2), a.int(3)).await.map(Json::from),
        "SendMailByAdmin" => Ok(send_mail_by_admin(app, a.str(0), a.str(1), a.str(2), a.str(3)).await.into()),
        "Load_ItemIcon" => Ok(load_item_icon(app, a.int(0), a.int(1), a.bool(2)).await.into()),
        "Load_ItemIconFilter" => Ok(load_item_icon_filter(app, a.int(0), a.str(1), a.int(2), a.bool(3)).await.into()),
        "GetUsers" => Ok(crate::users::search(app, a.str(0), a.str(1), a.int(2), a.bool(3)).await),
        "Load_ItemIcon2" => Ok(load_item_icon2(app, a.int(0), a.int(1), a.bool(2)).await.into()),
        "AddItemsMail" => Ok(add_items_mail(app, a.int(0), a.str(1), a.int(2)).await.into()),
        "GetGameOptions" => Ok(get_game_options(app).await),
        "SetGameOption" => Ok(set_game_option(app, a.str(0), a.bool(1)).await),
        "GetEdictums" => Ok(get_edictums(app).await),
        "SaveEdictum" => Ok(save_edictum(app, a.int(0), a.str(1), a.str(2), a.str(3), a.str(4)).await),
        "DeleteEdictum" => Ok(delete_edictum(app, a.int(0)).await),
        "GetShopItems" => bussiness::get_shop_items(app).await,
        "SaveShopItem" => Ok(save_shop_item(app, a.str(0), a.bool(1)).await),
        "DeleteShopItem" => Ok(delete_shop_item(app, a.int(0)).await),
        "GetItemTemplates" => crate::items_page::get_item_templates(app, a.str(0), a.int(1), a.int(2), a.int(3), a.int(4), a.int(5)).await,
        "ReloadShop" => Ok(crate::items_page::reload_shop(app).await),
        "GetItemTemplate" => crate::items_page::get_item_template(app, a.int(0)).await,
        "SaveItemTemplate" => Ok(crate::items_page::save_item_template(app, a.int(0), a.str(1)).await),
        "ReloadItems" => Ok(crate::items_page::reload_items(app).await),
        other => unreachable!("page method {other} is listed but not dispatched"),
    };
    match result {
        Ok(v) => Outcome::Ok(v),
        Err(message) => {
            // Program.cs: log.Error("Page method " + method, e.InnerException) and 500 {Message}.
            tracing::error!("Page method {method}: {message}");
            Outcome::Error(500, message)
        }
    }
}

/// AdminMethods.cs:38 Encode: WebUtility.HtmlEncode(text ?? "").
fn encode(text: Option<&str>) -> String {
    html_encode(text.unwrap_or(""))
}

/// The message of the `new Exception()` PlayerBussiness.GetUserSingleByNickName throws.
const PLAIN_EXCEPTION: &str = "Exception of type 'System.Exception' was thrown.";

/// AdminMethods.cs:44 SelectFunc: the original "Thêm vào / Xoá / Chỉnh sửa" links, never
/// implemented: they show the "not built yet" panel.
fn select_func(request: i32, _request_id: i32) -> String {
    if (1..=3).contains(&request) {
        not_built_yet()
    } else {
        String::new()
    }
}

/// AdminMethods.cs:49 Search_Item.
async fn search_item(app: &App, goods_id: i32) -> String {
    match bussiness::get_single_goods(app, goods_id).await {
        None => format!("Không tìm thấy Item có ID: {goods_id}"),
        Some(item) => format!(
            "<table ><tr>{}</tr></table>",
            item_html::mid_table(&item.name, item.category_id, item.template_id, &item_html::icon_url(Some(&item), app.resource()).to_lowercase(), &item.pic)
        ),
    }
}

/// AdminMethods.cs:262 FindPlayer: the user name, else the nickname, else the character ID. Err is
/// the exception GetUserSingleByNickName throws on a database error.
async fn find_player(app: &App, name: Option<&str>) -> Result<Option<PlayerInfo>, String> {
    let Some(name) = name.filter(|n| !n.trim().is_empty()) else { return Ok(None) };
    if let Some(p) = ddt_core::player::get_user_single_by_user_name(&app.db, name).await {
        return Ok(Some(p));
    }
    let player = ddt_core::player::get_user_single_by_nick_name(&app.db, name).await.map_err(|e| {
        tracing::error!("GetUserSingleByNickName: {e:#}");
        PLAIN_EXCEPTION.to_string()
    })?;
    if player.is_none() {
        if let Some(id) = parse_net_int(name) {
            return Ok(ddt_core::player::get_user_single_by_user_id(&app.db, id).await);
        }
    }
    Ok(player)
}

/// AdminMethods.cs:62 SendMoney: a mail with Xu, Vàng and Lễ kim from "Administrators".
async fn send_money(app: &App, user_name: Option<&str>, gold: i32, money: i32, gift_token: i32) -> Result<String, String> {
    let Some(player) = find_player(app, user_name).await? else {
        return Ok(format!("Tài khoản <strong>{}</strong> không tồn tại.", encode(user_name)));
    };
    let mut mail = MailInfo {
        title: "Send Money, Gold, Gif Token".into(),
        content: format!("Bạn nhận được {money} Xu, {gold} Vàng, {gift_token} Lễ kim"),
        receiver_id: player.id,
        receiver: player.nick_name.clone(),
        sender: "Administrators".into(),
        sender_id: 0,
        gold,
        money,
        gift_token,
        ..Default::default()
    };
    if !bussiness::send_mail(app, &mut mail).await {
        return Ok("Gửi thất bại!".into());
    }
    tracing::info!("SendMoney to {} ({}): {} Xu, {} Vàng, {} Lễ kim", player.nick_name, player.id, money, gold, gift_token);
    Ok(format!(
        "Đã chuyển thành công <br /> {money} Xu <br /> {gold} Vàng <br /> {gift_token} Lễ kim <br /> cho tài khoản <strong>{}</strong>",
        encode(user_name)
    ))
}

/// String.Length: UTF-16 code units.
fn net_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// AdminMethods.cs:93 SendMailByAdmin. `param`: attached items,
/// "TemplateID,Count,ValidDays,Strengthen,Attack,Defend,Agility,Luck,IsBind|...".
async fn send_mail_by_admin(app: &App, title: Option<&str>, content: Option<&str>, user_name: Option<&str>, param: Option<&str>) -> String {
    let content = match content {
        Some(c) if !c.is_empty() && net_len(c) <= 2000 => c.to_string(),
        _ => "You got Items from Administrators! How Luck!".to_string(),
    };
    let title = match title {
        Some(t) if !t.is_empty() && net_len(t) <= 1000 => t.to_string(),
        _ => "Email from Administrators!".to_string(),
    };
    match send_mail_by_admin_inner(app, &title, &content, user_name, param).await {
        Ok(s) => s,
        Err(e) => {
            // catch (Exception e): log.Error and Encode(e.ToString()).
            tracing::error!("SendMailByAdmin: {e}");
            html_encode(&e)
        }
    }
}

/// The try block of SendMailByAdmin; Err is the exception's text (e.ToString() without the stack trace).
async fn send_mail_by_admin_inner(app: &App, title: &str, content: &str, user_name: Option<&str>, param: Option<&str>) -> Result<String, String> {
    let player = find_player(app, user_name).await.map_err(|m| format!("System.Exception: {m}"))?;
    let Some(player) = player else { return Ok("Bạn chưa tạo nhân vật.".into()) };
    let param = param.unwrap_or("");
    if param.is_empty() {
        let mut mail = MailInfo {
            title: title.into(),
            content: content.into(),
            receiver_id: player.id,
            receiver: player.nick_name.clone(),
            sender: "Administrators".into(),
            sender_id: 0,
            ..Default::default()
        };
        if !bussiness::send_mail(app, &mut mail).await {
            return Ok("Gửi thất bại!".into());
        }
        tracing::info!("SendMail to {} ({}): {}", player.nick_name, player.id, title);
        return Ok(format!("Gởi thư cho Tài khoản(Nickname) <strong>{}</strong>, thành công!", encode(user_name)));
    }

    let mut result = "Gửi thất bại!".to_string();
    let max_compose = app.setting_int("MAX_COMPOSE", 50);
    let max_strengthen = app.setting_int("MAX_STRENGTGTHEN", 15);
    let int_parse = |s: &str| bussiness::convert_to_int32(Some(s));
    let mut items: Vec<NewItem> = Vec::new();
    for item_str in param.split('|') {
        let f: Vec<&str> = item_str.split(',').collect();
        if f.len() < 9 || f[0].is_empty() {
            continue;
        }
        let Some(template) = app.items.find_item_template(app, int_parse(f[0])?).await else {
            result = "Template not found!".into();
            continue;
        };
        let mut item = NewItem::create_from_template(template, 1, 105);
        item.count = int_parse(f[1])?;
        item.set_valid_date(int_parse(f[2])?);
        item.strengthen_level = int_parse(f[3])?.min(max_strengthen);
        item.attack_compose = int_parse(f[4])?.min(max_compose);
        item.defend_compose = int_parse(f[5])?.min(max_compose);
        item.agility_compose = int_parse(f[6])?.min(max_compose);
        item.luck_compose = int_parse(f[7])?.min(max_compose);
        // Convert.ToBoolean(string) = bool.Parse
        item.is_binds = crate::json::parse_net_bool(f[8]).ok_or_else(|| format!("System.FormatException: String '{}' was not recognized as a valid Boolean.", f[8]))?;
        items.push(item);
    }
    if !items.is_empty() {
        bussiness::send_items_to_mail(app, items, player.id, &player.nick_name, title, Some(content)).await?;
        tracing::info!("SendMail with items to {} ({}): {}", player.nick_name, player.id, param);
        result = format!("Gởi thư và Items đính kèm cho <strong>{}</strong>, thành công!", html_encode(&player.nick_name));
    }
    Ok(result)
}

const TIPS_MAIL: &str = "<span style=\"font-size:12px; color:#FF0000\">Tips: Click vào Items bạn cần, chương trình sẻ tự động thêm Item vào Item đính kèm.</span>";
const LIST_TITLE_STYLE: &str = "font-size: 18px; font-weight: bold; color: #003366; margin: 3px 3px 3px 3px; height: 25px;";

/// AdminMethods.cs:167 Load_ItemIcon.
async fn load_item_icon(app: &App, category_id: i32, page_number: i32, show_smartpaginator: bool) -> String {
    let items = bussiness::get_single_category(app, category_id).await;
    let items: Vec<&ItemTemplateInfo> = items.iter().collect();
    let mut html = format!(
        "<div style=\"{LIST_TITLE_STYLE}\">List Item</div><div style=\"min-height: 407px; width: 100%\"><table>{}</table></div>{TIPS_MAIL}",
        icon_grid(app, &items, page_number, 16, 4, |i| format!("{}, {}", i.template_id, i.max_count), false)
    );
    if show_smartpaginator {
        html += &paginator(items.len(), 4, 16, &format!("loading_ItemIcon({category_id}, newPage, false);"));
    }
    html
}

/// AdminMethods.cs:186 Load_ItemIconFilter: items whose name contains the keyword (case and
/// Vietnamese accents ignored) or whose TemplateID is the keyword; CategoryID 0 searches every
/// category; an empty keyword lists the category as Load_ItemIcon does.
async fn load_item_icon_filter(app: &App, category_id: i32, keyword: Option<&str>, page_number: i32, show_smartpaginator: bool) -> String {
    let keyword = keyword.unwrap_or("").trim();
    let owned: Vec<ItemTemplateInfo>;
    let items: Vec<&ItemTemplateInfo> = if keyword.is_empty() && category_id > 0 {
        owned = bussiness::get_single_category(app, category_id).await;
        owned.iter().collect()
    } else {
        let loaded = app.items.get_all_templates();
        let all: Vec<&ItemTemplateInfo> = if loaded.is_empty() {
            owned = bussiness::get_all_goods(app).await;
            owned.iter().collect()
        } else {
            loaded
        };
        let folded = fold_text(keyword);
        let id = parse_net_int(keyword);
        let is_match = |i: &ItemTemplateInfo| id.is_some() && Some(i.template_id) == id;
        let mut found: Vec<&ItemTemplateInfo> = all
            .into_iter()
            .filter(|i| category_id <= 0 || i.category_id == category_id)
            .filter(|i| folded.is_empty() || is_match(i) || fold_text(&i.name).contains(&folded))
            .collect();
        // OrderBy(exact ID first).ThenBy(TemplateID): a stable sort.
        found.sort_by_key(|i| (if is_match(i) { 0 } else { 1 }, i.template_id));
        found
    };
    let title = if keyword.is_empty() { "List Item".to_string() } else { format!("Tìm \"{}\": {} item", html_encode(keyword), items.len()) };
    let mut html = format!("<div style=\"{LIST_TITLE_STYLE}\">{title}</div><div style=\"min-height: 407px; width: 100%\">");
    if items.is_empty() {
        html += "<p style=\"margin: 10px\">Không tìm thấy item nào.</p>";
    } else {
        html += &format!(
            "<table>{}</table>",
            icon_grid(app, &items, page_number, 16, 4, |i| format!("{}, {}", i.template_id, i.max_count), !keyword.is_empty())
        );
    }
    html += "</div>";
    html += TIPS_MAIL;
    if show_smartpaginator {
        html += &if items.len() > 16 {
            paginator(items.len(), 4, 16, &format!("loading_ItemIcon({category_id}, newPage, false);"))
        } else {
            "<script type=\"text/javascript\">$('#show_smartpaginator').empty();</script>".to_string()
        };
    }
    html
}

/// AdminMethods.cs:232 FoldText: lower case without Vietnamese accents ("Đá Cường Hoá" -> "da cuong
/// hoa"): FormD, combining marks dropped, đ/Đ as d.
pub(crate) fn fold_text(text: &str) -> String {
    text.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .map(|c| {
            if c == 'đ' || c == 'Đ' {
                'd'
            } else {
                let mut l = c.to_lowercase();
                match (l.next(), l.next()) {
                    (Some(x), None) => x,
                    _ => c,
                }
            }
        })
        .collect()
}

/// AdminMethods.cs:262 Load_ItemIcon2: the fusion items, for a fusion slot.
async fn load_item_icon2(app: &App, slot: i32, page_number: i32, show_smartpaginator: bool) -> String {
    let items = bussiness::get_fusion_type(app).await;
    let items: Vec<&ItemTemplateInfo> = items.iter().collect();
    let mut html = format!(
        "<table>{}</table></div><span style=\"font-size:12px; color:#FF0000\">Tips: Click vào Items bạn cần, chương trình sẻ tự động thêm Item vào slot.</span>",
        icon_grid(app, &items, page_number, 20, 5, |i| format!("{},{slot}", i.template_id), false)
    );
    if show_smartpaginator {
        html += &paginator(items.len(), 3, 20, &format!("loading_ItemIcon2({slot}, newPage, false);"));
    }
    html
}

/// AdminMethods.cs:280 AddItemsMail. `keys`: the slot options, "validDays.strengthen.attack.defend.agility.luck";
/// "default" for a newly attached item (permanent, composed to MAX_COMPOSE when it can be composed).
async fn add_items_mail(app: &App, good_ids: i32, keys: Option<&str>, is_popup: i32) -> String {
    let Some(item) = bussiness::get_single_goods(app, good_ids).await else { return String::new() };
    let keys = if keys == Some("default") {
        let compose = if item.can_compose { app.setting_int("MAX_COMPOSE", 50) } else { 0 };
        Some(format!("0.0.{compose}.{compose}.{compose}.{compose}"))
    } else {
        keys.map(str::to_string)
    };
    let popup = if (item.can_compose || item.can_strengthen) && is_popup == 1 {
        format!("{},ItemsInfo.{},popupInfo", item.template_id, encode(keys.as_deref()))
    } else {
        format!("{},ItemsInfo,popup", item.template_id)
    };
    item_html::icon(&item_html::icon_url(Some(&item), app.resource()), &format!("class=\"personPopupTrigger\" alt=\"{popup}\""), "", 90)
}

/// AdminMethods.cs:320 IconGrid. `click_args`: the arguments of the call_addItems(...) click
/// handler; `captions`: the item name and ID under each icon.
fn icon_grid(
    app: &App,
    items: &[&ItemTemplateInfo],
    page: i32,
    per_page: i32,
    per_row: i32,
    click_args: impl Fn(&ItemTemplateInfo) -> String,
    captions: bool,
) -> String {
    let mut i = per_page.wrapping_mul(page).wrapping_sub(per_page).max(0) as usize;
    let end = (per_page.wrapping_mul(page).max(0) as usize).min(items.len());
    let mut html = String::new();
    loop {
        html += "<tr>";
        let mut s = 0;
        while s < per_row && i < end {
            let item = items[i];
            let id = item.template_id;
            html += "<td style=\"text-align: center; border: thin #000080 solid; width: 95px; height: 95px;\"";
            let src = item_html::icon_url(Some(item), app.resource());
            if item.pic != "default" && id != -300 && id != -200 && id != -100 && id != 10200 {
                html += "onmouseout=\"$(this).css({ background: '#C4C4C4'});\"";
                html += "onmouseover=\"$(this).css({ background: '#D2FFA6'});\">";
                html += &item_html::icon_box(
                    &item_html::icon(
                        &src,
                        &format!("class=\"personPopupTrigger\" onclick=\"call_addItems({});\" alt=\"{id},ItemsInfo,popup\"", click_args(item)),
                        "cursor: pointer; ",
                        90,
                    ),
                    95,
                );
            } else {
                html += ">";
                html += &item_html::icon_box(&item_html::icon(&src, "alt=\"\"", "", 90), 95);
            }
            if captions {
                html += &format!(
                    "<div style=\"font-size: 11px; line-height: 13px; width: 95px; overflow: hidden; word-wrap: break-word;\">{}<br /><span style=\"color: #666666\">{id}</span></div>",
                    html_encode(&item.name)
                );
            }
            html += "</td>";
            s += 1;
            i += 1;
        }
        html += "</tr>";
        if i >= end {
            break;
        }
    }
    html
}

/// AdminMethods.cs:357 Paginator.
fn paginator(total: usize, length: i32, per_page: i32, on_change: &str) -> String {
    format!(
        "<script type=\"text/javascript\">$(function() {{$('#show_smartpaginator').smartpaginator({{ totalrecords: {total},length: {length}, recordsperpage: {per_page}, controlClass:'pager2', onchange: function (newPage) {{{on_change}}}}});}});</script>"
    )
}

/// AdminMethods.cs:365 GameOptions: the Server_Config options the "Cấu hình" page
/// (Admin/serverConfig.aspx) can switch on and off, with their GameProperties defaults
/// (the ConfigProperty attributes, Bussiness/GameProperties.cs:73-95).
const GAME_OPTIONS: &[(&str, bool)] = &[
    ("CardResetAlwaysMax", false),
    ("TexpNoDailyLimit", false),
    ("ItemAdvanceAlwaysSucceed", false),
    ("WishBeadAlwaysSucceed", false),
    ("StrengthenAlwaysSucceed", true),
    ("FreeMatchCountsAsGuildWar", false),
    ("SkipCheckCode", false),
    ("BotMatchIgnoreAimTime", false),
];

/// AdminMethods.cs:378 GetGameOptions: the current value of each game option; an option missing
/// from Server_Config (or not a bool) has its GameProperties default.
async fn get_game_options(app: &App) -> Json {
    let mut options = Vec::new();
    for (name, default) in GAME_OPTIONS {
        let value = bussiness::get_server_property_by_key(app, name).await.and_then(|v| crate::json::parse_net_bool(&v)).unwrap_or(*default);
        options.push((*name, value.into()));
    }
    obj(options)
}

/// AdminMethods.cs:400 SetGameOption: saves one game option, then asks the center server to make
/// every server re-read Server_Config. Saved is false for an unknown option or a database error;
/// Reloaded is false when the center server could not be reached.
async fn set_game_option(app: &App, name: Option<&str>, value: bool) -> Json {
    let Some(name) = name.filter(|n| GAME_OPTIONS.iter().any(|(o, _)| o == n)) else {
        return obj(vec![("Saved", false.into()), ("Reloaded", false.into())]);
    };
    let saved = bussiness::update_server_property_by_key(app, name, ddt_core::netfmt::bool_str(value)).await;
    let mut reloaded = false;
    if saved {
        tracing::info!("Game option {} = {}", name, ddt_core::netfmt::bool_str(value));
        match ddt_core::web::center::reload(&app.http, &app.settings, "gameproperties").await {
            Ok(r) => reloaded = r,
            Err(e) => tracing::warn!("Reloading the game options on the servers failed: {e:#}"),
        }
    }
    obj(vec![("Saved", saved.into()), ("Reloaded", reloaded.into())])
}

/// AdminMethods.cs:432 GetEdictums: the server notices (Edictum_List) for the "Thông báo" page.
async fn get_edictums(app: &App) -> Json {
    let list = bussiness::get_all_edictum(app)
        .await
        .into_iter()
        .map(|e| {
            obj(vec![
                ("ID", e.id.into()),
                ("Title", e.title.into()),
                ("Text", e.text.replace("\r\n", "\n").into()),
                ("BeginDate", e.begin_date.format("%Y-%m-%d").to_string().into()),
                ("EndDate", e.end_date.format("%Y-%m-%d").to_string().into()),
            ])
        })
        .collect();
    Json::Arr(list)
}

/// AdminMethods.cs:454 SaveEdictum: adds (ID 0) or updates a server notice, then asks the game
/// servers to reload the notice list.
async fn save_edictum(app: &App, id: i32, title: Option<&str>, text: Option<&str>, begin_date: Option<&str>, end_date: Option<&str>) -> Json {
    let parse = |d: Option<&str>| d.and_then(ddt_core::db::parse_net_date);
    let (Some(title), Some(begin), Some(end)) = (title.filter(|t| !t.trim().is_empty()), parse(begin_date), parse(end_date)) else {
        return obj(vec![("Saved", false.into()), ("Reloaded", false.into())]);
    };
    let info = EdictumInfo {
        id,
        title: title.trim().to_string(),
        // only \n: the Flash client breaks the line at \r and again at \n, so \r\n shows a blank line
        text: text.unwrap_or("").replace("\r\n", "\n").replace('\r', "\n"),
        begin_date: begin.date().and_hms_opt(0, 0, 0).unwrap(),
        end_date: end.date().and_hms_opt(0, 0, 0).unwrap(),
    };
    let saved = bussiness::save_edictum(app, &info).await;
    if saved {
        tracing::info!("Server notice {} saved: {}", if id == 0 { "(new)".to_string() } else { id.to_string() }, info.title);
    }
    let reloaded = saved && reload_edictums(app).await;
    obj(vec![("Saved", saved.into()), ("Reloaded", reloaded.into())])
}

/// AdminMethods.cs:480 DeleteEdictum.
async fn delete_edictum(app: &App, id: i32) -> Json {
    let deleted = bussiness::delete_edictum(app, id).await;
    if deleted {
        tracing::info!("Server notice {} deleted", id);
    }
    let reloaded = deleted && reload_edictums(app).await;
    obj(vec![("Saved", deleted.into()), ("Reloaded", reloaded.into())])
}

/// AdminMethods.cs:494 ReloadEdictums: the game servers keep the list of notices; false when the
/// center server is not reachable.
async fn reload_edictums(app: &App) -> bool {
    match ddt_core::web::center::reload(&app.http, &app.settings, "edictum").await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("Reloading the server notices on the game servers failed: {e:#}");
            false
        }
    }
}

/// AdminMethods.cs:508 NotBuiltYet.
fn not_built_yet() -> String {
    "<script type=\"text/javascript\">tb_showMiniPanel();</script>".into()
}

fn shop_date(text: &str) -> Option<NaiveDateTime> {
    ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S"]
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(text, format).ok())
}

fn shop_item_from_json(data: Option<&str>) -> Result<bussiness::ShopItem, String> {
    let value = crate::json::parse_object(data.ok_or_else(|| "Missing shop item data".to_string())?).map_err(|e| e.to_string())?;
    let int = |key: &str| {
        value
            .get_ignore_case(key)
            .and_then(Json::to_int)
            .ok_or_else(|| format!("Invalid {key}"))
    };
    let number = |key: &str| {
        value
            .get_ignore_case(key)
            .map(Json::token_string)
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("Invalid {key}"))
    };
    let boolean = |key: &str| {
        value
            .get_ignore_case(key)
            .and_then(Json::to_bool)
            .ok_or_else(|| format!("Invalid {key}"))
    };
    let text = |key: &str| {
        value
            .get_ignore_case(key)
            .and_then(|v| v.to_net_string().ok().flatten())
            .ok_or_else(|| format!("Invalid {key}"))
    };
    let start_date = text("StartDate")?;
    let end_date = text("EndDate")?;
    let start = shop_date(&start_date).ok_or_else(|| "Invalid StartDate".to_string())?;
    let end = shop_date(&end_date).ok_or_else(|| "Invalid EndDate".to_string())?;
    let show_in_shop = match value.get_ignore_case("ShowInShop") {
        Some(value) => value.to_bool().ok_or_else(|| "Invalid ShowInShop".to_string())?,
        None => true,
    };
    let show_type = match value.get_ignore_case("ShowType") {
        Some(value) => value.to_int().ok_or_else(|| "Invalid ShowType".to_string())?,
        None => 1,
    };
    let item = bussiness::ShopItem {
        id: int("ID")?,
        shop_id: int("ShopID")?,
        group_id: int("GroupID")?,
        template_id: int("TemplateID")?,
        buy_type: int("BuyType")?,
        is_continue: boolean("IsContinue")?,
        is_bind: int("IsBind")?,
        is_vouch: int("IsVouch")?,
        label: number("Label")?,
        beat: number("Beat")?,
        a_unit: int("AUnit")?,
        a_price1: int("APrice1")?,
        a_value1: int("AValue1")?,
        a_price2: int("APrice2")?,
        a_value2: int("AValue2")?,
        a_price3: int("APrice3")?,
        a_value3: int("AValue3")?,
        b_unit: int("BUnit")?,
        b_price1: int("BPrice1")?,
        b_value1: int("BValue1")?,
        b_price2: int("BPrice2")?,
        b_value2: int("BValue2")?,
        b_price3: int("BPrice3")?,
        b_value3: int("BValue3")?,
        c_unit: int("CUnit")?,
        c_price1: int("CPrice1")?,
        c_value1: int("CValue1")?,
        c_price2: int("CPrice2")?,
        c_value2: int("CValue2")?,
        c_price3: int("CPrice3")?,
        c_value3: int("CValue3")?,
        is_cheap: boolean("IsCheap")?,
        limit_count: int("LimitCount")?,
        start_date,
        end_date,
        sort: int("Sort")?,
        show_in_shop,
        show_type,
    };
    if item.id <= 0
        || item.template_id <= 0
        || !(0..=1).contains(&item.is_bind)
        || !(0..=1).contains(&item.is_vouch)
        || item.limit_count < -1
        || end < start
    {
        return Err("Kiểm tra lại ID, TemplateID, cờ Bind/Vouch, số lượng giới hạn và thời hạn.".into());
    }
    Ok(item)
}

async fn save_shop_item(app: &App, data: Option<&str>, is_update: bool) -> Json {
    let item = match shop_item_from_json(data) {
        Ok(item) => item,
        Err(message) => return obj(vec![("Saved", false.into()), ("Message", message.into())]),
    };
    match bussiness::save_shop_item(app, &item, is_update).await {
        Ok(()) => obj(vec![
            ("Saved", true.into()),
            ("Message", "Đã lưu vào database. Nạp lại shop hoặc khởi động lại game server để áp dụng.".into()),
        ]),
        Err(message) if message.starts_with("Không tìm thấy món shop") || message.starts_with("ID món shop đã tồn tại") => {
            obj(vec![("Saved", false.into()), ("Message", message.into())])
        }
        Err(error) => {
            tracing::error!("SaveShopItem {}: {error}", item.id);
            obj(vec![("Saved", false.into()), ("Message", "Không lưu được món shop hoặc trạng thái bán.".into())])
        }
    }
}

async fn delete_shop_item(app: &App, id: i32) -> Json {
    if id <= 0 {
        return obj(vec![("Saved", false.into()), ("Message", "ID không hợp lệ.".into())]);
    }
    match bussiness::delete_shop_item(app, id).await {
        Ok(deleted) => obj(vec![
            ("Saved", deleted.into()),
            ("Message", if deleted { "Đã xóa món shop." } else { "Không tìm thấy món shop." }.into()),
        ]),
        Err(error) => {
            tracing::error!("DeleteShopItem {id}: {error}");
            obj(vec![("Saved", false.into()), ("Message", "Không xóa được món shop.".into())])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_vietnamese() {
        assert_eq!(fold_text("Đá Cường Hoá"), "da cuong hoa");
        assert_eq!(fold_text("ĐẠI BÁC"), "dai bac");
    }

    #[test]
    fn paginator_text() {
        assert_eq!(
            paginator(40, 4, 16, "loading_ItemIcon(1, newPage, false);"),
            "<script type=\"text/javascript\">$(function() {$('#show_smartpaginator').smartpaginator({ totalrecords: 40,length: 4, recordsperpage: 16, controlClass:'pager2', onchange: function (newPage) {loading_ItemIcon(1, newPage, false);}});});</script>"
        );
    }

    #[test]
    fn shop_dates_accept_datetime_local_values() {
        assert_eq!(shop_date("2026-12-11T23:55"), Some(NaiveDateTime::parse_from_str("2026-12-11T23:55:00", "%Y-%m-%dT%H:%M:%S").unwrap()));
        assert!(shop_date("not-a-date").is_none());
    }
}
