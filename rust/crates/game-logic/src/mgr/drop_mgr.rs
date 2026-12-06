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
        let str1 = format!(",{},", para1);
        let str2 = format!(",{},", para2);
        let data = match DROP_MGR.try_get() {
            Some(d) => d,
            None => return 0, // the static initial list is empty
        };
        for condiction in data.condictions.iter() {
            // string.IndexOf(string) is culture-sensitive in .NET; the parameters are digits and commas
            if condiction.condiction_type == type_.0 && condiction.para1.contains(&str1) && condiction.para2.contains(&str2) {
                return condiction.drop_id;
            }
        }
        0
    }
    /// C#: Bussiness/Managers/DropMgr.cs:36
    pub fn find_drop_item(drop_id: i32) -> Vec<&'static DropItem> {
        // C# returns null when absent; callers test for null: an empty list here
        match DROP_MGR.try_get() {
            Some(d) => d.items.get(&drop_id).cloned().unwrap_or_default(),
            None => Vec::new(),
        }
    }
    /// Loads both tables (C# `DropMgr.Init`/`ReLoad`).
    pub fn init() -> bool {
        // Init() = ReLoad() (DropMgr.cs:45/69)
        use super::bussiness::{self, R};
        // LoadDropConditionDb (DropMgr.cs:50) -> ProduceBussiness.GetAllDropCondictions (ProduceBussiness.cs:678)
        let list: Vec<&'static DropCondiction> = bussiness::read_all(bussiness::CROSS_DB, "SP_Drop_Condiction_All", &[], |r: &R| DropCondiction {
            drop_id: r.i32("DropID"),
            condiction_type: r.i32("CondictionType"),
            para1: r.str("Para1"),
            para2: r.str("Para2"),
        })
        .into_iter()
        .map(super::leak)
        .collect();
        // Interlocked.Exchange(ref m_dropcondiction, list): the conditions are live before the items load
        let old_items = DROP_MGR.try_get().map(|d| d.items.clone()).unwrap_or_default();
        DROP_MGR.set(DropMgrData { condictions: list.clone(), items: old_items });
        // LoadDropItemDb (DropMgr.cs:56) -> GetAllDropItems (ProduceBussiness.cs:707)
        let all_drop_items: Vec<&'static DropItem> = bussiness::read_all(bussiness::CROSS_DB, "SP_Drop_Item_All", &[], |r: &R| DropItem {
            id: r.i32("Id"),
            drop_id: r.i32("DropId"),
            item_id: r.i32("ItemId"),
            value_date: r.i32("ValueDate"),
            is_bind: r.bool("IsBind"),
            random: r.i32("Random"),
            begin_data: r.i32("BeginData"),
            end_data: r.i32("EndData"),
            is_logs: r.bool("IsLogs"),
            is_tips: r.bool("IsTips"),
        })
        .into_iter()
        .map(super::leak)
        .collect();
        let mut dictionary: NetDict<i32, Vec<&'static DropItem>> = NetDict::new();
        for info in list.iter() {
            let source: Vec<&'static DropItem> = all_drop_items.iter().copied().filter(|s| s.drop_id == info.drop_id).collect();
            // dictionary.Add: a second condition with the same DropId throws -> caught, ReLoad returns false
            if !dictionary.try_add(info.drop_id, source) {
                tracing::error!("DropMgr: duplicate DropId {}", info.drop_id);
                return false;
            }
        }
        DROP_MGR.set(DropMgrData { condictions: list, items: dictionary });
        true
    }
}
