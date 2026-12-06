//! C#: Bussiness/Managers/ShopMgr.cs (only what the battle code calls).

use crate::prelude::*;

/// C#: Bussiness/Managers/ShopMgr.cs:11
pub struct ShopMgr;

impl ShopMgr {
    /// C#: Bussiness/Managers/ShopMgr.cs:200 `FindSpecialItemInfo(ItemInfo info, ref gold, ref money, ...)`
    pub fn find_special_item_info(info: &Rc<ItemInfo>, gold: &mut i32, money: &mut i32, gift_token: &mut i32, medal: &mut i32, honor: &mut i32, hard_currency: &mut i32, token: &mut i32, dragon_token: &mut i32, magic_stone_point: &mut i32) {
        // `info = null` in each case only clears the local parameter
        let count = info.count.get();
        match info.template_id() {
            -1400 => *magic_stone_point += count,
            -1200 => *dragon_token += count,
            -1100 => *gift_token += count,
            -1000 => *token += count,
            -900 => *hard_currency += count,
            -800 => *honor += count,
            -300 => *medal += count,
            -200 => *money += count,
            -100 => *gold += count,
            _ => {}
        }
    }
}
