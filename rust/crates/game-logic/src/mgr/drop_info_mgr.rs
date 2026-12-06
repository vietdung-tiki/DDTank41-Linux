//! C#: Game.Logic/DropInfoMgr.cs (complete skeleton).

use std::sync::Mutex;

use crate::prelude::*;

/// C#: DropInfoMgr.cs:11 `public static Dictionary<int, MacroDropInfo> DropInfo` (null until set by
/// the server; mutated by CanDrop under m_lock).
pub static DROP_INFO: Mutex<Option<NetDict<i32, MacroDropInfo>>> = Mutex::new(None);

/// C#: DropInfoMgr.cs:9
pub struct DropInfoMgr;

impl DropInfoMgr {
    /// C#: DropInfoMgr.cs:17
    pub fn can_drop(template_id: i32) -> bool {
        let mut guard = DROP_INFO.lock().unwrap();
        if let Some(drop_info) = guard.as_mut() {
            if drop_info.contains_key(&template_id) {
                let info = drop_info.get_mut(&template_id).unwrap();
                if info.drop_count < info.max_drop_count || info.self_drop_count >= info.drop_count {
                    info.self_drop_count += 1;
                    info.drop_count += 1;
                    return true;
                }
                return false;
            }
        }
        true
    }
}
