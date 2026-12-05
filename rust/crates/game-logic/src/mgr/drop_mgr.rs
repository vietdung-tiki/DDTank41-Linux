//! C#: Bussiness/Managers/DropMgr.cs (only what the battle code calls).

use crate::prelude::*;
use super::MgrCell;

pub struct DropMgrData {
    /// m_dropcondiction
    pub condictions: Vec<&'static DropCondiction>,
    /// m_dropitem: drop id -> items
    pub items: NetDict<i32, Vec<&'static DropItem>>,
}

pub static DROP_MGR: MgrCell<DropMgrData> = MgrCell::new();

/// C#: Bussiness/Managers/DropMgr.cs:12
pub struct DropMgr;

impl DropMgr {
    /// C#: Bussiness/Managers/DropMgr.cs:22
    pub fn find_condiction(type_: EDropType, para1: &str, para2: &str) -> i32 {
        todo!("C#: Bussiness/Managers/DropMgr.cs:22")
    }
    /// C#: Bussiness/Managers/DropMgr.cs:36
    pub fn find_drop_item(drop_id: i32) -> Vec<&'static DropItem> {
        todo!("C#: Bussiness/Managers/DropMgr.cs:36")
    }
    /// Loads both tables (C# `DropMgr.Init`/`ReLoad`).
    pub fn init() -> bool {
        todo!("C#: Bussiness/Managers/DropMgr.cs (Init)")
    }
}
