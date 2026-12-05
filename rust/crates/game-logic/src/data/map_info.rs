//! C#: SqlDataProvider/Data/MapInfo.cs (complete).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/MapInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct MapInfo {
    /// C#: 5 BackMusic
    pub back_music: String,
    /// C#: 7 BackPic
    pub back_pic: String,
    /// C#: 9 BackroundHeight
    pub backround_height: i32,
    /// C#: 11 BackroundWidht
    pub backround_widht: i32,
    /// C#: 13 DeadHeight
    pub dead_height: i32,
    /// C#: 15 DeadPic
    pub dead_pic: String,
    /// C#: 17 DeadWidth
    pub dead_width: i32,
    /// C#: 19 Description
    pub description: String,
    /// C#: 21 DragIndex
    pub drag_index: i32,
    /// C#: 23 ForegroundHeight
    pub foreground_height: i32,
    /// C#: 25 ForegroundWidth
    pub foreground_width: i32,
    /// C#: 27 ForePic
    pub fore_pic: String,
    /// C#: 29 ID
    pub id: i32,
    /// C#: 31 Name
    pub name: String,
    /// C#: 33 Pic
    pub pic: String,
    /// C#: 35 PosX
    pub pos_x: String,
    /// C#: 37 PosX1
    pub pos_x1: String,
    /// C#: 39 Remark
    pub remark: String,
    /// C#: 41 Type
    pub type_: u8,
    /// C#: 43 Weight
    pub weight: i32,
}
