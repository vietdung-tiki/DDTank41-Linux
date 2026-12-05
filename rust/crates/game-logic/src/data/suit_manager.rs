//! C#: SqlDataProvider/Data/Suit_Manager.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/Suit_Manager.cs:3
#[derive(Clone, Debug, Default)]
pub struct SuitManager {
    /// C#: 5 UserID
    pub user_id: i32,
    /// C#: 7 Kill_List
    pub kill_list: String,
}
