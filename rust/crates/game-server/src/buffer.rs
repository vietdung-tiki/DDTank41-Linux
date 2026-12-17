//! BufferList / AbstractBuffer (Game.Server/Buffer): the player's buffers.
//!
//! `PlayerData::buffers` is `m_buffers` (the started buffers). `BufState` keeps the rest of the
//! C# list state: `m_bufferInfos` / `m_bufferCInfos` (types once added: RemoveBuffer does not
//! take a type out, so a later Start of that type sends 185 but adds nothing), `m_clearList`
//! (stopped buffers, saved with IsExist false) and `m_changedBuffers` / `m_changeCount`.
//!
//! Start of each class (CreateBuffer's switch; types it does not list create nothing):
//! - 11 KickProtect, 12 OfferMultiple, 13 GPMultiple, 15 Props, 50 Agi, 51 SaveLife, 52 ReHealth,
//!   70 CaddyGoods, 71 TrainGoods, 72 LevelTry, 73 CardGet: a buffer of the same class gets
//!   ValidDate += the new ValidDate;
//! - 101-112 Consortion*: same Value: ValidDate += and TemplateID; another Value: ValidDate,
//!   Value, TemplateID and Data replaced;
//! - 400-406 WorldBoss*: ValidDate replaced;
//! - otherwise AbstractBuffer.Start: IsExist = true, added to the list.
//!
//! GamePlayer.FightBuffs is modelled only where it changes saved state: `BufState::fight` holds the
//! world boss money buffers (402 WorldBossHP_MoneyBuff, 403 WorldBossAttrack_MoneyBuff) whose own
//! BufferInfo is in FightBuffs (added by their first Start; removed by Stop and
//! ClearFightBuffOneMatch). A later Start of the type adds its Value to that same object and bumps
//! its ValidCount (below 20), so the saved buffer changes too.
//!
//! Not modelled: the rest of GamePlayer.FightBuffs (the fight reads the buffers directly), GPAddPlus /
//! OfferAddPlus / CanUseProp / KickProtect flags (derived from `buffers` where used), the 185
//! sent to the current room.

use chrono::{Duration, NaiveDateTime};
use ddt_core::packet::Packet;
use ddt_core::DbName;

use crate::client::ClientHandle;
use crate::player::{Buffer, PlayerData};
use crate::world::World;

#[derive(Debug, Default)]
pub struct BufState {
    types: Vec<i32>,
    ctypes: Vec<i32>,
    clear: Vec<Buffer>,
    changed: Vec<Buffer>,
    changes: i32,
    /// The 402 / 403 buffers whose BufferInfo is in GamePlayer.FightBuffs.
    fight: Vec<i32>,
}

/// BufferList.CreateBuffer: whether the type has a buffer class.
pub fn has_class(t: i32) -> bool {
    matches!(t, 11 | 12 | 13 | 15 | 50 | 51 | 52 | 70 | 71 | 72 | 73 | 101..=112 | 400..=406)
}

/// BufferList.IsConsortiaBuff.
pub fn is_consortia_buff(t: i32) -> bool {
    t > 100 && t < 115
}

/// BufferList.IsConsortiaBuff1 (consortia buffers that are not saved per user).
pub fn is_consortia_buff1(t: i32) -> bool {
    matches!(t, 102 | 104 | 105 | 107 | 109 | 110)
}

/// AbstractBuffer.Check.
pub fn check(b: &Buffer, now: NaiveDateTime) -> bool {
    b.begin_date + Duration::minutes(b.valid_date as i64) >= now
}

/// BufferList.CreateBufferMinutes(template, minutes).
pub fn create_minutes(world: &World, template_id: i32, minutes: i32) -> Buffer {
    Buffer {
        type_: world.tmpl_i32(template_id, "Property1"),
        is_exist: true,
        begin_date: crate::world::now(),
        valid_date: minutes,
        value: world.tmpl_i32(template_id, "Property2"),
        valid_count: 1,
        template_id,
        data: String::new(),
    }
}

/// The buffer's Start (see the module doc). Types without a class are ignored, as CreateBuffer
/// returns null for them.
pub fn start(world: &World, c: &ClientHandle, d: &mut PlayerData, mut b: Buffer) {
    let t = b.type_;
    if !has_class(t) {
        return;
    }
    if let Some(e) = d.buffers.iter_mut().find(|e| e.type_ == t) {
        match t {
            101..=112 => {
                if e.value != b.value {
                    e.valid_date = b.valid_date;
                    e.value = b.value;
                    e.template_id = b.template_id;
                    e.data = b.data.clone();
                } else {
                    e.valid_date += b.valid_date;
                    e.template_id = b.template_id;
                }
            }
            400..=406 => e.valid_date = b.valid_date,
            _ => e.valid_date += b.valid_date,
        }
        let e = e.clone();
        changed(world, c, d, e);
        // WorldBoss*_MoneyBuffBuffer.Start: the FightBuffs entry of the type (the buffer's own
        // BufferInfo, after the 185 went out) stacks the new Value
        if (t == 402 || t == 403) && d.buf.fight.contains(&t) {
            if let Some(e) = d.buffers.iter_mut().find(|e| e.type_ == t) {
                if e.valid_count < 20 {
                    e.value += b.value;
                    e.valid_count += 1;
                }
            }
        }
        return;
    }
    // AbstractBuffer.Start + BufferList.AddBuffer
    b.is_exist = true;
    if (t == 402 || t == 403) && !d.buf.fight.contains(&t) {
        d.buf.fight.push(t);
    }
    if !d.buf.types.contains(&t) && !d.buf.ctypes.contains(&t) {
        d.buffers.push(b.clone());
        if is_consortia_buff(t) {
            d.buf.ctypes.push(t);
        } else {
            d.buf.types.push(t);
        }
    }
    changed(world, c, d, b);
}

/// AbstractBuffer.Stop + BufferList.RemoveBuffer.
pub fn stop(world: &World, c: &ClientHandle, d: &mut PlayerData, t: i32) {
    let Some(i) = d.buffers.iter().position(|e| e.type_ == t) else { return };
    let mut b = d.buffers.remove(i);
    d.buf.fight.retain(|x| *x != t);
    b.is_exist = false;
    d.buf.clear.push(b.clone());
    changed(world, c, d, b);
}

/// BufferList.Update: stops the buffers past their time (the server's buffer scan and the end
/// of LoadFromDatabase).
pub fn update(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let now = crate::world::now();
    let expired: Vec<i32> = d.buffers.iter().filter(|b| !check(b, now)).map(|b| b.type_).collect();
    for t in expired {
        stop(world, c, d, t);
    }
}

/// BufferList.OnBuffersChanged.
fn changed(world: &World, c: &ClientHandle, d: &mut PlayerData, b: Buffer) {
    match d.buf.changed.iter_mut().find(|e| e.type_ == b.type_) {
        Some(e) => *e = b,
        None => d.buf.changed.push(b),
    }
    if d.buf.changes <= 0 {
        update_changed(world, c, d);
    }
}

/// BufferList.UpdateChangedBuffers: SendUpdateBuffer (185) with the changed buffers, then
/// SendUpdateConsotiaBuffer (129/26) with the guild's buffers.
fn update_changed(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let list = std::mem::take(&mut d.buf.changed);
    let id = d.id();
    let mut p = Packet::with_client(185, id);
    p.write_int(list.len() as i32);
    for b in &list {
        write_buffer(&mut p, b);
    }
    c.send(&mut p);
    let in_guild = d.row.i32("ConsortiaID") != 0;
    let mut p = Packet::with_client(129, id);
    p.write_byte(26);
    p.write_int(world.tables.consortia_buff_temp.len() as i32);
    for &tid in &world.tables.consortia_buff_temp {
        let key = tid.to_string();
        match d.buffers.iter().find(|b| in_guild && is_consortia_buff(b.type_) && b.data == key) {
            Some(b) => {
                p.write_int(tid);
                p.write_bool(true);
                p.write_datetime(&b.begin_date);
                p.write_int(b.valid_date / 24 / 60);
            }
            None => {
                p.write_int(tid);
                p.write_bool(false);
                p.write_datetime(&crate::world::now());
                p.write_int(0);
            }
        }
    }
    c.send(&mut p);
}

/// One buffer as SendUpdateBuffer / SendBufferList write it.
pub fn write_buffer(p: &mut Packet, b: &Buffer) {
    p.write_int(b.type_);
    p.write_bool(b.is_exist);
    p.write_datetime(&b.begin_date);
    // AbstractBuffer.IsPayBuff: types 50-52, 70-73
    let pay = (50..=52).contains(&b.type_) || (70..=73).contains(&b.type_);
    p.write_int(if pay { b.valid_date / 60 / 24 } else { b.valid_date });
    p.write_int(b.value);
    p.write_int(b.valid_count);
    p.write_int(b.template_id);
}

fn from_row(r: &ddt_core::R) -> Buffer {
    Buffer {
        type_: r.i32("Type"),
        is_exist: r.bool("IsExist"),
        begin_date: r.dt("BeginDate"),
        valid_date: r.i32("ValidDate"),
        value: r.i32("Value"),
        valid_count: r.i32("ValidCount"),
        template_id: r.i32("TemplateID"),
        data: r.str("Data"),
    }
}

/// BufferList.LoadFromDatabase: the user's buffers (SP_User_Buff_All, not the IsConsortiaBuff1
/// types) and the guild's (SP_User_Consortia_Buff_All) are started inside Begin/CommitChanges
/// (one 185 + 129/26 when any started), then Update stops the expired ones.
pub async fn load(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let id = d.id();
    let user = crate::player::rows(world, DbName::Player, "SP_User_Buff_All", &[("@UserID", id.into())]).await;
    let guild = crate::player::rows(world, DbName::Player, "SP_User_Consortia_Buff_All", &[("@ConsortiaID", d.row.i32("ConsortiaID").into())]).await;
    d.buf.changes += 1;
    for r in &user {
        let b = from_row(r);
        if !is_consortia_buff1(b.type_) && !d.buf.types.contains(&b.type_) {
            start(world, c, d, b);
        }
    }
    for r in &guild {
        // BufferList.CreateConsortiaBuffer
        let b = Buffer {
            type_: r.i32("Type"),
            is_exist: true,
            begin_date: r.dt("BeginDate"),
            valid_date: r.i32("ValidDate"),
            value: r.i32("Value"),
            valid_count: 1,
            template_id: 0,
            data: r.i32("BufferID").to_string(),
        };
        if !d.buf.ctypes.contains(&b.type_) {
            start(world, c, d, b);
        }
    }
    d.buf.changes -= 1;
    if d.buf.changes <= 0 && !d.buf.changed.is_empty() {
        update_changed(world, c, d);
    }
    update(world, c, d);
    clear_fight_buff_one_match(d);
}

/// GamePlayer.ClearFightBuffOneMatch: the world boss buffers (400-406) leave FightBuffs.
pub fn clear_fight_buff_one_match(d: &mut PlayerData) {
    d.buf.fight.retain(|t| !(400..=406).contains(t));
}

/// BufferList.SaveToDatabase: SaveBuffer (SP_User_Buff_Add) for each buffer but the
/// IsConsortiaBuff1 types, then for each stopped one.
pub async fn save(world: &World, d: &mut PlayerData) {
    let id = d.id();
    let clear = std::mem::take(&mut d.buf.clear);
    for b in d.buffers.iter().filter(|b| !is_consortia_buff1(b.type_)).chain(clear.iter()) {
        crate::save::call(
            world,
            "SP_User_Buff_Add",
            &[
                ("@UserID", id.into()),
                ("@Type", b.type_.into()),
                ("@BeginDate", b.begin_date.into()),
                ("@Data", b.data.clone().into()),
                ("@IsExist", b.is_exist.into()),
                ("@ValidDate", b.valid_date.into()),
                ("@ValidCount", b.valid_count.into()),
                ("@Value", b.value.into()),
                ("@TemplateID", b.template_id.into()),
            ],
        )
        .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consortia_kinds() {
        assert!(is_consortia_buff(101) && is_consortia_buff(114) && !is_consortia_buff(115));
        assert!(is_consortia_buff1(102) && !is_consortia_buff1(101));
        assert!(has_class(13) && !has_class(14) && has_class(406));
    }
}
