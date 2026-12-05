//! C#: Game.Logic/DropInventory.cs (complete skeleton). Static class: the drop tables of a fight.

use crate::prelude::*;

/// C#: DropInventory.cs:13
pub struct DropInventory;

thread_local! {
    /// C#: DropInventory.cs:19 `public static int roundDate = 0`
    pub static ROUND_DATE: Cell<i32> = const { Cell::new(0) };
}
// C#: DropInventory.cs:17 ThreadSafeRandom random: replaced by crate::rnd

impl DropInventory {
    /// C#: DropInventory.cs:21 (static)
    pub fn answer_drop(answer_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:21")
    }
    /// C#: DropInventory.cs:36 (static)
    pub fn boss_drop(mission_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:36")
    }
    /// C#: DropInventory.cs:51 (static)
    pub fn box_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:51")
    }
    /// C#: DropInventory.cs:67 (static)
    pub fn card_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:67")
    }
    /// C#: DropInventory.cs:83 (static)
    pub fn get_pet_drop(copy_id: i32, user: i32, info: &mut Vec<&'static PetTemplateInfo>) -> bool {
        todo!("C#: DropInventory.cs:83")
    }
    /// C#: DropInventory.cs:98 (static)
    pub fn copy_all_drop(copy_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:98")
    }
    /// C#: DropInventory.cs:113 (static)
    pub fn copy_drop(copy_id: i32, user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:113")
    }
    /// C#: DropInventory.cs:128 (static)
    pub fn copy_system_drop(copy_id: i32, open_count: i32) -> Vec<Rc<ItemInfo>> {
        todo!("C#: DropInventory.cs:128")
    }
    /// C#: DropInventory.cs:174 (static)
    pub fn fire_drop(e: ERoomType, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:174")
    }
    /// C#: DropInventory.cs:190 (private static)
    pub fn get_all_drop_items(type_: EDropType, drop_id: i32, item_infos: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:190")
    }
    /// C#: DropInventory.cs:240 (static)
    pub fn get_drop(copy_id: i32, user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:240")
    }
    /// C#: DropInventory.cs:255 (private static)
    pub fn get_drop_condiction(type_: EDropType, para1: &str, para2: &str) -> i32 {
        todo!("C#: DropInventory.cs:255")
    }
    /// C#: DropInventory.cs:271 (private static)
    pub fn get_drop_items(type_: EDropType, drop_id: i32, item_infos: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:271")
    }
    /// C#: DropInventory.cs:323 (private static)
    pub fn get_drop_pets(type_: EDropType, drop_id: i32, pet_infos: &mut Vec<&'static PetTemplateInfo>) -> bool {
        todo!("C#: DropInventory.cs:323")
    }
    /// C#: DropInventory.cs:371 (static)
    pub fn get_random_unrepeat_array(min_value: i32, max_value: i32, count: i32) -> Vec<i32> {
        todo!("C#: DropInventory.cs:371")
    }
    /// C#: DropInventory.cs:397 (static)
    pub fn npc_drop(drop_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:397")
    }
    /// C#: DropInventory.cs:411 (static)
    pub fn pv_e_quests_drop(npc_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:411")
    }
    /// C#: DropInventory.cs:426 (static)
    pub fn pv_p_quests_drop(e: ERoomType, play_result: bool, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:426")
    }
    /// C#: DropInventory.cs:442 (static)
    pub fn random_sort_list(list: &[Rc<ItemInfo>]) -> Vec<Rc<ItemInfo>> {
        todo!("C#: DropInventory.cs:442")
    }
    /// C#: DropInventory.cs:447 (static)
    pub fn retrieve_drop(user: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:447")
    }
    /// C#: DropInventory.cs:462 (static)
    pub fn special_drop(mission_id: i32, box_type: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:462")
    }
    /// C#: DropInventory.cs:477 (static)
    pub fn fight_lab_user_drop(copy_id: i32, info: &mut Vec<Rc<ItemInfo>>) -> bool {
        todo!("C#: DropInventory.cs:477")
    }
}
