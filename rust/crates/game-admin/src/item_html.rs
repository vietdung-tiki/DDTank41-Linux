//! GameAdmin.Web/ItemHtml.cs (GameAdmin/adminClass.cs): item icon URLs and the search result table.

use game_logic::data::item_template_info::ItemTemplateInfo;

const NO_ICON: &str = "../Images/7road.png";

/// ItemHtml.cs:14 IconPaths: icon path under the resource site by CategoryID; {0} = Pic, {1} = "m"/"f".
fn icon_path(category_id: i32) -> Option<&'static str> {
    Some(match category_id {
        1 => "image/equip/{1}/head/{0}/icon_1.png",
        2 => "image/equip/{1}/glass/{0}/icon_1.png",
        3 => "image/equip/{1}/hair/{0}/icon_1.png",
        4 => "image/equip/{1}/eff/{0}/icon_1.png",
        5 => "image/equip/{1}/cloth/{0}/icon_1.png",
        6 => "image/equip/{1}/face/{0}/icon_1.png",
        7 | 27 => "image/arm/{0}/00.png",
        8 => "image/equip/armlet/{0}/icon.png",
        9 => "image/equip/ring/{0}/icon.png",
        11 | 30 | 34 | 35 | 36 | 40 | 60 => "image/unfrightprop/{0}/icon.png",
        12 => "image/task/{0}/icon.png",
        13 => "image/equip/{1}/suits/{0}/icon_1.png",
        14 => "image/equip/necklace/{0}/icon.png",
        15 => "image/equip/wing/{0}/icon.png",
        16 => "image/specialprop/chatBall/{0}/icon.png",
        17 | 31 => "image/equip/offhand/{0}/icon.png",
        18 => "image/cardbox/{0}/icon.png",
        19 | 20 | 23 | 28 | 29 => "image/prop/{0}/icon.png",
        25 => "image/gift/{0}/icon.png",
        26 => "image/card/{0}/icon.jpg",
        50 => "image/petequip/arm/{0}/icon.png",
        51 => "image/petequip/hat/{0}/icon.png",
        52 => "image/petequip/cloth/{0}/icon.png",
        _ => return None,
    })
}

/// ItemHtml.cs:53 IconUrl; `resource` is AppSettings["Resource"] (null concatenates as "").
pub fn icon_url(item: Option<&ItemTemplateInfo>, resource: &str) -> String {
    let item = match item {
        Some(i) if i.pic != "default" => i,
        _ => return NO_ICON.to_string(),
    };
    match icon_path(item.category_id) {
        None => NO_ICON.to_string(),
        Some(path) => format!("{resource}{}", path.replace("{0}", &item.pic).replace("{1}", if item.need_sex == 1 { "m" } else { "f" })),
    }
}

/// ItemHtml.cs:70 Icon: an item icon that cannot stretch its cell (scaled down to fit `size` px,
/// replaced by the "no icon" picture when it does not load). `attributes` and `style` are written
/// as they are.
pub fn icon(src: &str, attributes: &str, style: &str, size: i32) -> String {
    format!(
        "<img {attributes} src=\"{src}\" style=\"{style}max-width: {size}px; max-height: {size}px; vertical-align: middle;\" onerror=\"this.onerror = null; this.src = '{NO_ICON}';\" />"
    )
}

/// ItemHtml.cs:77 IconBox: a fixed-size box for an item icon.
pub fn icon_box(icon: &str, size: i32) -> String {
    format!(
        "<div style=\"width: {size}px; height: {size}px; overflow: hidden; display: flex; align-items: center; justify-content: center; margin: auto;\">{icon}</div>"
    )
}

/// ItemHtml.cs:84 StrengthenBonus: Math.Round(value * 1.1^level - value) (to even), printed as a double.
pub fn strengthen_bonus(value: i32, level: i32) -> String {
    let v = value as f64;
    ddt_core::netfmt::f64_str((v * 1.1f64.powi(level) - v).round_ties_even())
}

/// ItemHtml.cs:89 MidTable.
pub fn mid_table(name: &str, category_id: i32, template_id: i32, icon_src: &str, pic: &str) -> String {
    let mut html = format!(
        "<td class=\"style7\"><table class=\"style1\"><tr><td class=\"style6\" colspan=\"2\">{}</td></tr><tr><td class=\"style2\" rowspan=\"3\">{}",
        if name.is_empty() { "Default" } else { name },
        icon_box(&icon(icon_src, &format!("class=\"personPopupTrigger\" alt=\"{template_id},ItemsInfo,popup\""), "", 90), 95)
    );
    let disabled = matches!(category_id, 21 | 31 | 10 | 27) || pic == "default";
    let actions = ["Thêm vào...", "Xoá Item", "Chỉnh sửa"];
    for (i, action) in actions.iter().enumerate() {
        html += if i == 0 { "</td>" } else { "</td></tr><tr>" };
        html += "<td class=\"style6a\">";
        if disabled {
            html += action;
        } else {
            html += &format!("<a href=\"javascript:void(0);\" onclick=\"call_CSharp({},{template_id});\" >{action}</a>", i + 1);
        }
    }
    html + "</td></tr></table></td>"
}
