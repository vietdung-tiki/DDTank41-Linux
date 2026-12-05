//! Game.Base packets: GSPacketIn (PacketIn's readers and writers) and the TCP stream framing of
//! StreamProcessor.ReceiveBytes, without the client encryption (server-to-server links are plain).
//!
//! Layout: a 20-byte header, then the body. Header (big-endian): 29099, length (header included),
//! checksum, code, client id, parameter 1, parameter 2. Integers are big-endian, floats and doubles
//! little-endian (BitConverter), strings a length-prefixed UTF-8 run ending with a NUL.

use anyhow::{anyhow, bail, Result};
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

pub const HEADER: u16 = 29099;
pub const HDR_SIZE: usize = 20;
/// Largest packet StreamProcessor accepts.
pub const MAX_SIZE: usize = 8192;

#[derive(Clone, Debug)]
pub struct Packet {
    buf: Vec<u8>,
    length: usize,
    offset: usize,
    pub code: i16,
    pub client_id: i32,
    pub param1: i32,
    pub param2: i32,
}

impl Packet {
    /// new GSPacketIn(code) / new GSPacketIn(code, clientId).
    pub fn new(code: i16) -> Self {
        Self::with_client(code, 0)
    }

    pub fn with_client(code: i16, client_id: i32) -> Self {
        Packet { buf: vec![0; HDR_SIZE], length: HDR_SIZE, offset: HDR_SIZE, code, client_id, param1: 0, param2: 0 }
    }

    /// A received packet (header included); ReadHeader leaves the offset after the header.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < HDR_SIZE {
            bail!("packet shorter than its header");
        }
        let mut p = Packet { buf: data.to_vec(), length: data.len(), offset: 0, code: 0, client_id: 0, param1: 0, param2: 0 };
        p.read_short()?;
        let len = p.read_short()? as u16 as usize;
        p.read_short()?;
        p.code = p.read_short()?;
        p.client_id = p.read_int()?;
        p.param1 = p.read_int()?;
        p.param2 = p.read_int()?;
        p.length = len.clamp(HDR_SIZE, data.len());
        Ok(p)
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn is_empty(&self) -> bool {
        self.length <= HDR_SIZE
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn set_offset(&mut self, offset: usize) {
        self.offset = offset;
    }

    pub fn data_left(&self) -> usize {
        self.length.saturating_sub(self.offset)
    }

    /// GSPacketIn.checkSum: 119 plus every byte after the checksum field, in a short, & 0x7F7F.
    fn checksum(&self) -> u16 {
        let mut sum: u16 = 119;
        for b in &self.buf[6..self.length] {
            sum = sum.wrapping_add(*b as u16);
        }
        sum & 0x7F7F
    }

    /// WriteHeader, then the bytes SendTCP puts on the wire.
    pub fn to_bytes(&mut self) -> Vec<u8> {
        let len = self.length as u16;
        self.buf[0..2].copy_from_slice(&HEADER.to_be_bytes());
        self.buf[2..4].copy_from_slice(&len.to_be_bytes());
        self.buf[6..8].copy_from_slice(&self.code.to_be_bytes());
        self.buf[8..12].copy_from_slice(&self.client_id.to_be_bytes());
        self.buf[12..16].copy_from_slice(&self.param1.to_be_bytes());
        self.buf[16..20].copy_from_slice(&self.param2.to_be_bytes());
        let sum = self.checksum();
        self.buf[4..6].copy_from_slice(&sum.to_be_bytes());
        self.buf[..self.length].to_vec()
    }

    // ---- readers (PacketIn) ----

    fn take(&mut self, n: usize) -> Result<&[u8]> {
        // PacketIn reads past Length into the 8 KB buffer (zeros); past the buffer it throws.
        let end = self.offset + n;
        if end > self.buf.len() {
            if end > MAX_SIZE {
                bail!("read past the end of the packet");
            }
            self.buf.resize(end, 0);
        }
        let s = &self.buf[self.offset..end];
        self.offset = end;
        Ok(s)
    }

    pub fn read_byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn read_bool(&mut self) -> Result<bool> {
        Ok(self.read_byte()? != 0)
    }

    pub fn read_short(&mut self) -> Result<i16> {
        let b = self.take(2)?;
        Ok(i16::from_be_bytes([b[0], b[1]]))
    }

    pub fn read_int(&mut self) -> Result<i32> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_uint(&mut self) -> Result<u32> {
        Ok(self.read_int()? as u32)
    }

    /// ReadLong: sign of the high int times (|high * 2^32| + low), computed in doubles.
    pub fn read_long(&mut self) -> Result<i64> {
        let high = self.read_int()?;
        let low = self.read_uint()? as f64;
        let sign = if high < 0 { -1.0 } else { 1.0 };
        Ok((sign * ((high as f64 * 4294967296.0).abs() + low)) as i64)
    }

    pub fn read_float(&mut self) -> Result<f32> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_double(&mut self) -> Result<f64> {
        let b = self.take(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        Ok(f64::from_le_bytes(a))
    }

    /// ReadString: a short byte count, UTF-8, NULs removed.
    pub fn read_string(&mut self) -> Result<String> {
        let n = self.read_short()?;
        if n < 0 {
            bail!("negative string length");
        }
        let b = self.take(n as usize)?;
        Ok(String::from_utf8_lossy(b).replace('\0', ""))
    }

    /// ReadBytes(): the rest of the packet.
    pub fn read_rest(&mut self) -> Vec<u8> {
        let start = self.offset.min(self.length);
        self.offset = self.length;
        self.buf[start..self.length].to_vec()
    }

    pub fn read_bytes(&mut self, n: usize) -> Result<Vec<u8>> {
        Ok(self.take(n)?.to_vec())
    }

    /// ReadDateTime: year (short), month, day, hour, minute, second. new DateTime throws when invalid.
    pub fn read_datetime(&mut self) -> Result<NaiveDateTime> {
        let y = self.read_short()? as i32;
        let (mo, d, h, mi, s) = (self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?, self.read_byte()?);
        NaiveDate::from_ymd_opt(y, mo as u32, d as u32)
            .and_then(|date| date.and_hms_opt(h as u32, mi as u32, s as u32))
            .ok_or_else(|| anyhow!("invalid date {y}-{mo}-{d} {h}:{mi}:{s}"))
    }

    // ---- writers ----

    pub fn write(&mut self, src: &[u8]) {
        let end = self.offset + src.len();
        if end > self.buf.len() {
            self.buf.resize(end, 0);
        }
        self.buf[self.offset..end].copy_from_slice(src);
        self.offset = end;
        self.length = self.length.max(end);
    }

    pub fn write_byte(&mut self, v: u8) {
        self.write(&[v]);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.write_byte(v as u8);
    }

    pub fn write_short(&mut self, v: i16) {
        self.write(&v.to_be_bytes());
    }

    pub fn write_int(&mut self, v: i32) {
        self.write(&v.to_be_bytes());
    }

    /// WriteLong: the high int is only bit 32 of the value (the C# parses Convert.ToString(val, 2)
    /// and stops after one digit), the low int is (int)val.
    pub fn write_long(&mut self, v: i64) {
        let high = if (v as u64) >> 32 != 0 { ((v as u64 >> 32) & 1) as i32 } else { 0 };
        self.write_int(high);
        self.write_int(v as i32);
    }

    pub fn write_float(&mut self, v: f32) {
        self.write(&v.to_le_bytes());
    }

    pub fn write_double(&mut self, v: f64) {
        self.write(&v.to_le_bytes());
    }

    /// WriteString: byte count + 1, the UTF-8 bytes, a NUL. Null or empty: 1, NUL.
    pub fn write_string(&mut self, s: &str) {
        let b = s.as_bytes();
        self.write_short((b.len() + 1) as i16);
        self.write(b);
        self.write_byte(0);
    }

    pub fn write_datetime(&mut self, d: &NaiveDateTime) {
        self.write_short(d.year() as i16);
        self.write_byte(d.month() as u8);
        self.write_byte(d.day() as u8);
        self.write_byte(d.hour() as u8);
        self.write_byte(d.minute() as u8);
        self.write_byte(d.second() as u8);
    }
}

/// Bad length field: StreamProcessor drops the buffer (and disconnects a Strict client).
#[derive(Debug)]
pub struct BadPacket;

/// StreamProcessor.ReceiveBytes for an unencrypted connection: finds the 29099 marker, waits for
/// the whole packet, hands it over.
#[derive(Default)]
pub struct Framer {
    buf: Vec<u8>,
}

impl Framer {
    pub fn push(&mut self, data: &[u8]) -> Result<Vec<Packet>, BadPacket> {
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        if self.buf.len() < HDR_SIZE {
            return Ok(out);
        }
        let mut cur = 0;
        loop {
            let len = self.buf.len();
            let mut size = 0usize;
            let mut found = false;
            while cur + 4 < len {
                if u16::from_be_bytes([self.buf[cur], self.buf[cur + 1]]) == HEADER {
                    size = u16::from_be_bytes([self.buf[cur + 2], self.buf[cur + 3]]) as usize;
                    found = true;
                    break;
                }
                cur += 1;
            }
            if found && (size < HDR_SIZE || size > MAX_SIZE) {
                self.buf.clear();
                return Err(BadPacket);
            }
            if found && len - cur >= size {
                if let Ok(p) = Packet::parse(&self.buf[cur..cur + size]) {
                    out.push(p);
                }
                cur += size;
                if cur + 1 < len {
                    continue;
                }
            }
            break;
        }
        self.buf.drain(..cur.min(self.buf.len()));
        if self.buf.len() > MAX_SIZE {
            // BaseClient: "disconnected because of buffer overflow".
            self.buf.clear();
            return Err(BadPacket);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut p = Packet::with_client(3, 7);
        p.write_int(42);
        p.write_bool(true);
        p.write_string("Gà");
        p.write_string("");
        p.write_long(5_000_000_000);
        let bytes = p.to_bytes();
        assert_eq!(&bytes[0..2], &[0x71, 0xAB]);
        assert_eq!(u16::from_be_bytes([bytes[2], bytes[3]]) as usize, bytes.len());
        let mut f = Framer::default();
        let mut got = f.push(&bytes[..10]).unwrap();
        assert!(got.is_empty());
        got = f.push(&bytes[10..]).unwrap();
        let mut q = got.remove(0);
        assert_eq!((q.code, q.client_id), (3, 7));
        assert_eq!(q.read_int().unwrap(), 42);
        assert!(q.read_bool().unwrap());
        assert_eq!(q.read_string().unwrap(), "Gà");
        assert_eq!(q.read_string().unwrap(), "");
        // bit 32 only: 5e9 = 0x1_2A05_F200 -> high 1, low 0x2A05F200
        assert_eq!(q.read_long().unwrap(), 4294967296 + 0x2A05F200);
    }

    #[test]
    fn checksum_matches_csharp() {
        // new GSPacketIn(12); WriteInt(3): 119 + 12 + 3 = 134 = 0x86, & 0x7F7F = 6
        let mut p = Packet::new(12);
        p.write_int(3);
        let b = p.to_bytes();
        assert_eq!(u16::from_be_bytes([b[4], b[5]]), 6);
    }

    #[test]
    fn two_packets_and_garbage() {
        let a = Packet::new(1).to_bytes();
        let b = Packet::new(2).to_bytes();
        let mut data = vec![1, 2, 3];
        data.extend(&a);
        data.extend(&b);
        let got = Framer::default().push(&data).unwrap();
        assert_eq!(got.iter().map(|p| p.code).collect::<Vec<_>>(), vec![1, 2]);
    }
}
