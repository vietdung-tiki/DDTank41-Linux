//! C#: SqlDataProvider/Data/DropCondiction.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/DropCondiction.cs:3
#[derive(Clone, Debug, Default)]
pub struct DropCondiction {
    /// C#: 5 CondictionType
    pub condiction_type: i32,
    /// C#: 7 DropId
    pub drop_id: i32,
    /// C#: 9 Para1
    pub para1: String,
    /// C#: 11 Para2
    pub para2: String,
}
