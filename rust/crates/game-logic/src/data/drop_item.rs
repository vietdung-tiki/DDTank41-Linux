//! C#: SqlDataProvider/Data/DropItem.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/DropItem.cs:3
#[derive(Clone, Debug, Default)]
pub struct DropItem {
    /// C#: 5 BeginData
    pub begin_data: i32,
    /// C#: 7 DropId
    pub drop_id: i32,
    /// C#: 9 EndData
    pub end_data: i32,
    /// C#: 11 Id
    pub id: i32,
    /// C#: 13 IsBind
    pub is_bind: bool,
    /// C#: 15 IsLogs
    pub is_logs: bool,
    /// C#: 17 IsTips
    pub is_tips: bool,
    /// C#: 19 ItemId
    pub item_id: i32,
    /// C#: 21 Random
    pub random: i32,
    /// C#: 23 ValueDate
    pub value_date: i32,
}
