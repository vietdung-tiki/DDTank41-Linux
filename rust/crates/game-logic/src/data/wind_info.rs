//! C#: SqlDataProvider/Data/WindInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/WindInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct WindInfo {
    /// C#: 5 WindID
    pub wind_id: i32,
    /// C#: 7 WindPic
    pub wind_pic: Vec<u8>,
}
