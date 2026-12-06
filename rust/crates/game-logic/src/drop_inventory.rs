//! C#: Game.Logic/DropInventory.cs. Static class: the drop tables of a fight.
//!
//! C# passes `ref List<ItemInfo> info` and may set it to null; here a null list is an empty Vec
//! (callers test `info != null` / `Count > 0`, which an empty Vec answers the same way for every
//! list these functions build). Every `ThreadSafeRandom.NextStatic` and `random.Next` draw is a
//! `crate::rnd` draw, in the same order.

use crate::prelude::*;

/// C#: DropInventory.cs:13
pub struct DropInventory;

thread_local! {
    /// C#: DropInventory.cs:19 `public static int roundDate = 0`
    pub static ROUND_DATE: Cell<i32> = const { Cell::new(0) };
}
// C#: DropInventory.cs:17 ThreadSafeRandom random: replaced by crate::rnd

/// `goods` may be null in C# (`ItemMgr.FindItemTemplate` of an unknown id): CreateFromTemplate returns null.
fn create_from_template(goods: Option<&'static ItemTemplateInfo>, count: i32, type_: i32) -> Option<Rc<ItemInfo>> {
    match goods {
        Some(g) => ItemInfo::create_from_template(g, count, type_),
        None => None,
    }
}

/// The `ItemInfo` setters used by the drops (`ValidDate` clamps values above 999 to 365).
fn apply_drop_item(item: &Rc<ItemInfo>, d: &DropItem) {
    item.is_binds.set(d.is_bind);
    let v = d.value_date;
    item.valid_date.set(if v > 999 { 365 } else { v });
    item.is_tips.set(d.is_tips);
    item.is_logs.set(d.is_logs);
}

/// `list.Select(s => s.Random).Max()`: InvalidOperationException on an empty (or null) list.
fn max_random(list: &[&'static DropItem]) -> i32 {
    list.iter().map(|s| s.random).max().expect("InvalidOperationException: Sequence contains no elements")
}

impl DropInventory {
    /// The common shape of AnswerDrop, BossDrop, BoxDrop, ...: condition, then GetDropItems, then
    /// `info = itemInfos` (null -> empty).
    fn simple_drop(type_: EDropType, para1: &str, para2: &str, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let drop_id = Self::get_drop_condiction(type_, para1, para2);
        if drop_id > 0 {
            let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
            if Self::get_drop_items(type_, drop_id, &mut item_infos) {
                *info = item_infos;
                return true;
            }
        }
        false
    }

    /// C#: DropInventory.cs:21 (static)
    pub fn answer_drop(answer_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Answer, &answer_id.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:36 (static)
    pub fn boss_drop(mission_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Boss, &mission_id.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:51 (static)
    pub fn box_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let num = e.0;
        Self::simple_drop(EDropType::Box, &num.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:67 (static)
    pub fn card_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let num = e.0;
        Self::simple_drop(EDropType::Cards, &num.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:83 (static)
    pub fn get_pet_drop(copy_id: i32, user: i32, info: &mut Vec<&'static PetTemplateInfo>) -> bool {
        let drop_id = Self::get_drop_condiction(EDropType::Trminhpc, &copy_id.to_string(), &user.to_string());
        if drop_id > 0 {
            let mut infos: Vec<&'static PetTemplateInfo> = Vec::new();
            if Self::get_drop_pets(EDropType::Trminhpc, drop_id, &mut infos) {
                *info = infos;
                return true;
            }
        }
        false
    }
    /// C#: DropInventory.cs:98 (static)
    pub fn copy_all_drop(copy_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let drop_id = Self::get_drop_condiction(EDropType::Copy, &copy_id.to_string(), "0");
        if drop_id > 0 {
            let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
            if Self::get_all_drop_items(EDropType::Copy, drop_id, &mut item_infos) {
                *info = item_infos;
                return true;
            }
        }
        false
    }
    /// C#: DropInventory.cs:113 (static)
    pub fn copy_drop(copy_id: i32, user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Copy, &copy_id.to_string(), &user.to_string(), info)
    }
    /// C#: DropInventory.cs:128 (static)
    pub fn copy_system_drop(copy_id: i32, open_count: i32) -> Vec<Rc<ItemInfo>> {
        let num4 = cast::convert_to_i32(open_count as f64 * 0.1);
        let num5 = cast::convert_to_i32(open_count as f64 * 0.3);
        let num6 = open_count - num4 - num5;
        let mut list: Vec<Rc<ItemInfo>> = Vec::new();
        // `itemInfos[0]` after a successful GetDropItems that built nothing: a null list (throws)
        let drop_id = Self::get_drop_condiction(EDropType::Copy, &copy_id.to_string(), "2");
        if drop_id > 0 {
            for _num3 in 0..num4 {
                let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
                if Self::get_drop_items(EDropType::Copy, drop_id, &mut item_infos) {
                    list.push(item_infos.first().cloned().expect("NullReferenceException: itemInfos"));
                }
            }
        }
        let num7 = Self::get_drop_condiction(EDropType::Copy, &copy_id.to_string(), "3");
        if num7 > 0 {
            for _num2 in 0..num5 {
                let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
                if Self::get_drop_items(EDropType::Copy, num7, &mut item_infos) {
                    list.push(item_infos.first().cloned().expect("NullReferenceException: itemInfos"));
                }
            }
        }
        let num8 = Self::get_drop_condiction(EDropType::Copy, &copy_id.to_string(), "4");
        if num8 > 0 {
            for _num in 0..num6 {
                let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
                if Self::get_drop_items(EDropType::Copy, num8, &mut item_infos) {
                    list.push(item_infos.first().cloned().expect("NullReferenceException: itemInfos"));
                }
            }
        }
        Self::random_sort_list(&list)
    }
    /// C#: DropInventory.cs:174 (static)
    pub fn fire_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let num = e.0;
        Self::simple_drop(EDropType::Fire, &num.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:190 (private static)
    pub fn get_all_drop_items(type_: EDropType, drop_id: i32, item_infos: &mut Vec<Rc<ItemInfo>>) -> bool {
        if drop_id != 0 {
            // try { ... } catch { log }
            let r = try_catch(|| {
                let mut count = 1;
                let list = DropMgr::find_drop_item(drop_id);
                let max_round = rnd::next_max(max_random(&list));
                let num2 = list.iter().filter(|s| s.random >= max_round).count() as i32;
                if num2 == 0 {
                    return false;
                }
                count = if count > num2 { num2 } else { count };
                // C# quirk: the unrepeat array is drawn and discarded; every item of the list drops
                let _ = Self::get_random_unrepeat_array(0, num2 - 1, count);
                for item in list.iter() {
                    let num3 = rnd::next_range(item.begin_data, item.end_data);
                    let goods = ItemMgr::find_item_template(item.item_id);
                    let info2 = create_from_template(goods, num3, 101);
                    if let Some(info2) = info2 {
                        apply_drop_item(&info2, item);
                        if DropInfoMgr::can_drop(goods.unwrap().template_id) {
                            item_infos.push(info2);
                        }
                    }
                }
                true
            });
            match r {
                Some(v) => return v,
                None => tracing::error!("Drop Error：{} dropId {}", type_.0, drop_id),
            }
        }
        false
    }
    /// C#: DropInventory.cs:240 (static)
    pub fn get_drop(copy_id: i32, user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Trminhpc, &copy_id.to_string(), &user.to_string(), info)
    }
    /// C#: DropInventory.cs:255 (private static)
    pub fn get_drop_condiction(type_: EDropType, para1: &str, para2: &str) -> i32 {
        match try_catch(|| DropMgr::find_condiction(type_, para1, para2)) {
            Some(v) => v,
            None => {
                tracing::error!("Drop Error：{}", type_.0);
                0
            }
        }
    }
    /// C#: DropInventory.cs:271 (private static)
    pub fn get_drop_items(type_: EDropType, drop_id: i32, item_infos: &mut Vec<Rc<ItemInfo>>) -> bool {
        if drop_id != 0 {
            let r = try_catch(|| {
                let mut count = 1;
                let list = DropMgr::find_drop_item(drop_id);
                let max_round = rnd::next_max(max_random(&list));
                let source: Vec<&'static DropItem> = list.iter().copied().filter(|s| s.random >= max_round).collect();
                let num2 = source.len() as i32;
                if num2 == 0 {
                    return false;
                }
                count = if count > num2 { num2 } else { count };
                let random_unrepeat_array = Self::get_random_unrepeat_array(0, num2 - 1, count);
                for &num3 in random_unrepeat_array.iter() {
                    let d = source[num3 as usize];
                    let num4 = rnd::next_range(d.begin_data, d.end_data);
                    let goods = ItemMgr::find_item_template(d.item_id);
                    let item = create_from_template(goods, num4, 101);
                    if let Some(item) = item {
                        apply_drop_item(&item, d);
                        if DropInfoMgr::can_drop(goods.unwrap().template_id) {
                            item_infos.push(item);
                        }
                    }
                }
                true
            });
            match r {
                Some(v) => return v,
                None => tracing::error!("Drop Error：{} dropId {}", type_.0, drop_id),
            }
        }
        false
    }
    /// C#: DropInventory.cs:323 (private static)
    pub fn get_drop_pets(type_: EDropType, drop_id: i32, pet_infos: &mut Vec<&'static PetTemplateInfo>) -> bool {
        if drop_id == 0 {
            return false;
        }
        let r = try_catch(|| {
            let mut drop_item_count = 1;
            let un_filt_items = DropMgr::find_drop_item(drop_id);
            let max_round = rnd::next_max(max_random(&un_filt_items));
            let filt_items: Vec<&'static DropItem> = un_filt_items.iter().copied().filter(|s| s.random >= max_round).collect();
            let max_items = filt_items.len() as i32;
            if max_items == 0 {
                return false;
            }
            drop_item_count = if drop_item_count > max_items { max_items } else { drop_item_count };
            let random_array = Self::get_random_unrepeat_array(0, max_items - 1, drop_item_count);
            for &i in random_array.iter() {
                let d = filt_items[i as usize];
                let _item_count = rnd::next_range(d.begin_data, d.end_data);
                let temp = PetMgr::find_pet_template(d.item_id);
                if let Some(temp) = temp {
                    if DropInfoMgr::can_drop(temp.template_id) {
                        pet_infos.push(temp);
                    }
                }
            }
            true
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("Drop Error：{}", type_.0);
                false
            }
        }
    }
    /// C#: DropInventory.cs:371 (static)
    pub fn get_random_unrepeat_array(min_value: i32, max_value: i32, count: i32) -> Vec<i32> {
        let mut num_array = vec![0i32; count as usize];
        let mut i = 0i32;
        while i < count {
            let num2 = rnd::next_range(min_value, max_value + 1);
            let mut num3 = 0;
            for j in 0..i {
                if num_array[j as usize] == num2 {
                    num3 += 1;
                }
            }
            if num3 == 0 {
                num_array[i as usize] = num2;
            } else {
                i -= 1;
            }
            i += 1;
        }
        num_array
    }
    /// C#: DropInventory.cs:397 (static)
    pub fn npc_drop(drop_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        if drop_id > 0 {
            let mut item_infos: Vec<Rc<ItemInfo>> = Vec::new();
            if Self::get_drop_items(EDropType::NPC, drop_id, &mut item_infos) {
                *info = item_infos;
                return true;
            }
        }
        false
    }
    /// C#: DropInventory.cs:411 (static)
    pub fn pv_e_quests_drop(npc_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::PveQuests, &npc_id.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:426 (static)
    pub fn pv_p_quests_drop(e: ERoomType, play_result: bool, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let num = e.0;
        // Convert.ToInt16(playResult).ToString()
        let p2 = if play_result { "1" } else { "0" };
        Self::simple_drop(EDropType::PvpQuests, &num.to_string(), p2, info)
    }
    /// C#: DropInventory.cs:442 (static): `list.OrderBy(key => random.Next()).ToList()` (keys drawn
    /// once per element in list order, then a stable sort)
    pub fn random_sort_list(list: &[Rc<ItemInfo>]) -> Vec<Rc<ItemInfo>> {
        let mut keyed: Vec<(i32, Rc<ItemInfo>)> = list.iter().map(|it| (rnd::next(), it.clone())).collect();
        keyed.sort_by(|a, b| a.0.cmp(&b.0));
        keyed.into_iter().map(|(_, it)| it).collect()
    }
    /// C#: DropInventory.cs:447 (static)
    pub fn retrieve_drop(user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Retrieve, &user.to_string(), "0", info)
    }
    /// C#: DropInventory.cs:462 (static)
    pub fn special_drop(mission_id: i32, box_type: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        Self::simple_drop(EDropType::Special, &mission_id.to_string(), &box_type.to_string(), info)
    }
    /// C#: DropInventory.cs:477 (static)
    pub fn fight_lab_user_drop(copy_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        let drop_id = Self::get_drop_condiction(EDropType::FightLab, &copy_id.to_string(), "1");
        if drop_id > 0 {
            // FindDropItem returning null: NullReferenceException (an empty list here loops 0 times)
            let un_filt_items = DropMgr::find_drop_item(drop_id);
            for i in 0..un_filt_items.len() {
                let d = un_filt_items[i];
                let item_count = rnd::next_range(d.begin_data, d.end_data);
                let item = create_from_template(ItemMgr::find_item_template(d.item_id), item_count, copy_id);
                if let Some(item) = item {
                    apply_drop_item(&item, d);
                    info.push(item);
                }
            }
            return true;
        }
        false
    }
}
