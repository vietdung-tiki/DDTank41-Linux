//! C#: Fighting.Server/GameObjects/ProxyPlayerInfo.cs

use std::rc::Rc;

use chrono::NaiveDateTime;
use game_logic::data::item_info::ItemInfo;
use game_logic::mgr::item_mgr::ItemMgr;

/// C#: ProxyPlayerInfo.cs:7 (auto-properties; the ones HandleGameRoomCreate never fills keep
/// their defaults: AntiAddictionRate 0, GPAddPlus 0, OfferAddPlus 0, ServerId 0, ...).
#[derive(Clone, Debug, Default)]
pub struct ProxyPlayerInfo {
    pub weapon_strength_level: i32,
    pub anti_addiction_rate: f64,
    pub auncher_experience_rate: f32,
    pub auncher_offer_rate: f32,
    pub auncher_riches_rate: f32,
    pub base_agility: f64,
    pub base_attack: f64,
    pub base_blood: f64,
    pub base_defence: f64,
    pub can_user_prop: bool,
    pub can_x2_exp: bool,
    pub can_x3_exp: bool,
    pub fight_football_style: Option<String>,
    pub gm_experience_rate: f32,
    pub gm_offer_rate: f32,
    pub gm_riches_rate: f32,
    pub gp_add_plus: f64,
    pub healstone: i32,
    pub healstone_count: i32,
    pub offer_add_plus: f64,
    pub second_weapon: i32,
    pub server_id: i32,
    pub strength_level: i32,
    pub template_id: i32,
    pub zone_id: i32,
    pub zone_name: String,
    pub gold_template_id: i32,
    /// C# `DateTime` default = 0001-01-01 00:00:00
    pub gold_begin_time: NaiveDateTime,
    pub gold_valid_date: i32,
}

/// `ItemInfo.CreateFromTemplate(ItemMgr.FindItemTemplate(id), 1, 1)`: a missing template gives a
/// null ItemInfo, which the callers dereference at once (NullReferenceException).
fn create(id: i32) -> Rc<ItemInfo> {
    let t = ItemMgr::find_item_template(id).unwrap_or_else(|| panic!("NullReferenceException: no item template {id}"));
    ItemInfo::create_from_template(t, 1, 1).expect("null: CreateFromTemplate")
}

impl ProxyPlayerInfo {
    /// C#: ProxyPlayerInfo.cs:67
    pub fn get_healstone(&self) -> Option<Rc<ItemInfo>> {
        let mut info = None;
        if self.healstone != 0 {
            let i = create(self.healstone);
            i.count.set(self.healstone_count);
            info = Some(i);
        }
        info
    }

    /// C#: ProxyPlayerInfo.cs:78
    pub fn get_item_info(&self) -> Option<Rc<ItemInfo>> {
        let mut info = None;
        if self.second_weapon != 0 {
            let i = create(self.second_weapon);
            i.strengthen_level.set(self.strength_level);
            info = Some(i);
        }
        info
    }

    /// C#: ProxyPlayerInfo.cs:89
    pub fn get_item_template_info(&self) -> Option<Rc<ItemInfo>> {
        let mut item_info: Option<Rc<ItemInfo>> = None;
        if self.template_id != 0 {
            let i = create(self.template_id);
            i.strengthen_level.set(self.weapon_strength_level);
            item_info = Some(i);
        }
        if self.gold_template_id != 0 {
            let i = item_info.as_ref().expect("NullReferenceException: itemInfo (TemplateId 0 with a gold template)");
            i.gold_equip.set(ItemMgr::find_item_template(self.gold_template_id));
            i.gold_begin_time.set(self.gold_begin_time);
            i.gold_valid_date.set(self.gold_valid_date);
        }
        item_info
    }
}

impl ProxyPlayerInfo {
    pub fn new() -> Self {
        ProxyPlayerInfo { gold_begin_time: net_min_date(), ..Default::default() }
    }
}

/// C# `default(DateTime)`.
pub fn net_min_date() -> NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()
}
