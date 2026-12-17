//! SqlDataProvider ItemInfo as PlayerBussiness.InitItem reads it (Bussiness/PlayerBussiness.cs:3578),
//! with the template members the GRID_GOODS packet reads, and PlayerInventory's slot table.

use chrono::{Duration, NaiveDateTime};
use std::sync::atomic::{AtomicU64, Ordering};

use ddt_core::R;
use game_logic::data::item_template_info::ItemTemplateInfo;

use crate::world::now;

static NEXT_UID: AtomicU64 = AtomicU64::new(1);

fn next_uid() -> u64 {
    NEXT_UID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Debug, Clone)]
pub struct ItemInfo {
    pub template: Option<&'static ItemTemplateInfo>,
    pub user_id: i32,
    pub item_id: i32,
    pub count: i32,
    pub place: i32,
    pub template_id: i32,
    pub bag_type: i32,
    pub attack_compose: i32,
    pub defend_compose: i32,
    pub agility_compose: i32,
    pub luck_compose: i32,
    pub strengthen_level: i32,
    pub strengthen_exp: i32,
    pub is_binds: bool,
    pub is_judge: bool,
    pub is_used: bool,
    pub begin_date: NaiveDateTime,
    pub valid_date: i32,
    pub color: String,
    pub skin: String,
    pub hole: [i32; 6],
    pub hole5_level: i32,
    pub hole5_exp: i32,
    pub hole6_level: i32,
    pub hole6_exp: i32,
    pub strengthen_times: i32,
    pub gold_begin_time: NaiveDateTime,
    pub gold_valid_date: i32,
    pub latent_energy_cur_str: String,
    pub latent_energy_end_time: NaiveDateTime,
    pub latent_energy_new_str: String,
    pub is_exist: bool,
    pub remove_date: NaiveDateTime,
    pub remove_type: i32,
    pub blood: i32,
    /// Object identity (C# compares ItemInfo references): unique per ItemInfo instance, a Clone
    /// gets a new one.
    pub uid: u64,
    /// ItemInfo.IsDirty: every setter marks it (AddItemTo sets Place/BagType, so a loaded item is
    /// dirty until the next SaveToDatabase).
    pub dirty: bool,
}

impl ItemInfo {
    pub fn from_row(r: &R, template: Option<&'static ItemTemplateInfo>) -> ItemInfo {
        ItemInfo {
            template,
            user_id: r.i32("UserID"),
            item_id: r.i32("ItemID"),
            count: r.i32("Count"),
            place: r.i32("Place"),
            template_id: r.i32("TemplateID"),
            bag_type: r.i32("BagType"),
            attack_compose: r.i32("AttackCompose"),
            defend_compose: r.i32("DefendCompose"),
            agility_compose: r.i32("AgilityCompose"),
            luck_compose: r.i32("LuckCompose"),
            strengthen_level: r.i32("StrengthenLevel"),
            strengthen_exp: r.i32("StrengthenExp"),
            is_binds: r.bool("IsBinds"),
            is_judge: r.bool("IsJudge"),
            is_used: r.bool("IsUsed"),
            begin_date: r.dt("BeginDate"),
            valid_date: r.i32("ValidDate"),
            color: r.str("Color"),
            skin: r.str("Skin"),
            hole: [r.i32("Hole1"), r.i32("Hole2"), r.i32("Hole3"), r.i32("Hole4"), r.i32("Hole5"), r.i32("Hole6")],
            hole5_level: r.i32("Hole5Level"),
            hole5_exp: r.i32("Hole5Exp"),
            hole6_level: r.i32("Hole6Level"),
            hole6_exp: r.i32("Hole6Exp"),
            strengthen_times: r.i32("StrengthenTimes"),
            gold_begin_time: r.dt("goldBeginTime"),
            gold_valid_date: r.i32("goldValidDate"),
            latent_energy_cur_str: r.str("latentEnergyCurStr"),
            latent_energy_end_time: r.dt("latentEnergyEndTime"),
            latent_energy_new_str: r.str("latentEnergyNewStr"),
            is_exist: r.bool("IsExist"),
            // C# reader sets RemoveType after RemoveDate, and the RemoveType setter
            // stamps RemoveDate = Now: every loaded item carries its load time.
            remove_date: now(),
            remove_type: r.i32("RemoveType"),
            blood: r.i32("Blood"),
            uid: next_uid(),
            dirty: false,
        }
    }

    /// ItemInfo.CreateFromTemplate(goods, count, type).
    pub fn create_from_template(t: &'static ItemTemplateInfo, count: i32, remove_type: i32) -> ItemInfo {
        let n = now();
        ItemInfo {
            template: Some(t),
            user_id: 0,
            item_id: 0,
            count,
            place: -1,
            template_id: t.template_id,
            bag_type: -1,
            attack_compose: 0,
            defend_compose: 0,
            agility_compose: 0,
            luck_compose: 0,
            strengthen_level: 0,
            strengthen_exp: 0,
            is_binds: t.bind_type == 1,
            is_judge: true,
            is_used: false,
            begin_date: n,
            valid_date: 0,
            color: String::new(),
            skin: String::new(),
            hole: [-1; 6],
            hole5_level: 0,
            hole5_exp: 0,
            hole6_level: 0,
            hole6_exp: 0,
            strengthen_times: 0,
            gold_begin_time: n,
            gold_valid_date: 0,
            latent_energy_cur_str: "0,0,0,0".into(),
            latent_energy_end_time: n,
            latent_energy_new_str: "0,0,0,0".into(),
            is_exist: true,
            remove_date: n,
            remove_type,
            blood: 0,
            uid: next_uid(),
            dirty: false,
        }
    }

    /// ItemInfo.Clone(): ItemID 0, dirty, StrengthenTimes/StrengthenExp/Blood not copied.
    pub fn clone_item(&self) -> ItemInfo {
        ItemInfo { item_id: 0, dirty: true, strengthen_times: 0, strengthen_exp: 0, blood: 0, uid: next_uid(), ..self.clone() }
    }

    /// ItemInfo.CloneFromTemplate(goods, item): a new item (ItemID/UserID 0, StrengthenTimes and
    /// Blood not copied) of template `goods` with the item's other members, then OpenHole.
    pub fn clone_from_template(goods: &'static ItemTemplateInfo, item: &ItemInfo) -> ItemInfo {
        let mut c = ItemInfo {
            template: Some(goods),
            template_id: goods.template_id,
            item_id: 0,
            user_id: 0,
            strengthen_times: 0,
            blood: 0,
            uid: next_uid(),
            ..item.clone()
        };
        c.open_hole();
        c
    }

    /// ItemInfo.OpenHole: Template.Hole is "level,type|..." per hole; a hole whose level is
    /// reached (and type != -1) opens (-1 -> 0).
    pub fn open_hole(&mut self) {
        let Some(t) = self.template else { return };
        for (i, part) in t.hole.split('|').enumerate() {
            let mut f = part.split(',');
            let (Some(Ok(lv)), Some(Ok(ty))) = (f.next().map(|x| x.trim().parse::<i32>()), f.next().map(|x| x.trim().parse::<i32>())) else {
                tracing::error!("OpenHole: bad Hole '{}' of template {}", t.hole, t.template_id);
                return;
            };
            if self.strengthen_level < lv || ty == -1 || i >= 6 {
                continue;
            }
            if self.hole[i] < 0 {
                self.hole[i] = 0;
                self.dirty = true;
            }
        }
    }

    pub fn max_count(&self) -> i32 {
        self.template.map(|t| t.max_count).unwrap_or(0)
    }

    /// ItemInfo.CanStackedTo.
    pub fn can_stacked_to(&self, to: &ItemInfo) -> bool {
        self.template_id == to.template_id
            && self.max_count() > 1
            && self.is_binds == to.is_binds
            && self.is_used == to.is_used
            && (self.valid_date == 0 || self.begin_date.date() == to.begin_date.date())
    }

    /// ItemInfo.IsValidItem: a used item with a validity is still within it.
    pub fn is_valid_item(&self) -> bool {
        if self.valid_date != 0 && self.is_used {
            return self.begin_date + Duration::days(self.valid_date as i64) > now();
        }
        true
    }

    /// ItemInfo.Attack/Defence/Agility/Luck: template + compose (a gold item uses its GoldEquip
    /// template's value in C#; GoldEquipMgr is not ported, the base template is used).
    pub fn attack(&self) -> i32 {
        self.attack_compose + self.template.map(|t| t.attack).unwrap_or(0)
    }
    pub fn defence(&self) -> i32 {
        self.defend_compose + self.template.map(|t| t.defence).unwrap_or(0)
    }
    pub fn agility(&self) -> i32 {
        self.agility_compose + self.template.map(|t| t.agility).unwrap_or(0)
    }
    pub fn luck(&self) -> i32 {
        self.luck_compose + self.template.map(|t| t.luck).unwrap_or(0)
    }

    /// !ItemInfo.IsValidLatentEnergy(): the latent energy still counts today.
    pub fn latent_active(&self) -> bool {
        self.latent_energy_end_time.date() >= now().date()
    }

    pub fn holes(&self) -> impl Iterator<Item = i32> + '_ {
        self.hole.iter().copied().filter(|&h| h > 0)
    }

    pub fn category(&self) -> i32 {
        self.template.map(|t| t.category_id).unwrap_or(0)
    }

    /// PlayerBussiness.UpdateGoods (SP_Users_Items_Update).
    pub fn update_params(&self) -> Vec<(&'static str, ddt_core::P)> {
        vec![
            ("@ItemID", self.item_id.into()),
            ("@UserID", self.user_id.into()),
            ("@TemplateID", self.template_id.into()),
            ("@Place", self.place.into()),
            ("@AgilityCompose", self.agility_compose.into()),
            ("@AttackCompose", self.attack_compose.into()),
            ("@BeginDate", self.begin_date.into()),
            ("@Color", self.color.clone().into()),
            ("@Count", self.count.into()),
            ("@DefendCompose", self.defend_compose.into()),
            ("@IsBinds", self.is_binds.into()),
            ("@IsExist", self.is_exist.into()),
            ("@IsJudge", self.is_judge.into()),
            ("@LuckCompose", self.luck_compose.into()),
            ("@StrengthenLevel", self.strengthen_level.into()),
            ("@ValidDate", self.valid_date.into()),
            ("@BagType", self.bag_type.into()),
            ("@Skin", self.skin.clone().into()),
            ("@IsUsed", self.is_used.into()),
            ("@RemoveDate", self.remove_date.into()),
            ("@RemoveType", self.remove_type.into()),
            ("@Hole1", self.hole[0].into()),
            ("@Hole2", self.hole[1].into()),
            ("@Hole3", self.hole[2].into()),
            ("@Hole4", self.hole[3].into()),
            ("@Hole5", self.hole[4].into()),
            ("@Hole6", self.hole[5].into()),
            ("@StrengthenTimes", self.strengthen_times.into()),
            ("@Hole5Level", self.hole5_level.into()),
            ("@Hole5Exp", self.hole5_exp.into()),
            ("@Hole6Level", self.hole6_level.into()),
            ("@Hole6Exp", self.hole6_exp.into()),
            ("@IsGold", self.is_gold().into()),
            ("@goldBeginTime", self.gold_begin_time.into()),
            ("@goldValidDate", self.gold_valid_date.into()),
            ("@StrengthenExp", self.strengthen_exp.into()),
            ("@Blood", self.blood.into()),
            ("@latentEnergyCurStr", self.latent_energy_cur_str.clone().into()),
            ("@latentEnergyNewStr", self.latent_energy_new_str.clone().into()),
            ("@latentEnergyEndTime", self.latent_energy_end_time.into()),
        ]
    }

    /// PlayerBussiness.AddGoods (SP_Users_Items_Add; @ItemID is the output).
    pub fn add_params(&self) -> Vec<(&'static str, ddt_core::P)> {
        vec![
            ("@ItemID", self.item_id.into()),
            ("@UserID", self.user_id.into()),
            ("@TemplateID", self.template_id.into()),
            ("@Place", self.place.into()),
            ("@AgilityCompose", self.agility_compose.into()),
            ("@AttackCompose", self.attack_compose.into()),
            ("@BeginDate", self.begin_date.into()),
            ("@Color", self.color.clone().into()),
            ("@Count", self.count.into()),
            ("@DefendCompose", self.defend_compose.into()),
            ("@IsBinds", self.is_binds.into()),
            ("@IsExist", self.is_exist.into()),
            ("@IsJudge", self.is_judge.into()),
            ("@LuckCompose", self.luck_compose.into()),
            ("@StrengthenLevel", self.strengthen_level.into()),
            ("@ValidDate", self.valid_date.into()),
            ("@BagType", self.bag_type.into()),
            ("@Skin", self.skin.clone().into()),
            ("@IsUsed", self.is_used.into()),
            ("@RemoveType", self.remove_type.into()),
            ("@Hole1", self.hole[0].into()),
            ("@Hole2", self.hole[1].into()),
            ("@Hole3", self.hole[2].into()),
            ("@Hole4", self.hole[3].into()),
            ("@Hole5", self.hole[4].into()),
            ("@Hole6", self.hole[5].into()),
            ("@StrengthenTimes", self.strengthen_times.into()),
            ("@Hole5Level", self.hole5_level.into()),
            ("@Hole5Exp", self.hole5_exp.into()),
            ("@Hole6Level", self.hole6_level.into()),
            ("@Hole6Exp", self.hole6_exp.into()),
            ("@IsGold", self.is_gold().into()),
            ("@goldValidDate", self.gold_valid_date.into()),
            ("@goldBeginTime", self.gold_begin_time.into()),
            ("@StrengthenExp", self.strengthen_exp.into()),
            ("@Blood", self.blood.into()),
            ("@latentEnergyCurStr", self.latent_energy_cur_str.clone().into()),
            ("@latentEnergyNewStr", self.latent_energy_new_str.clone().into()),
            ("@latentEnergyEndTime", self.latent_energy_end_time.into()),
        ]
    }

    /// ItemInfo.IsValidGoldItem / isGold.
    pub fn is_gold(&self) -> bool {
        self.gold_valid_date > 0 && self.gold_begin_time + Duration::days(self.gold_valid_date as i64) > now()
    }

    /// ItemInfo.Pic. A gold item shows its GoldEquip template's Pic in C#; GoldEquipMgr is not
    /// ported yet, so the base template's Pic is used (see ROAD_STATUS.md).
    pub fn pic(&self) -> String {
        self.template.map(|t| t.pic.clone()).unwrap_or_default()
    }

    /// ItemInfo.RefineryLevel (same gold-equip caveat as `pic`).
    pub fn refinery_level(&self) -> i32 {
        self.template.map(|t| t.refinery_level).unwrap_or(0)
    }
}

/// PlayerInventory / AbstractInventory: the slots, the changed places (BeginChanges/
/// CommitChanges are left to the caller: a handler commits each bag it touched once, at the end,
/// as the C# handlers do with their Begin/CommitChanges pair) and the removed list.
pub struct Inventory {
    pub bag_type: i32,
    pub items: Vec<Option<ItemInfo>>,
    pub changed: Vec<i32>,
    /// Capalility (the Consortia bag's is set from the guild's StoreLevel).
    pub capacity: i32,
    pub begin_slot: i32,
    pub auto_stack: bool,
    pub save_to_db: bool,
    /// The owner (PlayerInventory.AddItemTo sets item.UserID).
    pub user_id: i32,
    /// PlayerInventory.m_removedList: items taken out / removed, written back by SaveToDatabase
    /// (UpdateGoods). An entry whose item is in a bag again is skipped at save time (C# writes the
    /// same object twice, ending with its current state).
    pub removed: Vec<ItemInfo>,
}

impl Inventory {
    pub fn new(bag_type: i32, capacity: usize) -> Self {
        Self::with(bag_type, capacity, 0, true, true)
    }

    pub fn with(bag_type: i32, capacity: usize, begin_slot: i32, auto_stack: bool, save_to_db: bool) -> Self {
        Inventory {
            bag_type,
            items: vec![None; capacity],
            changed: Vec::new(),
            capacity: capacity as i32,
            begin_slot,
            auto_stack,
            save_to_db,
            user_id: 0,
            removed: Vec::new(),
        }
    }

    /// AbstractInventory.OnPlaceChanged (the send happens at the caller's commit).
    pub fn on_place_changed(&mut self, place: i32) {
        if !self.changed.contains(&place) {
            self.changed.push(place);
        }
    }

    pub fn get(&self, place: i32) -> Option<&ItemInfo> {
        if place < 0 || place >= self.capacity {
            return None;
        }
        self.items.get(place as usize).and_then(|x| x.as_ref())
    }

    pub fn get_mut(&mut self, place: i32) -> Option<&mut ItemInfo> {
        if place < 0 || place >= self.capacity {
            return None;
        }
        self.items.get_mut(place as usize).and_then(|x| x.as_mut())
    }

    pub fn is_empty(&self, slot: i32) -> bool {
        self.get(slot).is_none()
    }

    /// The place of an item (by identity) in this bag.
    pub fn place_of(&self, uid: u64) -> Option<i32> {
        self.items.iter().position(|x| x.as_ref().map(|i| i.uid) == Some(uid)).map(|p| p as i32)
    }

    /// PlayerInventory.AddItemTo: only into an empty slot inside the bag; sets UserID, IsExist.
    /// Gives the item back when it does not fit.
    pub fn try_add_item_to(&mut self, mut item: ItemInfo, place: i32) -> Result<(), ItemInfo> {
        if place < 0 || place >= self.capacity || self.items[place as usize].is_some() {
            return Err(item);
        }
        item.bag_type = self.bag_type;
        item.place = place;
        item.user_id = self.user_id;
        item.is_exist = true;
        item.dirty = true;
        self.items[place as usize] = Some(item);
        self.on_place_changed(place);
        Ok(())
    }

    pub fn add_item_to(&mut self, item: ItemInfo, place: i32) -> bool {
        self.try_add_item_to(item, place).is_ok()
    }

    /// AbstractInventory.AddItem(item[, minSlot]): the first empty slot from minSlot.
    pub fn try_add_item(&mut self, item: ItemInfo, min_slot: i32) -> Result<(), ItemInfo> {
        let place = self.find_first_empty_slot(min_slot);
        self.try_add_item_to(item, place)
    }

    /// AbstractInventory.TakeOutItem + PlayerInventory (removed list). Place/BagType become -1.
    pub fn take_out_at(&mut self, place: i32) -> Option<ItemInfo> {
        if place < 0 || place >= self.capacity {
            return None;
        }
        let mut item = self.items[place as usize].take()?;
        self.on_place_changed(place);
        item.place = -1;
        item.bag_type = -1;
        item.dirty = true;
        if self.save_to_db {
            self.removed.push(item.clone());
        }
        Some(item)
    }

    /// PlayerInventory.RemoveItem: as TakeOutItem, and IsExist = false.
    pub fn remove_at(&mut self, place: i32) -> Option<ItemInfo> {
        if place < 0 || place >= self.capacity {
            return None;
        }
        let mut item = self.items[place as usize].take()?;
        self.on_place_changed(place);
        item.place = -1;
        item.bag_type = -1;
        item.is_exist = false;
        item.dirty = true;
        if self.save_to_db {
            self.removed.push(item.clone());
        }
        Some(item)
    }

    /// AbstractInventory.RemoveItem(item, eItemRemoveType): not PlayerInventory's override, so the
    /// item is neither marked IsExist = false nor put on the removed list (its DB row stays).
    pub fn remove_at_typed(&mut self, place: i32) -> Option<ItemInfo> {
        if place < 0 || place >= self.capacity {
            return None;
        }
        let mut item = self.items[place as usize].take()?;
        self.on_place_changed(place);
        item.place = -1;
        item.bag_type = -1;
        Some(item)
    }

    /// AbstractInventory.UpdateItem.
    /// AbstractInventory.ClearBag: RemoveItem for every item from BeginSlot (the caller commits).
    pub fn clear_bag(&mut self) {
        for i in self.begin_slot..self.capacity {
            if self.get(i).is_some() {
                self.remove_at(i);
            }
        }
    }

    pub fn update_item(&mut self, place: i32) {
        match self.get(place) {
            Some(i) if i.count <= 0 => {
                self.remove_at(place);
            }
            Some(_) => self.on_place_changed(place),
            None => {}
        }
    }

    /// AbstractInventory.AddCountToStack.
    pub fn add_count_to_stack(&mut self, place: i32, count: i32) -> bool {
        let Some(item) = self.get_mut(place) else { return false };
        if count <= 0 || item.count + count > item.max_count() {
            return false;
        }
        item.count += count;
        item.dirty = true;
        self.on_place_changed(place);
        true
    }

    /// AbstractInventory.RemoveCountFromStack (both overloads behave the same).
    pub fn remove_count_from_stack(&mut self, place: i32, count: i32) -> bool {
        let Some(item) = self.get_mut(place) else { return false };
        if count <= 0 || item.count < count {
            return false;
        }
        if item.count == count {
            return self.remove_at(place).is_some();
        }
        item.count -= count;
        item.dirty = true;
        self.on_place_changed(place);
        true
    }

    /// AbstractInventory.FindFirstEmptySlot(minSlot).
    pub fn find_first_empty_slot(&self, min_slot: i32) -> i32 {
        if min_slot >= self.capacity {
            return -1;
        }
        (min_slot.max(0)..self.capacity).find(|&i| self.items[i as usize].is_none()).unwrap_or(-1)
    }

    /// AbstractInventory.FindFirstEmptySlot(minSlot, maxSlot) (maxSlot excluded).
    pub fn find_first_empty_slot_in(&self, min_slot: i32, max_slot: i32) -> i32 {
        if min_slot >= max_slot {
            return -1;
        }
        (min_slot.max(0)..max_slot.min(self.capacity)).find(|&i| self.items[i as usize].is_none()).unwrap_or(-1)
    }

    /// AbstractInventory.GetEmptyCount(minSlot).
    pub fn empty_count(&self, min_slot: i32) -> i32 {
        if min_slot < 0 || min_slot > self.capacity - 1 {
            return 0;
        }
        (min_slot..self.capacity).filter(|&i| self.items[i as usize].is_none()).count() as i32
    }

    /// AbstractInventory.GetItems(minSlot, maxSlot): the uids, in slot order.
    pub fn item_uids(&self, min_slot: i32, max_slot: i32) -> Vec<u64> {
        (min_slot.max(0)..max_slot.min(self.capacity)).filter_map(|i| self.items[i as usize].as_ref().map(|x| x.uid)).collect()
    }

    pub fn by_uid(&self, uid: u64) -> Option<&ItemInfo> {
        self.items.iter().flatten().find(|i| i.uid == uid)
    }

    /// AbstractInventory.StackItemToAnother: adds `item`'s count to the last stack (from the end)
    /// it can join. The caller marks `item` IsExist = false / RemoveType 26 and removes it.
    pub fn stack_item_to_another(&mut self, item: &ItemInfo) -> bool {
        for i in (0..self.capacity).rev() {
            let Some(other) = self.items[i as usize].as_mut() else { continue };
            if other.uid != item.uid && item.can_stacked_to(other) && other.count + item.count <= item.max_count() {
                other.count += item.count;
                other.dirty = true;
                self.update_item(i);
                return true;
            }
        }
        false
    }

    /// AbstractInventory.PlaceInOrder: the bag's items one after another from begin_slot, first those of
    /// `order` (uids) still in the bag, in that order, then any other in slot order.
    pub fn place_in_order(&mut self, order: &[u64]) {
        let (begin, cap) = (self.begin_slot.max(0) as usize, self.capacity as usize);
        let mut list: Vec<ItemInfo> = Vec::new();
        for &uid in order {
            if let Some(p) = (begin..cap).find(|&i| self.items[i].as_ref().map(|x| x.uid) == Some(uid)) {
                list.push(self.items[p].take().unwrap());
            }
        }
        let mut held: Vec<i32> = list.iter().map(|x| x.place).collect();
        for i in begin..cap {
            if let Some(x) = self.items[i].take() {
                held.push(x.place);
                list.push(x);
            }
        }
        // C#: the places emptied (in slot order), then each new place
        held.sort();
        for p in held {
            self.on_place_changed(p);
        }
        for (k, mut x) in list.into_iter().enumerate() {
            let place = (begin + k) as i32;
            if x.place != place {
                x.place = place;
                x.dirty = true;
            }
            self.items[place as usize] = Some(x);
            self.on_place_changed(place);
        }
    }

    /// AbstractInventory.MoveItem: CombineItems (none) || StackItems || ExchangeItems, then both
    /// places changed.
    pub fn move_item(&mut self, from: i32, to: i32, count: i32) -> bool {
        if from < 0 || to < 0 || from >= self.capacity || to >= self.capacity {
            return false;
        }
        let ok = self.stack_items(from, to, count) || self.exchange_items(from, to);
        if ok {
            self.on_place_changed(from);
            self.on_place_changed(to);
        }
        ok
    }

    /// AbstractInventory.StackItems.
    fn stack_items(&mut self, from: i32, to: i32, mut count: i32) -> bool {
        let Some(a) = self.items[from as usize].as_ref() else {
            // C# reads itemInfo.Count of a null item: NullReferenceException; the handlers never
            // get here with an empty source (checked before)
            return false;
        };
        if count == 0 {
            count = if a.count > 0 { a.count } else { 1 };
        }
        if let Some(b) = self.items[to as usize].as_ref() {
            if b.template_id == a.template_id && b.can_stacked_to(a) {
                let (ac, bc, max_a, max_b) = (a.count, b.count, a.max_count(), b.max_count());
                if ac + bc > max_a {
                    let a = self.items[from as usize].as_mut().unwrap();
                    a.count -= max_b - bc;
                    a.dirty = true;
                    let b = self.items[to as usize].as_mut().unwrap();
                    b.count = max_b;
                    b.dirty = true;
                } else {
                    let b = self.items[to as usize].as_mut().unwrap();
                    b.count += count;
                    b.dirty = true;
                    self.remove_at(from);
                }
                return true;
            }
            return false;
        }
        if a.count <= count {
            return false;
        }
        let mut c = a.clone_item();
        c.count = count;
        if self.add_item_to(c, to) {
            let a = self.items[from as usize].as_mut().unwrap();
            a.count -= count;
            a.dirty = true;
            return true;
        }
        false
    }

    /// AbstractInventory.ExchangeItems.
    fn exchange_items(&mut self, from: i32, to: i32) -> bool {
        self.items.swap(from as usize, to as usize);
        if let Some(i) = self.items[from as usize].as_mut() {
            i.place = from;
            i.dirty = true;
        }
        if let Some(i) = self.items[to as usize].as_mut() {
            i.place = to;
            i.dirty = true;
        }
        true
    }

    /// AbstractInventory.AddTemplate(cloneItem, count, minSlot, maxSlot).
    pub fn add_template(&mut self, clone: &ItemInfo, count: i32, min_slot: i32, max_slot: i32) -> bool {
        let Some(t) = clone.template else { return false };
        let last = self.capacity - 1;
        if count <= 0 || min_slot < self.begin_slot || min_slot > last || max_slot < self.begin_slot || max_slot > last || min_slot > max_slot {
            return false;
        }
        let mut list = Vec::new();
        let mut num = count;
        for i in min_slot..=max_slot {
            match self.items[i as usize].as_ref() {
                None => {
                    num -= t.max_count;
                    list.push(i);
                }
                Some(it) if self.auto_stack && clone.can_stacked_to(it) => {
                    num -= t.max_count - it.count;
                    list.push(i);
                }
                _ => {}
            }
            if num <= 0 {
                break;
            }
        }
        if num > 0 {
            return false;
        }
        let mut num = count;
        for i in list {
            match self.items[i as usize].as_mut() {
                None => {
                    let mut c = clone.clone_item();
                    c.count = num.min(t.max_count);
                    num -= c.count;
                    self.add_item_to(c, i);
                }
                Some(it) if it.template_id == t.template_id => {
                    let n = if it.count + num < t.max_count { num } else { t.max_count - it.count };
                    it.count += n;
                    it.dirty = true;
                    num -= n;
                    self.on_place_changed(i);
                }
                Some(_) => tracing::error!("Add template erro: select slot's TemplateId not equest templateId"),
            }
        }
        if num != 0 {
            tracing::error!("Add template error: last count not equal Zero.");
        }
        true
    }

    /// AbstractInventory.AddTemplate(cloneItem, count): BeginSlot..Capalility-1.
    pub fn add_template_all(&mut self, clone: &ItemInfo, count: i32) -> bool {
        self.add_template(clone, count, self.begin_slot, self.capacity - 1)
    }

    /// AbstractInventory.RemoveTemplate(templateId, count[, 0, Capalility-1]).
    pub fn remove_template(&mut self, template_id: i32, count: i32) -> bool {
        let (min_slot, max_slot) = (0, self.capacity - 1);
        if count <= 0 || max_slot <= 0 {
            return false;
        }
        let mut list = Vec::new();
        let mut num = count;
        for i in min_slot..=max_slot {
            if let Some(it) = self.items[i as usize].as_ref() {
                if it.template_id == template_id {
                    list.push(i);
                    num -= it.count;
                    if num <= 0 {
                        break;
                    }
                }
            }
        }
        if num > 0 {
            return false;
        }
        let mut num = count;
        for i in list {
            let Some(c) = self.get(i).map(|x| x.count) else { continue };
            if c <= num {
                self.remove_at(i);
                num -= c;
            } else {
                let it = self.items[i as usize].as_mut().unwrap();
                it.count -= num;
                it.dirty = true;
                num = 0;
                self.on_place_changed(i);
            }
        }
        true
    }

    /// AbstractInventory.GetItemCount(0, templateId).
    pub fn item_count(&self, template_id: i32) -> i32 {
        self.items.iter().flatten().filter(|i| i.template_id == template_id).map(|i| i.count).sum()
    }

    /// AbstractInventory.GetItemCount(BeginSlot, templateId).
    pub fn item_count_from_begin(&self, template_id: i32) -> i32 {
        (self.begin_slot..self.capacity).filter_map(|i| self.items[i as usize].as_ref()).filter(|i| i.template_id == template_id).map(|i| i.count).sum()
    }
}
