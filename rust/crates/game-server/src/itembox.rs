//! ItemBoxMgr (Bussiness/Managers/ItemBoxMgr.cs): box contents (SP_ItemsBox_All) and the
//! ItemMgr time boxes (SP_TimeBox_Award_All, FindItemBoxTypeAndLv).

use std::collections::HashMap;

use rand::Rng;

use crate::item::ItemInfo;
use crate::world::World;

#[derive(Debug, Clone)]
pub struct ItemBoxInfo {
    pub template_id: i32,
    pub is_select: bool,
    pub is_bind: bool,
    pub item_valid: i32,
    pub item_count: i32,
    pub strengthen_level: i32,
    pub attack_compose: i32,
    pub defend_compose: i32,
    pub agility_compose: i32,
    pub luck_compose: i32,
    pub random: i32,
    pub is_tips: i32,
    pub is_logs: bool,
}

#[derive(Debug, Default)]
pub struct ItemBoxes {
    /// m_itemBoxs: DataId -> rows in SP order.
    pub boxes: HashMap<i32, Vec<ItemBoxInfo>>,
    /// ItemMgr._timeBoxs values in load order: (Type, Level, TemplateID).
    pub time_boxes: Vec<(i32, i32, i32)>,
}

impl ItemBoxes {
    pub fn from_rows(boxes: Vec<ddt_core::R>, time_boxes: Vec<ddt_core::R>) -> Self {
        let mut m = ItemBoxes::default();
        for r in &boxes {
            m.boxes.entry(r.i32("ID")).or_default().push(ItemBoxInfo {
                template_id: r.i32("TemplateId"),
                is_select: r.bool("IsSelect"),
                is_bind: r.bool("IsBind"),
                item_valid: r.i32("ItemValid"),
                item_count: r.i32("ItemCount"),
                strengthen_level: r.i32("StrengthenLevel"),
                attack_compose: r.i32("AttackCompose"),
                defend_compose: r.i32("DefendCompose"),
                agility_compose: r.i32("AgilityCompose"),
                luck_compose: r.i32("LuckCompose"),
                random: r.i32("Random"),
                is_tips: r.i32("IsTips"),
                is_logs: r.bool("IsLogs"),
            });
        }
        // ItemMgr.LoadItem: a Dictionary by ID (the first row of an ID wins)
        let mut seen = Vec::new();
        for r in &time_boxes {
            let id = r.i32("ID");
            if !seen.contains(&id) {
                seen.push(id);
                m.time_boxes.push((r.i32("Type"), r.i32("Level"), r.i32("TemplateID")));
            }
        }
        m
    }

    /// ItemMgr.FindItemBoxTypeAndLv: the TemplateID of the first time box of that type and level.
    pub fn find_type_and_lv(&self, type_: i32, lv: i32) -> Option<i32> {
        self.time_boxes.iter().find(|b| b.0 == type_ && b.1 == lv).map(|b| b.2)
    }
}

/// The currencies CreateItemBox(DateId, items, ref gold, ref point, ref giftToken, ref exp,
/// ref honor) adds up (that overload: -100 gold, -200 point, -300 giftToken, 11107 exp,
/// -800 honor; -1100 has no template and drops nothing).
#[derive(Debug, Default, Clone, Copy)]
pub struct BoxMoney {
    pub gold: i32,
    pub point: i32,
    pub gift_token: i32,
    pub exp: i32,
    pub honor: i32,
}

/// ItemBoxMgr.GetRandomUnrepeatArray(min, max, count).
fn random_unrepeat(min: i32, max: i32, count: usize) -> Vec<i32> {
    let mut rng = rand::thread_rng();
    let mut out: Vec<i32> = Vec::with_capacity(count);
    while out.len() < count {
        let j = rng.gen_range(min..=max);
        if !out.contains(&j) {
            out.push(j);
        }
    }
    out
}

/// ItemBoxMgr.CreateItemBox(DateId, null, itemInfos, ref gold, ref point, ref giftToken,
/// ref exp, ref honor): every IsSelect row, plus one random row among the !IsSelect rows whose
/// Random is at least NextStatic(max Random). None when the box does not exist.
pub fn create_item_box(world: &World, date_id: i32) -> Option<(Vec<ItemInfo>, BoxMoney)> {
    let all = world.tables.item_boxes.boxes.get(&date_id)?;
    let mut list: Vec<&ItemBoxInfo> = all.iter().filter(|s| s.is_select).collect();
    let mut max_round = 0;
    if list.len() < all.len() {
        let max = all.iter().filter(|s| !s.is_select).map(|s| s.random).max().unwrap_or(0);
        // ThreadSafeRandom.NextStatic(max): [0, max)
        max_round = if max > 0 { rand::thread_rng().gen_range(0..max) } else { 0 };
    }
    let source: Vec<&ItemBoxInfo> = all.iter().filter(|s| !s.is_select && s.random >= max_round).collect();
    if !source.is_empty() {
        for i in random_unrepeat(0, source.len() as i32 - 1, 1) {
            list.push(source[i as usize]);
        }
    }
    let mut money = BoxMoney::default();
    let mut items = Vec::new();
    for info in list {
        match info.template_id {
            -800 => money.honor += info.item_count,
            -200 => money.point += info.item_count,
            -300 => money.gift_token += info.item_count,
            -100 => money.gold += info.item_count,
            11107 => money.exp += info.item_count,
            tid => {
                let Some(t) = world.template(tid) else { continue };
                let mut item = ItemInfo::create_from_template(t, info.item_count, 101);
                item.is_binds = info.is_bind;
                item.valid_date = info.item_valid;
                item.strengthen_level = info.strengthen_level;
                item.attack_compose = info.attack_compose;
                item.defend_compose = info.defend_compose;
                item.agility_compose = info.agility_compose;
                item.luck_compose = info.luck_compose;
                items.push(item);
            }
        }
    }
    Some((items, money))
}
