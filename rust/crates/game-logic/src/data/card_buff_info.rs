//! C#: SqlDataProvider/Data/CardBuffInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/CardBuffInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct CardBuffInfo {
    /// C#: 5 ID
    pub id: i32,
    /// C#: 7 CardID
    pub card_id: i32,
    /// C#: 9 Condition
    pub condition: i32,
    /// C#: 11 PropertiesDscripID
    pub properties_dscrip_id: i32,
    /// C#: 13 Value
    pub value: String,
    /// C#: 15 Description
    pub description: String,
}
