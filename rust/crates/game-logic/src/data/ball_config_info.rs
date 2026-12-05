//! C#: SqlDataProvider/Data/BallConfigInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/BallConfigInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct BallConfigInfo {
    /// C#: 5 Common
    pub common: i32,
    /// C#: 7 CommonAddWound
    pub common_add_wound: i32,
    /// C#: 9 CommonMultiBall
    pub common_multi_ball: i32,
    /// C#: 11 Special
    pub special: i32,
    /// C#: 13 TemplateID
    pub template_id: i32,
}
