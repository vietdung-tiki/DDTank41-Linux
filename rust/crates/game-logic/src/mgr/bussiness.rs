//! The few DB calls the battle code makes directly (C# `new PlayerBussiness()` etc.).
//! The server wires them to ddt-core's `Db`; a replay harness can stub them.

use crate::prelude::*;

/// C#: PlayerBussiness.Get_Suit_Manager(userid) (Living.cs:2028, PVPGame.cs:719)
pub fn get_suit_manager(user_id: i32) -> SuitManager {
    todo!("C#: Bussiness/PlayerBussiness.cs Get_Suit_Manager")
}

/// C#: ConsortiaBussiness.ConsortiaRichAdd(consortiaId, ref riches) (PVPGame.cs:509)
pub fn consortia_rich_add(consortia_id: i32, riches: &mut i32) -> bool {
    todo!("C#: Bussiness/ConsortiaBussiness.cs ConsortiaRichAdd")
}

/// C#: `ConfigurationManager.AppSettings[key]` (PVPGame statics, "DoubleEvent").
pub fn app_setting(key: &str) -> Option<String> {
    todo!("C#: ConfigurationManager.AppSettings")
}
