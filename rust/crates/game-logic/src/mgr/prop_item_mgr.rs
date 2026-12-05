//! C#: Game.Logic/PropItemMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: PropItemMgr.cs:14 `_allProp`
pub static PROP_ITEM_MGR: MgrCell<NetDict<i32, &'static ItemTemplateInfo>> = MgrCell::new();

/// C#: PropItemMgr.cs:12
pub struct PropItemMgr;

impl PropItemMgr {
    /// C#: PropItemMgr.cs:20 `static int[] PropBag` (never reassigned by the battle code)
    pub const PROP_BAG: [i32; 22] = [
        10001, 10002, 10003, 10004, 10005, 10006, 10007, 10008, 10009, 10010, 10011, 10012, 10013, 10014, 10015, 10016,
        10017, 10018, 10019, 10020, 10021, 10022,
    ];
    /// C#: PropItemMgr.cs:46 `static int[] PropFightBag`
    pub const PROP_FIGHT_BAG: [i32; 22] = [
        10001, 10002, 10003, 10004, 10005, 10006, 10007, 10008, 10009, 10010, 10011, 10012, 10013, 10014, 10015, 10016,
        10017, 10018, 10019, 10020, 10021, 10022,
    ];
    /// C#: PropItemMgr.cs:74
    pub fn find_all_prop(id: i32) -> Option<&'static ItemTemplateInfo> {
        todo!("C#: PropItemMgr.cs:74")
    }
    /// C#: PropItemMgr.cs:94
    pub fn find_fighting_prop(id: i32) -> Option<&'static ItemTemplateInfo> {
        todo!("C#: PropItemMgr.cs:94")
    }
    /// C#: PropItemMgr.cs:118
    pub fn init() -> bool {
        todo!("C#: PropItemMgr.cs:118")
    }
    /// C#: PropItemMgr.cs:136 (private)
    pub fn load_props(all_prop: &mut NetDict<i32, &'static ItemTemplateInfo>) -> bool {
        todo!("C#: PropItemMgr.cs:136")
    }
    /// C#: PropItemMgr.cs:150
    pub fn reload() -> bool {
        todo!("C#: PropItemMgr.cs:150")
    }
}
