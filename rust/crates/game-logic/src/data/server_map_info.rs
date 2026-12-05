//! C#: SqlDataProvider/Data/ServerMapInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/ServerMapInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct ServerMapInfo {
    /// C#: 5 IsSpecial
    pub is_special: i32,
    /// C#: 7 OpenMap
    pub open_map: String,
    /// C#: 9 ServerID
    pub server_id: i32,
}
