//! C#: Bussiness/Managers/ItemMgr.cs (only what the battle code calls).

use crate::prelude::*;
use super::MgrCell;

/// ItemMgr's template table: template id -> ItemTemplateInfo.
pub static ITEM_MGR: MgrCell<NetDict<i32, &'static ItemTemplateInfo>> = MgrCell::new();

/// C#: Bussiness/Managers/ItemMgr.cs:11
pub struct ItemMgr;

impl ItemMgr {
    /// C#: Bussiness/Managers/ItemMgr.cs:75
    pub fn find_item_template(template_id: i32) -> Option<&'static ItemTemplateInfo> {
        todo!("C#: Bussiness/Managers/ItemMgr.cs:75")
    }
    /// Loads the template table (C# `ItemMgr.Init`/`ReLoad`).
    pub fn init() -> bool {
        todo!("C#: Bussiness/Managers/ItemMgr.cs (Init)")
    }
}
