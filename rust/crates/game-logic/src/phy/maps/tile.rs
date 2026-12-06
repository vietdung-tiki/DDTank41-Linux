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
        use std::io::Read;
        let mut fs = std::fs::File::open(file)?;
        let mut b4 = [0u8; 4];
        fs.read_exact(&mut b4)?;
        let width = i32::from_le_bytes(b4);
        fs.read_exact(&mut b4)?;
        let height = i32::from_le_bytes(b4);
        let bw = width / 8 + 1;
        let bh = height;
        // BinaryReader.ReadBytes(n): returns fewer bytes at end of stream (no throw);
        // a negative count throws ArgumentOutOfRangeException.
        let n = bw.wrapping_mul(bh);
        if n < 0 {
            panic!("ArgumentOutOfRangeException: ReadBytes count");
        }
        let mut data = Vec::new();
        (&mut fs).take(n as u64).read_to_end(&mut data)?;
        Ok(Tile { data, width, height, rect: Rectangle::new(0, 0, width, height), bw, bh, digable })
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
        if self.digable {
            if let Some(surface) = surface {
                let mut x1 = cx - surface.width() / 2;
                let mut y1 = cy - surface.height() / 2;

                self.remove(x1, y1, surface);

                if let Some(border) = border {
                    x1 = cx - border.width() / 2;
                    y1 = cy - border.height() / 2;

                    // C# quirk: adds `surface` (not `border`); Add is an empty stub anyway.
                    self.add(x1, y1, surface);
                }
            }
        }
    }
    /// C#: Phy/Maps/Tile.cs:104 (protected)
    pub fn add(&mut self, x: i32, y: i32, tile: &Tile) {
        // C#: the body is commented out ("needs a rewrite").
        let _ = (x, y, tile);
    }
    /// C#: Phy/Maps/Tile.cs:158 (protected)
    pub fn remove(&mut self, x: i32, y: i32, tile: &Tile) {
        let add_data = &tile.data;

        let mut rect = tile.bound();

        rect.offset(x, y);
        rect.intersect(self.rect);
        if rect.width != 0 && rect.height != 0 {
            rect.offset(-x, -y);

            let cx = rect.x / 8;
            let cx2 = (rect.x + x) / 8;

            let cy = rect.y;

            let mut cw = rect.width / 8 + 1;
            let ch = rect.height;

            // IndexOutOfRangeException on a negative or too large index, like C#.
            let at = |i: i32| -> usize {
                if i < 0 {
                    panic!("IndexOutOfRangeException");
                }
                i as usize
            };

            if rect.x == 0 {
                if cw + cx2 < self.bw {
                    cw += 1;
                    cw = if cw > tile.bw { tile.bw } else { cw };
                }
                let b_offset = (rect.x + x) % 8;

                for j in 0..ch {
                    let mut l_bits: i32 = 0;
                    for i in 0..cw {
                        let self_offset = (j + y + cy) * self.bw + i + cx2;
                        let tile_offset = (j + cy) * tile.bw + i + cx;

                        let src = add_data[at(tile_offset)] as i32;

                        let r_bits = src.wrapping_shr(b_offset as u32);

                        let mut target = self.data[at(self_offset)] as i32;
                        target &= !(target & r_bits);
                        if l_bits != 0 {
                            target &= !(target & l_bits);
                        }
                        self.data[at(self_offset)] = target as u8;
                        l_bits = src.wrapping_shl((8 - b_offset) as u32);
                    }
                }
            } else {
                let b_offset = rect.x % 8;

                for j in 0..ch {
                    for i in 0..cw {
                        let self_offset = (j + y + cy) * self.bw + i + cx2;
                        let tile_offset = (j + cy) * tile.bw + i + cx;

                        let mut src = add_data[at(tile_offset)] as i32;
                        let l_bits = src.wrapping_shl(b_offset as u32);
                        let r_bits;
                        if i < cw - 1 {
                            src = add_data[at(tile_offset + 1)] as i32;
                            r_bits = src.wrapping_shr((8 - b_offset) as u32);
                        } else {
                            r_bits = 0;
                        }
                        let mut target = self.data[at(self_offset)] as i32;
                        target &= !(target & l_bits);
                        if r_bits != 0 {
                            target &= !(target & r_bits);
                        }
                        self.data[at(self_offset)] = target as u8;
                    }
                }
            }
        }
    }
    /// C#: Phy/Maps/Tile.cs:266
    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            let flag = (0x01i32 << (7 - x % 8)) as u8;

            (self.data[(y * self.bw + x / 8) as usize] & flag) == 0
        } else {
            true
        }
    }
    /// C#: Phy/Maps/Tile.cs:280
    pub fn is_y_line_emtpy(&self, x: i32, y: i32, h: i32) -> bool {
        if x >= 0 && x < self.width {
            let y = if y < 0 { 0 } else { y };
            let h = if y + h > self.height { self.height - y } else { h };

            for i in 0..h {
                if !self.is_empty(x, y + i) {
                    return false;
                }
            }
            true
        } else {
            true
        }
    }
    /// C#: Phy/Maps/Tile.cs:299
    pub fn is_rectangle_empty_quick(&self, rect: Rectangle) -> bool {
        let mut rect = rect;
        rect.intersect(self.rect);
        if self.is_empty(rect.right(), rect.bottom())
            && self.is_empty(rect.left(), rect.bottom())
            && self.is_empty(rect.right(), rect.top())
            && self.is_empty(rect.left(), rect.top())
        {
            return true;
        }
        false
    }
    /// C#: Phy/Maps/Tile.cs:306
    pub fn find_not_empty_point(&self, x: i32, y: i32, h: i32) -> Point {
        if x >= 0 && x < self.width {
            let y = if y < 0 { 0 } else { y };
            let h = if y + h > self.height { self.height - y } else { h };

            for i in 0..h {
                if !self.is_empty(x, y + i) {
                    return Point::new(x, y + i);
                }
            }
            Point::new(-1, -1)
        } else {
            Point::new(-1, -1)
        }
    }
    // C#: Phy/Maps/Tile.cs:325 `Clone()` = the derived `Clone` (copies data, width, height, digable;
    // bw/bh/rect are recomputed by the C# ctor to the same values).
}
