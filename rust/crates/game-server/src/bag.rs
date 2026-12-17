//! Bag handlers (Game.Server/Packets/Client) and the PlayerEquipInventory / GamePlayer members they
//! use.
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 49 | UserChangeItemPlaceHandler (CHANGE_PLACE_GOODS) | all branches incl. MoveFromStore full bag -> mail; consortia capacity (ConsortiaMgr StoreLevel) and ShowCheckCode not ported (logged) |
//! | 124 | ArrangeBagHandler | full |
//! | 127 | ItemReclaimHandler (REClAIM_GOODS, sell) | full except RemoveMedal (11408) |
//!
//! The C# handlers wrap their work in bag.BeginChanges/CommitChanges: here every bag operation
//! only records its changed places, and `commit_bags` sends them at the end, in the C# commit
//! order. A bag the handler did not open (GetItemInventory's third bag) commits right away.

use std::sync::Arc;

use ddt_core::packet::Packet;

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::{commit, commit_equip, PlayerData};
use crate::world::World;
use crate::{mail, out, props, save};

pub const EQUIP: i32 = 0;
pub const STORE: i32 = 12;
pub const CONSORTIA: i32 = 11;
pub const BANK: i32 = 51;

/// eMessageType.
pub const MSG_NORMAL: i32 = 0;
pub const MSG_ERROR: i32 = 1;
pub const MSG_BIGBUGLE: i32 = 1;

pub fn tr(world: &World, id: &str, args: &[&dyn std::fmt::Display]) -> String {
    world.lang.t(id, args)
}

/// AbstractInventory.CommitChanges -> UpdateChangedPlaces of each bag, in order (a bag listed
/// twice commits once, at its last BeginChanges' commit, as the C# counter does).
pub async fn commit_bags(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, bags: &[i32]) {
    for (i, &bt) in bags.iter().enumerate() {
        if bags[i + 1..].contains(&bt) {
            continue;
        }
        commit_bag(world, client, d, bt).await;
    }
}

pub async fn commit_bag(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, bt: i32) {
    if bt == EQUIP {
        commit_equip(world, client, d).await;
    } else {
        let id = d.id();
        if let Some(b) = d.bag_mut(bt) {
            commit(client, id, b);
        }
    }
}

/// Commit of a PlayerInventory.AddItemTo outside Begin/CommitChanges: the base AddItemTo sends
/// the GRID_GOODS at once, before the override sets UserID, so the packet carries the item's
/// previous UserID (0 for a new item).
pub async fn commit_added(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, bt: i32, place: i32, old_user_id: i32) {
    let owner = d.bag(bt).map(|b| b.user_id).unwrap_or(0);
    if let Some(i) = d.bag_mut(bt).and_then(|b| b.items.get_mut(place as usize)).and_then(|x| x.as_mut()) {
        i.user_id = old_user_id;
    }
    commit_bag(world, client, d, bt).await;
    if let Some(i) = d.bag_mut(bt).and_then(|b| b.items.get_mut(place as usize)).and_then(|x| x.as_mut()) {
        i.user_id = owner;
    }
}

/// Equip.isAvatar (by TemplateID, as the C#).
pub fn is_avatar(template_id: i32) -> bool {
    matches!(template_id, 1..=6 | 13 | 15)
}

/// ItemTemplateInfo.IsRing.
fn is_ring(template_id: i32) -> bool {
    matches!(template_id, 9022 | 9122 | 9222 | 9322 | 9422 | 9522)
}

/// PlayerEquipInventory.IsEquipSlot.
pub fn is_equip_slot(slot: i32) -> bool {
    (0..31).contains(&slot)
}

/// PlayerEquipInventory.CanEquipSlotContains.
pub fn can_equip_slot_contains(slot: i32, category: i32, template_id: i32) -> bool {
    match category {
        8 | 28 => slot == 7 || slot == 8,
        9 | 29 => {
            if is_ring(template_id) {
                slot == 9 || slot == 10 || slot == 16
            } else {
                slot == 9 || slot == 10
            }
        }
        13 => slot == 11,
        14 => slot == 12,
        15 => slot == 13,
        16 => slot == 14,
        17 => slot == 15,
        27 => slot == 6,
        40 => slot == 17,
        c => c - 1 == slot,
    }
}

/// PlayerEquipInventory.FindItemEpuipSlot.
pub fn find_item_equip_slot(d: &PlayerData, category: i32) -> i32 {
    match category {
        8 | 28 => {
            if d.equip.is_empty(7) {
                7
            } else {
                8
            }
        }
        9 | 29 => {
            if d.equip.is_empty(9) {
                9
            } else {
                10
            }
        }
        13 => 11,
        14 => 12,
        15 => 13,
        16 => 14,
        27 => 6,
        17 | 31 => 15,
        40 => 17,
        70 => 18,
        64 => 20,
        c => c - 1,
    }
}

/// GamePlayer.CanEquip: template CanEquip and NeedLevel; the BIGBUGLE message when not.
fn can_equip(world: &World, client: &ClientHandle, d: &PlayerData, item: &ItemInfo) -> bool {
    let Some(t) = item.template else { return false };
    let msg = if !t.can_equip {
        Some(tr(world, "Game.Server.GameObjects.NoEquip", &[]))
    } else if d.row.i32("Grade") < world.tmpl_i32(t.template_id, "NeedLevel") {
        Some(tr(world, "Game.Server.GameObjects.CanLevel", &[]))
    } else {
        None
    };
    match msg {
        Some(m) => {
            out::send_message(client, MSG_BIGBUGLE, &m);
            false
        }
        None => true,
    }
}

/// PlayerInventory.MoveItem, with PlayerEquipInventory's override for the equip bag.
pub fn move_item(world: &World, client: &ClientHandle, d: &mut PlayerData, bt: i32, from: i32, mut to: i32, count: i32) -> bool {
    if bt != EQUIP {
        return d.bag_mut(bt).map(|b| b.move_item(from, to, count)).unwrap_or(false);
    }
    let cap = d.equip.items.len() as i32;
    if from < 0 || to < 0 || from >= cap || to >= cap {
        return false;
    }
    let Some(fi) = d.equip.get(from).cloned() else { return false };
    let fcat = fi.category();
    let ti = d.equip.get(to).cloned();
    if is_equip_slot(from) && !is_equip_slot(to) && ti.as_ref().map(|t| t.category() != fcat).unwrap_or(false) {
        let t = ti.as_ref().unwrap();
        if !can_equip_slot_contains(from, t.category(), t.template_id) {
            to = d.equip.find_first_empty_slot(31);
        }
    } else {
        if is_equip_slot(to) {
            if !can_equip_slot_contains(to, fcat, fi.template_id) {
                d.equip.update_item(from);
                return false;
            }
            if !can_equip(world, client, d, &fi) || !fi.is_valid_item() {
                d.equip.update_item(from);
                return false;
            }
            // OnNewGearEvent (quests; achievement listeners not ported)
            crate::quest::fire(world, client, d, crate::quest::Ev::NewGear { category: fcat });
        }
        if is_equip_slot(from) {
            if let Some(t) = ti.as_ref() {
                if !can_equip_slot_contains(from, t.category(), t.template_id) {
                    d.equip.update_item(to);
                    return false;
                }
                crate::quest::fire(world, client, d, crate::quest::Ev::NewGear { category: t.category() });
            }
        }
    }
    d.equip.move_item(from, to, count)
}

/// GamePlayer.isPassCheckCode with fresh counters: CheckCount 0 and CountFunction2 under the
/// lowest random threshold (40) pass; above it the C# draws Random(40, 60) (not reproduced:
/// treated as failed, see ROAD_STATUS.md).
pub fn is_pass_check_code(world: &World, d: &PlayerData) -> bool {
    if world.prop("SkipCheckCode").map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(false) {
        return true;
    }
    d.row.i32("CheckCount") == 0 && d.count_function2 < 40
}

/// Takes an item out of `from` and adds it to `to` at `place`; the item goes back (no change
/// recorded) when it does not fit. C# AddItemTo first, TakeOutItem second.
pub fn transfer(d: &mut PlayerData, from: i32, place: i32, to: i32, to_place: i32) -> bool {
    let fits = d.bag(to).map(|b| to_place >= 0 && to_place < b.capacity && b.is_empty(to_place)).unwrap_or(false);
    if !fits {
        return false;
    }
    let Some(item) = d.bag_mut(from).and_then(|b| b.take_out_at(place)) else { return false };
    d.bag_mut(to).map(|b| b.add_item_to(item, to_place)).unwrap_or(false)
}

/// StackItemToAnother in `to` for the item at `from`/`place`; on success the item leaves `from`
/// (TakeOutItem, or RemoveItem when `remove`) with IsExist = false and RemoveType 26.
pub fn stack_to_another(d: &mut PlayerData, from: i32, place: i32, to: i32, how: Removal) -> bool {
    let Some(item) = d.bag(from).and_then(|b| b.get(place)).cloned() else { return false };
    if !d.bag_mut(to).map(|b| b.stack_item_to_another(&item)).unwrap_or(false) {
        return false;
    }
    let Some(b) = d.bag_mut(from) else { return true };
    match how {
        Removal::TakeOut => {
            b.take_out_at(place);
        }
        Removal::Remove => {
            b.remove_at(place);
        }
        Removal::Typed => {
            b.remove_at_typed(place);
        }
    }
    if let Some(r) = b.removed.last_mut().filter(|r| r.uid == item.uid) {
        r.is_exist = false;
        r.remove_type = 26;
        r.remove_date = crate::world::now(); // C# RemoveType setter
    }
    true
}

#[derive(Clone, Copy)]
pub enum Removal {
    TakeOut,
    Remove,
    /// RemoveItem(item, eItemRemoveType): not saved (AbstractInventory's overload).
    Typed,
}

/// GamePlayer.GetItemInventory(template) = GetInventory(template.BagType).
pub fn item_bag_type(_world: &World, item: &ItemInfo) -> i32 {
    template_bag_type(item.category())
}

/// ItemTemplateInfo.BagType (from CategoryID).
pub fn template_bag_type(category: i32) -> i32 {
    match category {
        10 | 11 | 12 | 20 | 26 | 34 | 35 | 53 => 1,
        32 => 13,
        _ => 0,
    }
}

/// UserChangeItemPlaceHandler (49).
pub async fn change_place(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let bag_type = pkg.read_byte()? as i32;
    let place = pkg.read_int()?;
    let to_bag_type = pkg.read_byte()? as i32;
    let mut to_place = pkg.read_int()?;
    let count = pkg.read_int()?;
    let _all_move = pkg.read_bool()?;
    if d.bag(bag_type).is_none() || d.bag(to_bag_type).is_none() {
        // C#: GetInventory logs and returns null; the handler then throws on it
        tracing::error!("UserChangeItemPlace: bag {bag_type} -> {to_bag_type} not ported");
        return Ok(());
    }
    let Some(item) = d.bag(bag_type).and_then(|b| b.get(place)).cloned() else { return Ok(()) };
    if count < 0 || count > item.count {
        tracing::error!(
            "client disconnect bagType: {bag_type}, place: {place}, toBagType: {to_bag_type}, toPlace: {to_place}, count: {count}"
        );
        client.disconnect();
        return Ok(());
    }
    if to_bag_type == STORE {
        if !is_pass_check_code(world, d) {
            tracing::warn!("ShowCheckCode (captcha) not ported");
            return Ok(());
        }
        d.count_function2 += 1;
    }
    let mut save_now: Vec<i32> = Vec::new();
    let mut early: Vec<i32> = Vec::new();
    'body: {
        if to_bag_type == CONSORTIA && d.row.i32("ConsortiaID") != 0 {
            tracing::warn!("UserChangeItemPlace: consortia bag capacity (ConsortiaMgr StoreLevel) not ported");
        }
        let to_free = d.bag(to_bag_type).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
        if to_bag_type == EQUIP {
            if to_free == -1 && to_place >= 31 {
                break 'body;
            }
        } else if to_free == -1 {
            break 'body;
        }
        if to_place == -1 {
            let full;
            if bag_type == to_bag_type && to_bag_type == EQUIP {
                to_place = d.equip.find_first_empty_slot(31);
                if is_avatar(item.template_id) {
                    to_place = d.equip.find_first_empty_slot(81);
                }
                full = !move_item(world, client, d, EQUIP, place, to_place, count);
            } else if bag_type == to_bag_type {
                // C# AddItem puts the same object in a second slot, then TakeOutItem clears the
                // first slot holding it: same-bag auto placement is not ported
                tracing::warn!("UserChangeItemPlace: same-bag (bag {bag_type}) toPlace -1 not ported");
                full = false;
            } else if stack_to_another(d, bag_type, place, to_bag_type, Removal::TakeOut) {
                full = false;
            } else {
                let p = d.bag(to_bag_type).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
                full = !transfer(d, bag_type, place, to_bag_type, p);
            }
            if full {
                out::send_message(client, MSG_ERROR, &tr(world, "UserChangeItemPlaceHandler.full", &[]));
                break 'body;
            }
        } else if bag_type == to_bag_type {
            let begin = d.bag(bag_type).map(|b| b.begin_slot).unwrap_or(0);
            if to_bag_type == EQUIP && to_place < begin {
                if let Some(i) = d.equip.get_mut(place) {
                    i.is_binds = true;
                    i.dirty = true;
                }
            }
            let occupied = d.bag(bag_type).map(|b| !b.is_empty(to_place)).unwrap_or(false);
            if occupied && to_place >= begin {
                to_place = d.bag(bag_type).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
                if is_avatar(item.template_id) {
                    to_place = d.bag(bag_type).map(|b| b.find_first_empty_slot(81)).unwrap_or(-1);
                }
            }
            move_item(world, client, d, bag_type, place, to_place, count);
            // OnNewGearEvent(item) (quests; achievement listeners not ported)
            crate::quest::fire(world, client, d, crate::quest::Ev::NewGear { category: item.category() });
        } else if bag_type == STORE {
            if let Some(clone) = move_from_store(world, d, &item, place, to_place, to_bag_type) {
                let full = tr(world, "UserChangeItemPlaceHandler.full", &[]);
                crate::store::send_item_to_mail(world, client, d, &clone, &full, &full, mail::MAIL_TYPE_ITEM_OVERDUE).await;
                mail::send_mail_response(world, d.id(), mail::MAIL_RESP_RECEIVER);
            }
            save_now.extend([to_bag_type, bag_type]);
        } else if bag_type == CONSORTIA || bag_type == BANK {
            let occupied = d.bag(to_bag_type).map(|b| !b.is_empty(to_place)).unwrap_or(false);
            let begin = d.bag(to_bag_type).map(|b| b.begin_slot).unwrap_or(0);
            if occupied || (to_bag_type == EQUIP && to_place < begin) {
                to_place = d.bag(to_bag_type).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
                if is_avatar(item.template_id) {
                    to_place = d.bag(to_bag_type).map(|b| b.find_first_empty_slot(81)).unwrap_or(-1);
                }
            }
            move_from_bank(world, d, &item, place, to_place, bag_type, to_bag_type, &mut early);
        } else if to_bag_type == STORE {
            let today = (crate::world::now().date().and_hms_opt(0, 0, 0).unwrap() - chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap()).num_seconds() as i32;
            if today > item.strengthen_times {
                if let Some(i) = d.bag_mut(bag_type).and_then(|b| b.get_mut(place)) {
                    i.strengthen_exp = 0;
                    i.dirty = true;
                }
            }
            let item = d.bag(bag_type).and_then(|b| b.get(place)).cloned().unwrap();
            move_to_store(world, client, d, &item, place, bag_type, to_place, count, &mut early);
            save_now.extend([bag_type, STORE]);
        } else if to_bag_type == CONSORTIA || to_bag_type == BANK {
            if d.bag(to_bag_type).map(|b| !b.is_empty(to_place)).unwrap_or(false) {
                to_place = d.bag(to_bag_type).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
            }
            move_to_bank(world, d, &item, place, to_place, bag_type, to_bag_type);
        } else if transfer(d, bag_type, place, to_bag_type, to_place) {
            tracing::error!("User: {} Add item to: {to_bag_type}", d.row.str("UserName"));
        }
    }
    for bt in early {
        commit_bag(world, client, d, bt).await;
    }
    for bt in save_now {
        save::save_bag_of(world, d, bt).await;
    }
    commit_bags(world, client, d, &[bag_type, to_bag_type]).await;
    Ok(())
}

/// UserChangeItemPlaceHandler.MoveFromStore.
#[allow(clippy::too_many_arguments)]
/// Returns the clone to mail when the target bag is full (the caller sends it: async).
fn move_from_store(world: &World, d: &mut PlayerData, item: &ItemInfo, place: i32, mut to_slot: i32, bag_t: i32) -> Option<ItemInfo> {
    if item_bag_type(world, item) != bag_t {
        return None;
    }
    let (begin, cap) = d.bag(bag_t).map(|b| (b.begin_slot, b.capacity)).unwrap_or((0, 0));
    if to_slot < begin || to_slot > cap {
        if stack_to_another(d, STORE, place, bag_t, Removal::Typed) {
            return None;
        }
        match d.temp_places.remove(&item.item_id) {
            Some(s) => to_slot = s,
            None => to_slot = d.bag(bag_t).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1),
        }
    }
    if stack_to_another(d, STORE, place, bag_t, Removal::TakeOut) || transfer(d, STORE, place, bag_t, to_slot) {
        return None;
    }
    to_slot = d.bag(bag_t).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
    if transfer(d, STORE, place, bag_t, to_slot) {
        return None;
    }
    // bag full: storeBag.RemoveItem(item); SendItemToMail(item.Clone()) (ItemID 0 -> AddGoods)
    let mut clone = item.clone();
    clone.item_id = 0;
    clone.dirty = true;
    if let Some(b) = d.bag_mut(STORE) {
        b.remove_at(place);
    }
    Some(clone)
}

/// UserChangeItemPlaceHandler.MoveToStore.
#[allow(clippy::too_many_arguments)]
fn move_to_store(world: &World, client: &ClientHandle, d: &mut PlayerData, item: &ItemInfo, place: i32, bag_t: i32, to_slot: i32, count: i32, early: &mut Vec<i32>) {
    let old_place = item.place;
    if let Some(to_item) = d.store.get(to_slot).cloned() {
        if item.count == 1 && item.bag_type == to_item.bag_type {
            // TakeOutItem both, then each into the other's place (the bag types are equal, so this
            // only happens for two store items: unreachable from a non-store bag)
            let a = d.bag_mut(bag_t).and_then(|b| b.take_out_at(place));
            let b = d.store.take_out_at(to_slot);
            if let Some(b) = b {
                d.bag_mut(bag_t).map(|x| x.add_item_to(b, old_place));
            }
            if let Some(a) = a {
                d.store.add_item_to(a, to_slot);
            }
        } else {
            let tb = item_bag_type(world, &to_item);
            if tb == EQUIP {
                if let Some(s) = d.temp_places.remove(&to_item.item_id) {
                    if transfer(d, STORE, to_slot, EQUIP, s) && tb != bag_t {
                        early.push(EQUIP);
                    }
                }
            } else if d.bag(tb).is_none() {
                tracing::error!("MoveToStore: bag {tb} not ported");
            } else if stack_to_another(d, STORE, to_slot, tb, Removal::Remove) {
                if tb != bag_t {
                    early.push(tb);
                }
            } else {
                let p = d.bag(tb).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
                if transfer(d, STORE, to_slot, tb, p) {
                    if tb != bag_t {
                        early.push(tb);
                    }
                } else {
                    out::send_message(client, MSG_ERROR, &tr(world, "UserChangeItemPlaceHandler.full", &[]));
                }
            }
        }
    }
    if d.store.is_empty(to_slot) {
        if item.count == 1 {
            if transfer(d, bag_t, place, STORE, to_slot) && item_bag_type(world, item) == EQUIP && old_place < 31 {
                d.temp_places.insert(item.item_id, old_place);
            }
        } else {
            let mut new_item = item.clone_item();
            new_item.count = count;
            if d.bag_mut(bag_t).map(|b| b.remove_count_from_stack(place, count)).unwrap_or(false) && !d.store.add_item_to(new_item, to_slot) {
                // C# AddCountToStack(item, count): the item object, even when it left the bag
                d.bag_mut(bag_t).map(|b| b.add_count_to_stack(place, count));
            }
        }
    }
}

/// UserChangeItemPlaceHandler.MoveToBank.
fn move_to_bank(world: &World, d: &mut PlayerData, item: &ItemInfo, place: i32, to_place: i32, bag_t: i32, bank_t: i32) {
    match d.bag(bank_t).and_then(|b| b.get(to_place)).cloned() {
        Some(to_item) => {
            if item.can_stacked_to(&to_item) && item.count + to_item.count <= item.max_count() {
                if d.bag_mut(bank_t).map(|b| b.add_count_to_stack(to_place, item.count)).unwrap_or(false) {
                    d.bag_mut(bag_t).map(|b| b.remove_count_from_stack(place, item.count));
                }
            } else if item_bag_type(world, &to_item) == bag_t {
                swap_between(d, bag_t, place, bank_t, to_place);
            }
        }
        None => {
            transfer(d, bag_t, place, bank_t, to_place);
        }
    }
}

/// The swap of MoveToBank (toItem's template bag must be the source bag).
fn swap_between(d: &mut PlayerData, bag_t: i32, place: i32, bank_t: i32, to_place: i32) {
    let a = d.bag_mut(bag_t).and_then(|b| b.take_out_at(place));
    let b = d.bag_mut(bank_t).and_then(|b| b.take_out_at(to_place));
    if let Some(b) = b {
        d.bag_mut(bag_t).map(|x| x.add_item_to(b, place));
    }
    if let Some(a) = a {
        d.bag_mut(bank_t).map(|x| x.add_item_to(a, to_place));
    }
}

/// UserChangeItemPlaceHandler.MoveFromBank.
#[allow(clippy::too_many_arguments)]
fn move_from_bank(world: &World, d: &mut PlayerData, item: &ItemInfo, place: i32, to_place: i32, bag_t: i32, to_t: i32, early: &mut Vec<i32>) {
    let tb = item_bag_type(world, item);
    if tb == to_t {
        match d.bag(tb).and_then(|b| b.get(to_place)).cloned() {
            None => {
                transfer(d, bag_t, place, tb, to_place);
            }
            Some(to_item) if item.can_stacked_to(&to_item) && item.count + to_item.count <= item.max_count() => {
                if d.bag_mut(tb).map(|b| b.add_count_to_stack(to_place, item.count)).unwrap_or(false) {
                    d.bag_mut(bag_t).map(|b| b.remove_count_from_stack(place, item.count));
                }
            }
            Some(_) => {
                let t = d.bag_mut(tb).and_then(|b| b.take_out_at(to_place));
                let i = d.bag_mut(bag_t).and_then(|b| b.take_out_at(place));
                if let Some(i) = i {
                    d.bag_mut(tb).map(|b| b.add_item_to(i, to_place));
                }
                if let Some(t) = t {
                    d.bag_mut(bag_t).map(|b| b.add_item_to(t, place));
                }
            }
        }
    } else if d.bag(tb).is_some() {
        let p = d.bag(tb).map(|b| b.find_first_empty_slot(b.begin_slot)).unwrap_or(-1);
        if transfer(d, bag_t, place, tb, p) {
            early.push(tb);
        }
    }
}

/// ArrangeBagHandler (124).
pub async fn arrange(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let stack = pkg.read_bool()?;
    let num = pkg.read_int()?;
    let bt = pkg.read_int()?;
    let Some(b) = d.bag(bt) else { return Ok(()) };
    let (begin, cap) = (b.begin_slot, b.capacity);
    let items = b.item_uids(begin, cap);
    // the client's sorted order (BagInfo.sortBag): each item's place in the new order (its new place unused)
    let mut order: Option<Vec<u64>> = Some(Vec::new());
    for _ in 0..num.max(0) {
        let from = pkg.read_int()?;
        let _to = pkg.read_int()?;
        let uid = if from >= begin && from < cap { b.get(from).map(|x| x.uid) } else { None };
        order = match (order, uid) {
            (Some(mut o), Some(u)) if !o.contains(&u) => {
                o.push(u);
                Some(o)
            }
            _ => None,
        };
        if order.is_none() {
            break;
        }
    }
    if num as usize != items.len() {
        println!("is not count equal  capability: {cap}");
        return Ok(());
    }
    if let Some(order) = order {
        // stacked first, then the items one after another in the client's order
        if stack {
            for j in 0..items.len() {
                for k in (j + 1..items.len()).rev() {
                    let bag = d.bag(bt).unwrap();
                    let (Some(a), Some(c)) = (bag.by_uid(items[j]), bag.by_uid(items[k])) else { continue };
                    if a.template_id == c.template_id && a.can_stacked_to(c) {
                        let (from, to, cnt) = (c.place, a.place, c.count);
                        move_item(world, client, d, bt, from, to, cnt);
                    }
                }
            }
        }
        if let Some(bag) = d.bag_mut(bt) {
            bag.place_in_order(&order);
        }
        commit_bags(world, client, d, &[bt]).await;
        return Ok(());
    }
    // the C# loops read items[...].Place after each move (the objects move with it)
    let compact = |d: &mut PlayerData, items: &[u64]| {
        let free = |d: &PlayerData| d.bag(bt).map(|b| b.find_first_empty_slot_in(begin, cap)).unwrap_or(-1);
        let place = |d: &PlayerData, uid: u64| d.bag(bt).and_then(|b| b.place_of(uid)).unwrap_or(-1);
        if free(d) != -1 {
            let mut i = 1;
            while i <= items.len() && free(d) < place(d, items[items.len() - i]) {
                let u = items[items.len() - i];
                let (p, c) = (place(d, u), d.bag(bt).and_then(|b| b.by_uid(u)).map(|x| x.count).unwrap_or(0));
                let f = free(d);
                move_item(world, client, d, bt, p, f, c);
                i += 1;
            }
        }
    };
    compact(d, &items);
    if stack {
        let items = d.bag(bt).map(|b| b.item_uids(begin, cap)).unwrap_or_default();
        let mut used: Vec<usize> = Vec::new();
        for j in 0..items.len() {
            if used.contains(&j) {
                continue;
            }
            for k in (j + 1..items.len()).rev() {
                let b = d.bag(bt).unwrap();
                let (Some(a), Some(c)) = (b.by_uid(items[j]), b.by_uid(items[k])) else {
                    // C# keeps the removed object (Place -1): MoveItem(-1, ...) fails
                    continue;
                };
                if !used.contains(&k) && a.template_id == c.template_id && a.can_stacked_to(c) {
                    let (from, to, cnt) = (c.place, a.place, c.count);
                    move_item(world, client, d, bt, from, to, cnt);
                    used.push(k);
                }
            }
        }
        let items = d.bag(bt).map(|b| b.item_uids(begin, cap)).unwrap_or_default();
        compact(d, &items);
    }
    commit_bags(world, client, d, &[bt]).await;
    Ok(())
}

/// ItemReclaimHandler (127): sell an item for gold or gift tokens.
pub async fn reclaim(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let bt = pkg.read_byte()? as i32;
    let place = pkg.read_int()?;
    let mut count = pkg.read_int()?;
    let Some(item) = d.bag(bt).and_then(|b| b.get(place)).cloned() else {
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemReclaimHandler.NoSuccess", &[]));
        return Ok(());
    };
    if item.count <= count {
        count = item.count;
    }
    let tid = item.template_id;
    let price = count * world.tmpl_i32(tid, "ReclaimValue");
    match world.tmpl_i32(tid, "ReclaimType") {
        3 => {
            out::send_message(client, MSG_NORMAL, "Không thể bán vật phẩm này.");
            return Ok(());
        }
        2 => {
            add_gift_token(client, d, price);
            out::send_message(client, MSG_NORMAL, &tr(world, "ItemReclaimHandler.Success1", &[&price]));
        }
        1 => {
            add_gold(client, d, price);
            out::send_message(client, MSG_NORMAL, &tr(world, "ItemReclaimHandler.Success2", &[&price]));
        }
        _ => {}
    }
    if tid == 11408 {
        tracing::warn!("ItemReclaim: RemoveMedal not ported");
    }
    if let Some(b) = d.bag_mut(bt) {
        b.remove_at(place);
    }
    commit_bag(world, client, d, bt).await;
    Ok(())
}

/// GamePlayer.AddGold.
pub fn add_gold(client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    let mut g = d.row.i32("Gold").wrapping_add(value);
    if g == i32::MIN {
        g = i32::MAX;
        out::send_message(client, MSG_NORMAL, "Vàng đã đạt giới hạn!");
    }
    d.row.set("Gold", g);
    crate::achievement::fire_local(client, d, crate::quest::Ev::AddItem { kind: "Gold", value });
    props::on_properties_changed(client, d);
    value
}

/// GamePlayer.AddGiftToken.
pub fn add_gift_token(client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    d.row.set("GiftToken", d.row.i32("GiftToken") + value);
    crate::achievement::fire_local(client, d, crate::quest::Ev::AddItem { kind: "GiftToken", value });
    props::on_properties_changed(client, d);
    value
}

/// GamePlayer.RemoveGold (OnPropertiesChanged + UpdateProperties: 38/67 twice).
pub fn remove_gold(client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value > 0 && value <= d.row.i32("Gold") {
        d.row.set("Gold", d.row.i32("Gold") - value);
        props::on_properties_changed(client, d);
        props::on_properties_changed(client, d);
        return value;
    }
    0
}

/// GamePlayer.RemoveGiftToken.
pub fn remove_gift_token(client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value > 0 && value <= d.row.i32("GiftToken") {
        d.row.set("GiftToken", d.row.i32("GiftToken") - value);
        props::on_properties_changed(client, d);
        props::on_properties_changed(client, d);
        return value;
    }
    0
}
