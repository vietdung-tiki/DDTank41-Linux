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
        let max_value = 1;
        let mut width = 18;
        if WindMgr::is_small(wind) {
            width = 10;
        }
        // C#: rand.Next(7) (result unused), rand.Next(font.Length), ThreadSafeRandom.NextStatic(-1, 1):
        // the same draws in the same order. The picture itself is drawn by our own renderer (the
        // C# one uses SkiaSharp; the replay comparison ignores these bytes).
        let _ = rnd::next_max(7);
        let _index = rnd::next_max(WindMgr::FONT.len() as i32);
        let mut point = Point::new(8, 12);
        if WindMgr::is_small(wind) {
            point = Point::new(4, 16);
        }
        let _angle = rnd::next_range(-max_value, max_value) as f32;
        vane_png(width, 32, point, wind)
    }
    /// C#: WindMgr.cs:119
    pub fn find_wind(id: i32) -> Option<&'static WindInfo> {
        // C#: m_lock.AcquireReaderLock: NullReferenceException before Init (outside the try).
        let w = WIND_MGR.get();
        if w.contains_key(&id) {
            return Some(*w.get(&id).unwrap());
        }
        None
    }
    /// C#: WindMgr.cs:139
    pub fn get_wind() -> Vec<&'static WindInfo> {
        let w = WIND_MGR.get();
        // C#: `_winds[i]` for i < Count (KeyNotFound is swallowed and gives null); an empty
        // result is null in C#, an empty Vec here.
        let mut list: Vec<&'static WindInfo> = Vec::new();
        for i in 0..w.len() as i32 {
            match w.get(&i) {
                Some(v) => list.push(*v),
                None => return Vec::new(),
            }
        }
        list
    }
    /// C#: WindMgr.cs:164 `GetWindID`
    pub fn get_wind_id(wind: i32, pos: i32) -> u8 {
        if wind < 10 {
            match pos {
                1 => return 10,
                3 => return if wind != 0 { wind as u8 } else { 10 },
                _ => {}
            }
        }
        if wind >= 10 && wind < 20 {
            match pos {
                1 => return 1,
                3 => return if wind - 10 != 0 { (wind - 10) as u8 } else { 10 },
                _ => {}
            }
        }
        if wind >= 20 && wind < 30 {
            match pos {
                1 => return 2,
                3 => return if wind - 20 != 0 { (wind - 20) as u8 } else { 10 },
                _ => {}
            }
        }
        if wind >= 30 && wind < 40 {
            match pos {
                1 => return 3,
                3 => return if wind - 30 != 0 { (wind - 30) as u8 } else { 10 },
                _ => {}
            }
        }
        if wind >= 40 && wind < 50 {
            match pos {
                1 => return 4,
                3 => return if wind - 40 != 0 { (wind - 40) as u8 } else { 10 },
                _ => {}
            }
        }
        0
    }
    /// C#: WindMgr.cs:239
    pub fn init() -> bool {
        // C#: _winds = new Dictionary(); LoadWinds(_winds) fills it in place (even when it fails).
        let r = crate::try_catch(|| {
            let mut winds = NetDict::new();
            let ok = WindMgr::load_winds(&mut winds);
            WIND_MGR.set(winds);
            ok
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("WindInfoMgr init error");
                false
            }
        }
    }
    /// C#: WindMgr.cs:258
    pub fn is_small(wind: &str) -> bool {
        if !(wind == WindMgr::FONT_WIND[0]) {
            return wind == WindMgr::FONT_WIND[1];
        }
        true
    }
    /// C#: WindMgr.cs:267 (private)
    pub fn load_winds(winds: &mut NetDict<i32, &'static WindInfo>) -> bool {
        for &num2 in WindMgr::WIND_ID.iter() {
            let buffer = WindMgr::create_vane(WindMgr::FONT_WIND[num2 as usize]);
            if buffer.is_empty() {
                tracing::error!("Load Wind Error!");
                return false;
            }
            let info = WindInfo { wind_id: num2, wind_pic: buffer };
            if !winds.contains_key(&num2) {
                winds.try_add(num2, super::leak(info));
            }
        }
        true
    }
    /// C#: WindMgr.cs:293
    pub fn read_image_file(image_location: &str) -> Vec<u8> {
        // C#: new FileInfo(path).Length, then ReadBytes((int)length): throws if missing.
        std::fs::read(image_location).unwrap_or_else(|e| panic!("{image_location}: {e}"))
    }
    /// C#: WindMgr.cs:299
    pub fn re_load() -> bool {
        let r = crate::try_catch(|| {
            let mut winds = NetDict::new();
            if WindMgr::load_winds(&mut winds) {
                // C#: m_lock is null before Init -> NullReferenceException, caught below.
                let _ = WIND_MGR.get();
                WIND_MGR.set(winds);
                return true;
            }
            false
        });
        match r {
            Some(v) => v,
            None => {
                tracing::error!("WindMgr reload error");
                false
            }
        }
    }
}

/// 5x7 glyphs (rows top to bottom, 5 bits each, MSB = left) for the vane characters.
fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        _ => [0x00, 0x00, 0x0E, 0x0E, 0x0E, 0x00, 0x00], // '•'
    }
}

/// Our replacement for the SkiaSharp drawing: `text` in red centred on `center`, transparent
/// background, encoded as an RGBA PNG (width x height).
fn vane_png(width: i32, height: i32, center: Point, text: &str) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let mut rgba = vec![0u8; w * h * 4];
    let small = width <= 10;
    let scale: i32 = if small { 1 } else { 2 };
    let chars: Vec<char> = text.chars().collect();
    let gw = 5 * scale + scale;
    let total_w = gw * chars.len() as i32 - scale;
    let x0 = center.x - total_w / 2;
    let y0 = center.y - 7 * scale / 2;
    for (k, &c) in chars.iter().enumerate() {
        let g = glyph(c);
        for (row, bits) in g.iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) == 0 {
                    continue;
                }
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = x0 + k as i32 * gw + col * scale + dx;
                        let py = y0 + row as i32 * scale + dy;
                        if px >= 0 && px < width && py >= 0 && py < height {
                            let o = (py as usize * w + px as usize) * 4;
                            rgba[o..o + 4].copy_from_slice(&[255, 0, 0, 255]);
                        }
                    }
                }
            }
        }
    }
    let mut raw = Vec::with_capacity((w * 4 + 1) * h);
    for y in 0..h {
        raw.push(0u8);
        raw.extend_from_slice(&rgba[y * w * 4..(y + 1) * w * 4]);
    }
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    png_chunk(&mut png, b"IHDR", &ihdr);
    png_chunk(&mut png, b"IDAT", &ddt_core::zlib::compress(&raw));
    png_chunk(&mut png, b"IEND", &[]);
    png
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}
