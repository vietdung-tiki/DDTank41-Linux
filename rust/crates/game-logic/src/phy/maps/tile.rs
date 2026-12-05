//! C#: Game.Logic/Phy/Maps/Tile.cs (1-bit collision bitmap).
//!
//! A map layer is an owned `Tile` inside `Map` (dug in place: `&mut self`). Bomb shapes and map
//! templates loaded by the managers are `&'static Tile` and are cloned when a map is created.

use crate::prelude::*;

/// C#: Phy/Maps/Tile.cs:10
#[derive(Clone, Debug, Default)]
pub struct Tile {
    /// C#: 12 _data
    pub data: Vec<u8>,
    /// C#: 14 _width
    pub width: i32,
    /// C#: 16 _height
    pub height: i32,
    /// C#: 18 _rect
    pub rect: Rectangle,
    /// C#: 44 _bw (= 0)
    pub bw: i32,
    /// C#: 46 _bh (= 0)
    pub bh: i32,
    /// C#: 48 _digable
    pub digable: bool,
}

impl Tile {
    /// C#: Phy/Maps/Tile.cs:50 `Tile(byte[] data, int width, int height, bool digable)`
    pub fn new(data: Vec<u8>, width: i32, height: i32, digable: bool) -> Tile {
        Tile { data, width, height, rect: Rectangle::new(0, 0, width, height), bw: width / 8 + 1, bh: height, digable }
    }
    /// C#: Phy/Maps/Tile.cs:66 `Tile(string file, bool digable)` (file = int32 width, int32 height, bw*bh bytes)
    pub fn from_file(file: &str, digable: bool) -> std::io::Result<Tile> {
        todo!("C#: Phy/Maps/Tile.cs:66")
    }
    /// C#: Phy/Maps/Tile.cs:21 property `Bound`
    pub fn bound(&self) -> Rectangle {
        self.rect
    }
    /// C#: Phy/Maps/Tile.cs:29 property `Data`
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    /// C#: Phy/Maps/Tile.cs:34 property `Width`
    pub fn width(&self) -> i32 {
        self.width
    }
    /// C#: Phy/Maps/Tile.cs:39 property `Height`
    pub fn height(&self) -> i32 {
        self.height
    }
    /// C#: Phy/Maps/Tile.cs:85 (`surface`/`border` may be null in C#)
    pub fn dig(&mut self, cx: i32, cy: i32, surface: Option<&Tile>, border: Option<&Tile>) {
        todo!("C#: Phy/Maps/Tile.cs:85")
    }
    /// C#: Phy/Maps/Tile.cs:104 (protected)
    pub fn add(&mut self, x: i32, y: i32, tile: &Tile) {
        todo!("C#: Phy/Maps/Tile.cs:104")
    }
    /// C#: Phy/Maps/Tile.cs:158 (protected)
    pub fn remove(&mut self, x: i32, y: i32, tile: &Tile) {
        todo!("C#: Phy/Maps/Tile.cs:158")
    }
    /// C#: Phy/Maps/Tile.cs:266
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        todo!("C#: Phy/Maps/Tile.cs:266")
    }
    /// C#: Phy/Maps/Tile.cs:280
    pub fn is_y_line_emtpy(&self, x: i32, y: i32, h: i32) -> bool {
        todo!("C#: Phy/Maps/Tile.cs:280")
    }
    /// C#: Phy/Maps/Tile.cs:299
    pub fn is_rectangle_empty_quick(&self, rect: Rectangle) -> bool {
        todo!("C#: Phy/Maps/Tile.cs:299")
    }
    /// C#: Phy/Maps/Tile.cs:306
    pub fn find_not_empty_point(&self, x: i32, y: i32, h: i32) -> Point {
        todo!("C#: Phy/Maps/Tile.cs:306")
    }
    // C#: Phy/Maps/Tile.cs:325 `Clone()` = the derived `Clone` (copies data, width, height, digable;
    // bw/bh/rect are recomputed by the C# ctor to the same values).
}
