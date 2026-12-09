//! C#: Bussiness/Managers/ItemMgr.cs (only what the battle code calls).

use crate::prelude::*;
use super::MgrCell;
use super::bussiness::{self, R};

/// ItemMgr's template table: template id -> ItemTemplateInfo.
pub static ITEM_MGR: MgrCell<NetDict<i32, &'static ItemTemplateInfo>> = MgrCell::new();

/// C#: Bussiness/Managers/ItemMgr.cs:11
pub struct ItemMgr;

impl ItemMgr {
    /// C#: Bussiness/Managers/ItemMgr.cs:75
    pub fn find_item_template(template_id: i32) -> Option<&'static ItemTemplateInfo> {
        if ITEM_MGR.try_get().is_none() {
            Self::init();
        }
        let items = ITEM_MGR.get();
        if items.contains_key(&template_id) {
            return items.get(&template_id).copied();
        }
        None
    }
    /// Loads the template table (C# `ItemMgr.Init`, ItemMgr.cs:144: `_items = new ...;
    /// LoadItem(_items, ...)`). The time-box awards it also loads are not used by the battle.
    pub fn init() -> bool {
        let mut items = NetDict::new();
        let ok = Self::load_item(&mut items);
        ITEM_MGR.set(items);
        ok
    }
    /// C#: Bussiness/Managers/ItemMgr.cs:190 `ReLoad` (swap only when LoadItem succeeded)
    pub fn re_load() -> bool {
        let mut items = NetDict::new();
        if Self::load_item(&mut items) {
            ITEM_MGR.set(items);
            return true;
        }
        false
    }
    /// C#: Bussiness/Managers/ItemMgr.cs:164 `LoadItem` (the item part)
    fn load_item(infos: &mut NetDict<i32, &'static ItemTemplateInfo>) -> bool {
        let all_goods = bussiness::read_all(bussiness::CROSS_DB, "SP_Items_All", &[], init_item_template_info);
        for info in all_goods {
            if !infos.contains_key(&info.template_id) {
                let id = info.template_id;
                infos.insert(id, super::leak(info));
            }
        }
        true
    }
}

/// C#: Bussiness/ProduceBussiness.cs:2403 `InitItemTemplateInfo` (the columns of the members ported)
pub fn init_item_template_info(r: &R) -> ItemTemplateInfo {
    ItemTemplateInfo {
        agility: r.i32("Agility"),
        attack: r.i32("Attack"),
        bind_type: r.i32("BindType"),
        can_compose: r.bool("CanCompose"),
        can_drop: r.bool("CanDrop"),
        can_equip: r.bool("CanEquip"),
        can_strengthen: r.bool("CanStrengthen"),
        category_id: r.i32("CategoryID"),
        colors: r.str("Colors"),
        defence: r.i32("Defence"),
        description: r.str("Description"),
        hole: r.str("Hole"),
        level: r.i32("Level"),
        luck: r.i32("Luck"),
        max_count: r.i32("MaxCount"),
        name: r.str("Name"),
        need_sex: r.i32("NeedSex"),
        pic: r.str("Pic"),
        data: r.str("Data"),
        property1: r.i32("Property1"),
        property2: r.i32("Property2"),
        property3: r.i32("Property3"),
        property4: r.i32("Property4"),
        property5: r.i32("Property5"),
        property6: r.i32("Property6"),
        property7: r.i32("Property7"),
        property8: r.i32("Property8"),
        quality: r.i32("Quality"),
        template_id: r.i32("TemplateID"),
        refinery_level: r.i32("RefineryLevel"),
        // members other packages may add keep their defaults
        ..Default::default()
    }
}
