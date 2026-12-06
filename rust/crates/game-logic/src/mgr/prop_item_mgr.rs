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
        // try { if (_allProp.ContainsKey(id)) return _allProp[id]; } catch { } (a null _allProp is swallowed)
        let all = PROP_ITEM_MGR.try_get()?;
        if all.contains_key(&id) {
            return all.get(&id).copied();
        }
        None
    }
    /// C#: PropItemMgr.cs:94
    pub fn find_fighting_prop(id: i32) -> Option<&'static ItemTemplateInfo> {
        if !Self::PROP_BAG.contains(&id) {
            return None;
        }
        let all = PROP_ITEM_MGR.try_get()?;
        if all.contains_key(&id) {
            return all.get(&id).copied();
        }
        None
    }
    /// C#: PropItemMgr.cs:118
    pub fn init() -> bool {
        // _allProp = new Dictionary(); return LoadProps(_allProp); (a duplicate key throws inside
        // LoadProps: caught, false, and _allProp keeps the entries added before it)
        let mut all_prop = NetDict::new();
        let ok = Self::load_props(&mut all_prop);
        PROP_ITEM_MGR.set(all_prop);
        ok
    }
    /// C#: PropItemMgr.cs:136 (private)
    pub fn load_props(all_prop: &mut NetDict<i32, &'static ItemTemplateInfo>) -> bool {
        let single_category = super::bussiness::read_all(
            super::bussiness::CROSS_DB,
            "SP_Items_Category_Single",
            &[("@CategoryID", super::bussiness::P::from(10))],
            super::item_mgr::init_item_template_info,
        );
        for info in single_category {
            let id = info.template_id;
            // allProp.Add: ArgumentException on a duplicate key
            if !all_prop.try_add(id, super::leak(info)) {
                return false;
            }
        }
        true
    }
    /// C#: PropItemMgr.cs:150
    pub fn reload() -> bool {
        let mut all_prop = NetDict::new();
        if Self::load_props(&mut all_prop) {
            PROP_ITEM_MGR.set(all_prop);
            return true;
        }
        false
    }
}
