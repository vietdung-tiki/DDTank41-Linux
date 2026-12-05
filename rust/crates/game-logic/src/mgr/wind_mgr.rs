//! C#: Game.Logic/WindMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: WindMgr.cs:16 `_winds`
pub static WIND_MGR: MgrCell<NetDict<i32, &'static WindInfo>> = MgrCell::new();

/// C#: WindMgr.cs:14
pub struct WindMgr;

impl WindMgr {
    // C#: WindMgr.cs:18 Color[] c (vane image colours): only used to draw images (CreateVane).
    /// C#: WindMgr.cs:30 `CategoryID`
    pub const CATEGORY_ID: [i32; 9] = [1001, 1002, 1003, 1004, 1005, 1005, 1007, 1008, 1009];
    /// C#: WindMgr.cs:43 `font`
    pub const FONT: [&'static str; 1] = ["Arial"];
    /// C#: WindMgr.cs:48 `fontWind`
    pub const FONT_WIND: [&'static str; 11] = ["\u{2022}", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
    /// C#: WindMgr.cs:68 `WindID`
    pub const WIND_ID: [i32; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    /// C#: WindMgr.cs:84
    pub fn create_vane(wind: &str) -> Vec<u8> {
        todo!("C#: WindMgr.cs:84")
    }
    /// C#: WindMgr.cs:119
    pub fn find_wind(id: i32) -> Option<&'static WindInfo> {
        todo!("C#: WindMgr.cs:119")
    }
    /// C#: WindMgr.cs:139
    pub fn get_wind() -> Vec<&'static WindInfo> {
        todo!("C#: WindMgr.cs:139")
    }
    /// C#: WindMgr.cs:164 `GetWindID`
    pub fn get_wind_id(wind: i32, pos: i32) -> u8 {
        todo!("C#: WindMgr.cs:164")
    }
    /// C#: WindMgr.cs:239
    pub fn init() -> bool {
        todo!("C#: WindMgr.cs:239")
    }
    /// C#: WindMgr.cs:258
    pub fn is_small(wind: &str) -> bool {
        todo!("C#: WindMgr.cs:258")
    }
    /// C#: WindMgr.cs:267 (private)
    pub fn load_winds(winds: &mut NetDict<i32, &'static WindInfo>) -> bool {
        todo!("C#: WindMgr.cs:267")
    }
    /// C#: WindMgr.cs:293
    pub fn read_image_file(image_location: &str) -> Vec<u8> {
        todo!("C#: WindMgr.cs:293")
    }
    /// C#: WindMgr.cs:299
    pub fn re_load() -> bool {
        todo!("C#: WindMgr.cs:299")
    }
}
