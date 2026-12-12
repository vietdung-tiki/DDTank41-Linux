//! GameAdmin.Web/ItemPages.cs: the code-behind of the GameAdmin pages, ported. Each function
//! returns the text written before the page (WebForms' Response.Write) and fills the page's
//! asp:Label texts.

use std::collections::HashMap;

use ddt_core::html::html_encode;
use quick_xml::events::Event;
use quick_xml::Reader;

use crate::app::App;
use crate::bussiness;
use crate::item_html;
use crate::json::parse_net_int;
use crate::webforms::Labels;

/// ItemPages.cs:26 SendMail5Item (Admin/sendMail5Item.aspx): the item category menu and the
/// hidden fields of the 5 attachment slots.
pub fn send_mail5_item(app: &App, labels: &mut Labels) {
    let mut html = menu(app, "Admin/data/MiniMenuItems.xml");
    for s in 1..6 {
        html += &format!("<input id=\"HiddenItem{s}\" value=\"\" type=\"hidden\" />");
        html += &format!("<input id=\"HiddenCount{s}\" value=\"1\" type=\"hidden\" />");
        for field in ["Valid", "Streng", "Attack", "Defend", "Agility", "Luck"] {
            html += &format!("<input id=\"Hidden{field}{s}\" value=\"0\" type=\"hidden\" />");
        }
    }
    labels.set("ShowLoadMenu", html);
}

/// ItemPages.cs:42 Popup (Admin/popup.aspx?IDs=TemplateID&keys=ItemsInfo): the item tooltip.
pub async fn popup(app: &App, ids: Option<&str>, keys: Option<&str>, labels: &mut Labels) -> String {
    let (Some(ids), Some(keys)) = (ids.filter(|s| !s.is_empty()), keys.filter(|s| !s.is_empty())) else {
        return "Request Fail!".into();
    };
    let Some(template_id) = parse_net_int(ids) else { return "Request Fail!".into() };
    if keys != "ItemsInfo" {
        return html_encode(keys);
    }
    item_info(app, template_id, None, labels).await
}

/// ItemPages.cs:59 PopupInfo (Admin/popupInfo.aspx?IDs=TemplateID&keys=ItemsInfo.valid.strengthen.attack.defend.agility.luck):
/// the tooltip of an attached item with its options.
pub async fn popup_info(app: &App, ids: Option<&str>, keys: Option<&str>, labels: &mut Labels) -> String {
    let (Some(ids), Some(keys)) = (ids.filter(|s| !s.is_empty()), keys.filter(|s| !s.is_empty())) else {
        return "Request Fail!".into();
    };
    let Some(template_id) = parse_net_int(ids) else { return "Request Fail!".into() };
    let parts: Vec<&str> = keys.split('.').collect();
    if parts[0] != "ItemsInfo" {
        return html_encode(keys);
    }
    let mut options = [0i32; 6];
    for (i, o) in options.iter_mut().enumerate() {
        match parts.get(i + 1).and_then(|p| parse_net_int(p)) {
            Some(v) => *o = v,
            None => return "Request Fail!".into(),
        }
    }
    item_info(app, template_id, Some(options), labels).await
}

/// ItemPages.cs:83 CustomItem (Admin/customItem.aspx?IDs=TemplateID&keys=customItems,slot): the
/// attachment options form.
pub async fn custom_item(app: &App, ids: Option<&str>, keys: Option<&str>, labels: &mut Labels) -> String {
    let (Some(ids), Some(keys)) = (ids.filter(|s| !s.is_empty()), keys.filter(|s| !s.is_empty())) else {
        return "Request Fail!".into();
    };
    let Some(template_id) = parse_net_int(ids) else { return "Request Fail!".into() };
    let parts: Vec<&str> = keys.split(',').collect();
    let slot = if parts[0] == "customItems" && parts.len() >= 2 { parse_net_int(parts[1]) } else { None };
    let Some(slot) = slot else { return html_encode(keys) };
    let Some(item) = bussiness::get_single_goods(app, template_id).await else {
        return format!("Không tìm thấy Item có ID: {template_id}");
    };
    let ok = format!(
        "<p style=\"width: 100%; height:18px; text-align:center;\"><a style=\"font-size: 15px; font-weight: bold;\" href=\"javascript:void(0);\" onclick=\"set_customitems({slot},{});\">[Xác nhận]</a>&nbsp;&nbsp;&nbsp;<a style=\"font-size: 15px; font-weight: bold;\" href=\"javascript:void(0);\" onclick=\"hide_customitem();\">[Huỷ]</a></p>",
        item.template_id
    );
    const HIDE_STRENGTHEN: &str = "<script type=\"text/javascript\">$(\"#sp_lbStr\").css({ display: \"none\" }); $(\"#sp_SelectStr\").css({ display: \"none\" })</script>";
    const HIDE_COMPOSE: &str = "<script type=\"text/javascript\">$(\"#sp_lbComp\").css({ display: \"none\" }); $(\"#sp_SelectComp\").css({ display: \"none\" })</script>";
    if item.can_compose || item.can_strengthen || item.can_equip {
        labels.set(
            "Btn",
            format!("{ok}{}{}", if item.can_strengthen { "" } else { HIDE_STRENGTHEN }, if item.can_compose { "" } else { HIDE_COMPOSE }),
        );
        return String::new();
    }
    "Vật phẩm này không có tuỳ chọn!<p style=\"width: 100%; height:18px; text-align:center;\"><a style=\"font-size: 15px; font-weight: bold;\" href=\"javascript:void(0);\" onclick=\"hide_customitem();\">[Đóng]</a></p>\
     <script type=\"text/javascript\">$(\"#Div_main\").css({ display: \"none\" })</script>"
        .into()
}

/// ItemPages.cs:113 ItemInfo. `options`: None for popup.aspx; for popupInfo.aspx: valid days,
/// strengthen, attack, defend, agility, luck.
async fn item_info(app: &App, template_id: i32, options: Option<[i32; 6]>, labels: &mut Labels) -> String {
    let Some(item) = bussiness::get_single_goods(app, template_id).await else {
        return format!("Không tìm thấy Item có ID: {template_id}");
    };
    let with_options = options.is_some();
    let o = options.unwrap_or_default();
    let name = if item.name.is_empty() { "Default Item" } else { item.name.as_str() };
    let (quality, color) = match item.quality {
        1 => ("Thô", "808080"),
        2 => ("Thường", "006600"),
        3 => ("Ưu", "0000FF"),
        4 => ("Tinh Anh", "990099"),
        5 => (if with_options { "Xuất sắc" } else { "xuất sắc" }, "FF9900"),
        _ => ("", ""),
    };
    let strengthen = if with_options { o[1] } else { 0 };

    labels.set(
        "ShowTitles",
        format!(
            "<span style=\"color:#{color}\"> {name}{}</span>",
            if with_options && item.can_strengthen { format!(" (+{strengthen})") } else { String::new() }
        ),
    );

    let main_stat = match item.category_id {
        1 | 5 => "Áo Giáp",
        7 | 27 => "Sát thương",
        17 | 31 => {
            if item.template_id == 17003 || item.template_id == 17004 {
                "Áo Giáp"
            } else {
                "Hồi phục"
            }
        }
        _ => "",
    };
    if !main_stat.is_empty() {
        labels.set(
            "ShowTitles0",
            format!(
                "{main_stat}:&nbsp;&nbsp;<span class=\"span_style205\"> {}{}</span>",
                item.property7,
                if with_options { format!(" (+{})", item_html::strengthen_bonus(item.property7, strengthen)) } else { String::new() }
            ),
        );
    }
    if item.attack != 0 {
        let stats = [("ShowAttack", item.attack, "Tấn Công"), ("ShowDefence", item.defence, "Phòng thủ"), ("ShowAgility", item.agility, "Nhanh nhẹn"), ("ShowLuck", item.luck, "May mắn")];
        for (i, (label, value, stat_name)) in stats.iter().enumerate() {
            labels.set(
                label,
                if with_options {
                    format!("{stat_name}:&nbsp;&nbsp; {value} (+{})", o[i + 2])
                } else {
                    format!("{stat_name}:&nbsp;&nbsp;<span class=\"span_style205\"> {value}</span>")
                },
            );
        }
    }
    labels.set("ShowDescription", item.description.clone());
    labels.set("ShowCategoryID", format!("Category:&nbsp;&nbsp;{}", item.category_id));
    labels.set("ShowTemplateID", format!("ID:&nbsp;&nbsp;{}", item.template_id));
    labels.set("Type", format!("Loại:&nbsp;&nbsp;<span class=\"style202\"> {}</span>", category_name(app, item.category_id)));
    labels.set("Quality", format!("Phẩm chất:&nbsp;&nbsp;<span style=\"color:#{color}\"> {quality}</span>"));
    if item.need_sex == 1 {
        labels.set(
            "LbSex",
            if with_options {
                "<span style=\"color:#FF0000\">Gới tính:&nbsp;&nbsp;Nam</span>"
            } else {
                "Gới tính:&nbsp;&nbsp;<span style=\"color:#FF0000\">Nam</span>"
            },
        );
    } else if item.need_sex == 2 {
        labels.set("LbSex", "Gới tính:&nbsp;&nbsp;<span style=\"color:#006600\">Nữ</span>");
    }
    if item.can_strengthen {
        labels.set("LbCan", "Có thể cường hoá");
    } else if item.can_compose {
        labels.set("LbCan", "Có thể hợp thành");
    }
    if with_options {
        if strengthen != 0 {
            labels.set("Lb_str", format!("<img alt=\"\" src=\"../Images/gunny/strengthenlevel/strengthenlevel{strengthen}.png\" />"));
        }
        labels.set(
            "Lb_valid",
            if o[0] != 0 { format!("Còn lại {} Ngày", o[0]) } else { "<span style=\"color:#FFCC00\">Hiệu Lực vĩnh cửu</span>".to_string() },
        );
    }
    String::new()
}

/// An XML element: (name, depth, attributes).
type XmlElement = (String, usize, Vec<(String, String)>);

/// The elements of an XML file, in document order.
fn xml_elements(path: &std::path::Path) -> Vec<XmlElement> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            tracing::error!("{}: {e}", path.display());
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    let mut reader = Reader::from_str(text.trim_start_matches('\u{feff}'));
    let mut depth = 0usize;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                out.push((String::from_utf8_lossy(e.name().as_ref()).into_owned(), depth, attrs(&e)));
                depth += 1;
            }
            Ok(Event::Empty(e)) => out.push((String::from_utf8_lossy(e.name().as_ref()).into_owned(), depth, attrs(&e))),
            Ok(Event::End(_)) => depth = depth.saturating_sub(1),
            Ok(Event::Eof) => break,
            Err(e) => {
                tracing::error!("{}: {e}", path.display());
                break;
            }
            _ => {}
        }
    }
    out
}

fn attrs(e: &quick_xml::events::BytesStart) -> Vec<(String, String)> {
    e.attributes()
        .flatten()
        .map(|a| (String::from_utf8_lossy(a.key.as_ref()).into_owned(), a.unescape_value().map(|v| v.into_owned()).unwrap_or_default()))
        .collect()
}

/// XmlElement.GetAttribute: "" when missing.
fn get_attribute(attrs: &[(String, String)], name: &str) -> String {
    attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).unwrap_or_default()
}

/// ItemPages.cs:202 CategoryName: the category name from Admin/data/LoadItemsCategory.xml
/// (Result/Item elements).
fn category_name(app: &App, category_id: i32) -> String {
    let id = category_id.to_string();
    xml_elements(&app.root.join("Admin/data/LoadItemsCategory.xml"))
        .into_iter()
        .filter(|(name, depth, _)| name == "Item" && *depth == 1)
        .find(|(_, _, a)| get_attribute(a, "ID") == id)
        .map(|(_, _, a)| get_attribute(&a, "Name"))
        .unwrap_or_default()
}

pub(crate) fn category_names(app: &App) -> HashMap<i32, String> {
    xml_elements(&app.root.join("Admin/data/LoadItemsCategory.xml"))
        .into_iter()
        .filter(|(name, depth, _)| name == "Item" && *depth == 1)
        .filter_map(|(_, _, attrs)| {
            let id = get_attribute(&attrs, "ID").parse::<i32>().ok()?;
            Some((id, get_attribute(&attrs, "Name")))
        })
        .collect()
}

/// ItemPages.cs:217 Menu (Default.aspx.cs GetXML): a menu of the root element's children's
/// Name / Script attributes.
fn menu(app: &App, file: &str) -> String {
    let mut html = String::from("<div class=\"menu\" id=\"NavigationMenu2\"><ul class=\"level1\">");
    for (_, _, a) in xml_elements(&app.root.join(file)).into_iter().filter(|(_, depth, _)| *depth == 1) {
        let name = get_attribute(&a, "Name");
        let script = get_attribute(&a, "Script");
        html += &format!(
            "<li><a  href=\"javascript:void(0);\" class=\"level1\" id=\"menuloaddata\" onclick=\"{};\">{}</a></li>",
            if script.is_empty() { "NULL" } else { &script },
            if name.is_empty() { "NULL" } else { &name }
        );
    }
    html + "</ul></div>"
}
