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
        todo!("C#: DropInfoMgr.cs:17")
    }
}
