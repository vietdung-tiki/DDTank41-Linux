//! C#: SqlDataProvider/Data/CardInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/CardInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct CardInfo {
    /// C#: 5 ID
    pub id: i32,
    /// C#: 7 SuitID
    pub suit_id: i32,
    /// C#: 9 Name
    pub name: String,
    /// C#: 11 Description
    pub description: String,
}
