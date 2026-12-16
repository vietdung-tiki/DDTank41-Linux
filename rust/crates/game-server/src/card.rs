//! Cards: CardInventory / CardAbstractInventory (capacity 100, begin slot 5; slots 0-4 are the
//! equipped copies), CardMgr's tables, and the handlers 216 (CardDataHandler), 196
//! (CardResetHandler), 18 (GetPlayerCardHandler) and 204 (OpenAllCardBoxHandler).
//!
//! An equipped card is a Clone of the bag card (CardID 0, Count 0): it gets its own row at the
//! next save. Removed cards are kept (Place -1) and updated once by the next save.

use std::collections::HashMap;
use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::{DbName, R};

use crate::client::ClientHandle;
use crate::player::PlayerData;
use crate::world::World;
use crate::{out, props};

pub const CAPACITY: i32 = 100;
pub const BEGIN_SLOT: i32 = 5;

/// UsersCardInfo.
#[derive(Clone, Debug, Default)]
pub struct Card {
    pub card_id: i32,
    pub user_id: i32,
    pub template_id: i32,
    pub place: i32,
    pub count: i32,
    pub attack: i32,
    pub defence: i32,
    pub agility: i32,
    pub luck: i32,
    pub attack_reset: i32,
    pub defence_reset: i32,
    pub agility_reset: i32,
    pub luck_reset: i32,
    pub guard: i32,
    pub damage: i32,
    pub level: i32,
    pub card_gp: i32,
    pub is_first_get: bool,
    /// DataObject.IsDirty: every setter sets it; only SP_UserCard_Add clears it.
    pub dirty: bool,
}

impl Card {
    /// PlayerBussiness.InitCard (the setters make it dirty).
    pub fn from_row(r: &R) -> Card {
        Card {
            card_id: r.i32("CardID"),
            user_id: r.i32("UserID"),
            template_id: r.i32("TemplateID"),
            place: r.i32("Place"),
            count: r.i32("Count"),
            attack: r.i32("Attack"),
            defence: r.i32("Defence"),
            agility: r.i32("Agility"),
            luck: r.i32("Luck"),
            attack_reset: r.i32("AttackReset"),
            defence_reset: r.i32("DefenceReset"),
            agility_reset: r.i32("AgilityReset"),
            luck_reset: r.i32("LuckReset"),
            guard: r.i32("Guard"),
            damage: r.i32("Damage"),
            level: r.i32("Level"),
            card_gp: r.i32("CardGP"),
            is_first_get: r.bool("isFirstGet"),
            dirty: true,
        }
    }

    /// new UsersCardInfo(userId, templateId, count): isFirstGet, not dirty.
    pub fn new(user_id: i32, template_id: i32, count: i32) -> Card {
        Card { user_id, template_id, count, is_first_get: true, ..Default::default() }
    }

    pub fn total_attack(&self) -> i32 {
        self.attack + self.attack_reset
    }
    pub fn total_defence(&self) -> i32 {
        self.defence + self.defence_reset
    }
    pub fn total_agility(&self) -> i32 {
        self.agility + self.agility_reset
    }
    pub fn total_luck(&self) -> i32 {
        self.luck + self.luck_reset
    }

    /// UsersCardInfo.Clone: every field but CardID.
    pub fn clone_card(&self) -> Card {
        Card { card_id: 0, dirty: true, ..self.clone() }
    }

    /// UsersCardInfo.CopyProp.
    pub fn copy_prop(&mut self, o: &Card) {
        self.attack = o.attack;
        self.defence = o.defence;
        self.agility = o.agility;
        self.luck = o.luck;
        self.attack_reset = o.attack_reset;
        self.defence_reset = o.defence_reset;
        self.agility_reset = o.agility_reset;
        self.luck_reset = o.luck_reset;
        self.guard = o.guard;
        self.damage = o.damage;
        self.level = o.level;
        self.card_gp = o.card_gp;
        self.dirty = true;
    }

    fn write(&self, p: &mut Packet) {
        p.write_bool(true);
        p.write_int(self.card_id);
        p.write_int(self.user_id);
        p.write_int(self.count);
        p.write_int(self.place);
        p.write_int(self.template_id);
        p.write_int(self.total_attack());
        p.write_int(self.total_defence());
        p.write_int(self.total_agility());
        p.write_int(self.total_luck());
        p.write_int(self.damage);
        p.write_int(self.guard);
        p.write_int(self.level);
        p.write_int(self.card_gp);
        p.write_bool(self.is_first_get);
    }

    fn params(&self) -> Vec<(&'static str, ddt_core::P)> {
        vec![
            ("@CardID", self.card_id.into()),
            ("@UserID", self.user_id.into()),
            ("@TemplateID", self.template_id.into()),
            ("@Place", self.place.into()),
            ("@Count", self.count.into()),
            ("@Attack", self.attack.into()),
            ("@Defence", self.defence.into()),
            ("@Agility", self.agility.into()),
            ("@Luck", self.luck.into()),
            ("@Guard", self.guard.into()),
            ("@Damage", self.damage.into()),
            ("@Level", self.level.into()),
            ("@CardGP", self.card_gp.into()),
            ("@AttackReset", self.attack_reset.into()),
            ("@DefenceReset", self.defence_reset.into()),
            ("@AgilityReset", self.agility_reset.into()),
            ("@LuckReset", self.luck_reset.into()),
            ("@isFirstGet", self.is_first_get.into()),
        ]
    }
}

/// Where the inventory's 216s go: the owner's client and id.
pub struct Sink<'a> {
    pub c: &'a ClientHandle,
    pub uid: i32,
}

/// CardInventory.
#[derive(Debug)]
pub struct CardBag {
    cards: Vec<Option<Card>>,
    /// list_0: removed cards, updated (Place -1) by the next save.
    removed: Vec<Card>,
    changed: Vec<i32>,
    /// _location (BeginChanges depth). CardDataHandler's early returns leave it raised.
    location: i32,
    /// GamePlayer.CardResetTempProp: TemplateID -> the 4 rolled reset values.
    pub reset_temp: HashMap<i32, [i32; 4]>,
}

impl Default for CardBag {
    fn default() -> Self {
        CardBag { cards: vec![None; CAPACITY as usize], removed: Vec::new(), changed: Vec::new(), location: 0, reset_temp: HashMap::new() }
    }
}

impl CardBag {
    pub fn get(&self, slot: i32) -> Option<&Card> {
        if (0..CAPACITY).contains(&slot) {
            self.cards[slot as usize].as_ref()
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, slot: i32) -> Option<&mut Card> {
        if (0..CAPACITY).contains(&slot) {
            self.cards[slot as usize].as_mut()
        } else {
            None
        }
    }

    /// GetCards(0, 4).
    pub fn equipped(&self) -> impl Iterator<Item = &Card> {
        self.cards[..5].iter().flatten()
    }

    pub fn begin_changes(&mut self) {
        self.location += 1;
    }

    pub fn commit_changes(&mut self, s: &Sink) {
        self.location -= 1;
        if self.location < 0 {
            tracing::error!("Inventory changes counter is bellow zero (forgot to use BeginChanges?)!");
            self.location = 0;
        }
        if self.location <= 0 && !self.changed.is_empty() {
            self.update_changed_places(s);
        }
    }

    fn on_place_changed(&mut self, s: &Sink, place: i32) {
        if !self.changed.contains(&place) {
            self.changed.push(place);
        }
        if self.location <= 0 && !self.changed.is_empty() {
            self.update_changed_places(s);
        }
    }

    /// CardInventory.UpdateChangedPlaces: SendUpdateCardData(bag, changed) (216).
    fn update_changed_places(&mut self, s: &Sink) {
        let mut p = Packet::with_client(216, s.uid);
        p.write_int(s.uid);
        p.write_int(self.changed.len() as i32);
        for &slot in &self.changed {
            p.write_int(slot);
            match self.get(slot).filter(|c| c.template_id != 0) {
                Some(c) => c.write(&mut p),
                None => p.write_bool(false),
            }
        }
        s.c.send(&mut p);
        self.changed.clear();
    }

    /// UpdateCard(card): OnPlaceChanged(card.Place).
    pub fn update_card(&mut self, s: &Sink, place: i32) {
        self.on_place_changed(s, place);
    }

    pub fn find_first_empty_slot(&self, min: i32) -> i32 {
        if min >= CAPACITY {
            return -1;
        }
        (min.max(0)..CAPACITY).find(|&i| self.cards[i as usize].is_none()).unwrap_or(-1)
    }

    /// GetItemByTemplateID(minSlot, templateId): its place.
    pub fn place_by_template(&self, min: i32, template_id: i32) -> Option<i32> {
        (min.max(0)..CAPACITY).find(|&i| self.cards[i as usize].as_ref().map(|c| c.template_id == template_id).unwrap_or(false))
    }

    /// CardInventory.AddCardTo: also sets UserID.
    pub fn add_card_to(&mut self, s: &Sink, mut card: Card, place: i32) -> bool {
        if !(0..CAPACITY).contains(&place) || self.cards[place as usize].is_some() {
            return false;
        }
        card.place = place;
        card.user_id = s.uid;
        card.dirty = true;
        self.cards[place as usize] = Some(card);
        self.on_place_changed(s, place);
        true
    }

    /// CardInventory.RemoveCardAt / RemoveCard: into the removed list with Place -1.
    pub fn remove_card_at(&mut self, s: &Sink, place: i32) -> bool {
        let Some(mut card) = self.get(place).cloned() else { return false };
        self.cards[place as usize] = None;
        self.on_place_changed(s, place);
        card.place = -1;
        card.dirty = true;
        self.removed.push(card);
        true
    }

    /// MoveCard: StackCards (same template: counts added, the source removed) or ExchangeCards,
    /// then both places in one 216.
    pub fn move_card(&mut self, s: &Sink, from: i32, to: i32) -> bool {
        if !(0..CAPACITY).contains(&from) || !(0..CAPACITY).contains(&to) {
            return false;
        }
        let stack = match (self.get(from), self.get(to)) {
            (Some(a), Some(b)) => a.template_id == b.template_id,
            _ => false,
        };
        if stack {
            let n = self.get(from).map(|c| c.count).unwrap_or(0);
            if let Some(b) = self.get_mut(to) {
                b.count += n;
                b.dirty = true;
            }
            self.remove_card_at(s, from);
        } else {
            self.cards.swap(from as usize, to as usize);
            for p in [from, to] {
                if let Some(c) = self.get_mut(p) {
                    c.place = p;
                    c.dirty = true;
                }
            }
        }
        self.begin_changes();
        self.on_place_changed(s, from);
        self.on_place_changed(s, to);
        self.commit_changes(s);
        true
    }

    /// CardInventory.AddCard(templateId, count): onto the bag card of that template, else a new
    /// card in the first empty slot from 5 (lost when the bag is full).
    pub fn add_card(&mut self, s: &Sink, template_id: i32, count: i32) -> bool {
        match self.place_by_template(BEGIN_SLOT, template_id) {
            Some(p) => {
                if let Some(c) = self.get_mut(p) {
                    c.count += count;
                    c.dirty = true;
                }
                self.update_card(s, p);
                true
            }
            None => {
                let place = self.find_first_empty_slot(BEGIN_SLOT);
                self.add_card_to(s, Card::new(s.uid, template_id, count), place)
            }
        }
    }

    /// CardInventory.IsCardEquip.
    pub fn is_card_equip(&self, template_id: i32) -> bool {
        self.equipped().any(|c| c.template_id == template_id)
    }

    /// GetCardEquip(templateId): its slot among 0-4.
    pub fn card_equip_place(&self, template_id: i32) -> Option<i32> {
        (0..5).find(|&i| self.cards[i as usize].as_ref().map(|c| c.template_id == template_id).unwrap_or(false))
    }

    /// FindPlaceByTamplateId(minSlot, maxSlot, templateId) (maxSlot excluded).
    fn place_in(&self, min: i32, max: i32, template_id: i32) -> i32 {
        (min..max).find(|&i| self.cards[i as usize].as_ref().map(|c| c.template_id == template_id).unwrap_or(false)).unwrap_or(-1)
    }

    /// SuitCardEquip(0, 4, templateId): the template is in slots 0-3 (FindPlaceByTamplateId's
    /// maxSlot 4 is excluded, so slot 4 never counts).
    pub fn suit_card_equip(&self, template_id: i32) -> bool {
        (0..=4).contains(&self.place_in(0, 4, template_id))
    }

    /// MissionEquipCard: every level range adds 1, so the number of equipped cards.
    pub fn mission_equip_card(&self) -> i32 {
        self.cards[..5].iter().flatten().filter(|c| (0..=30).contains(&c.level)).count() as i32
    }
}

/// CardMgr: SP_Get_CardUpdateCondiction (Level -> row, first wins) and SP_Get_CardUpdateInfo.
#[derive(Default)]
pub struct CardTables {
    pub conditions: HashMap<i32, CardCondition>,
    /// (Id, Level) -> (Attack, Defend, Agility, Lucky, Damage, Guard), the first row wins.
    pub updates: HashMap<(i32, i32), [i32; 6]>,
}

#[derive(Clone, Copy, Debug)]
pub struct CardCondition {
    pub level: i32,
    pub exp: i32,
    pub min_exp: i32,
    pub max_exp: i32,
    pub update_card_count: i32,
    pub reset_card_count: i32,
    pub reset_money: i32,
}

impl CardTables {
    pub fn from_rows(conds: Vec<R>, infos: Vec<R>) -> CardTables {
        let mut t = CardTables::default();
        for r in conds {
            let c = CardCondition {
                level: r.i32("Level"),
                exp: r.i32("Exp"),
                min_exp: r.i32("MinExp"),
                max_exp: r.i32("MaxExp"),
                update_card_count: r.i32("UpdateCardCount"),
                reset_card_count: r.i32("ResetCardCount"),
                reset_money: r.i32("ResetMoney"),
            };
            t.conditions.entry(c.level).or_insert(c);
        }
        for r in infos {
            t.updates.entry((r.i32("Id"), r.i32("Level"))).or_insert([
                r.i32("Attack"),
                r.i32("Defend"),
                r.i32("Agility"),
                r.i32("Lucky"),
                r.i32("Damage"),
                r.i32("Guard"),
            ]);
        }
        t
    }

    /// CardMgr.MaxLevel: the number of condition levels.
    pub fn max_level(&self) -> i32 {
        self.conditions.len() as i32
    }
}

/// CardInventory.LoadFromDatabase: SP_GetSingleUserCard, AddCardTo each card's Place (a second
/// card of a place is dropped), one 216 for all of them.
pub async fn load(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let s = Sink { c, uid: d.id() };
    let rows = crate::player::rows(world, DbName::Player, "SP_GetSingleUserCard", &[("@UserID", s.uid.into())]).await;
    d.card_bag.begin_changes();
    for r in &rows {
        let card = Card::from_row(r);
        let place = card.place;
        d.card_bag.add_card_to(&s, card, place);
    }
    d.card_bag.commit_changes(&s);
}

/// CardInventory.SaveToDatabase.
pub async fn save(world: &World, d: &mut PlayerData) {
    for card in d.card_bag.cards.iter_mut().flatten().filter(|c| c.dirty) {
        if card.card_id > 0 {
            if let Err(e) = world.db.call(DbName::Player, "SP_UpdateUserCard", &card.params()).await {
                tracing::error!("SP_UpdateUserCard: {e:#}");
            }
        } else if card.card_id == 0 && card.place != -1 {
            match world.db.call(DbName::Player, "SP_UserCard_Add", &card.params()).await {
                Ok(r) => {
                    card.card_id = r.out_i32("CardID").unwrap_or(0);
                    card.dirty = false;
                }
                Err(e) => tracing::error!("SP_UserCard_Add: {e:#}"),
            }
        }
    }
    for card in std::mem::take(&mut d.card_bag.removed) {
        if card.card_id > 0 {
            if let Err(e) = world.db.call(DbName::Player, "SP_UpdateUserCard", &card.params()).await {
                tracing::error!("SP_UpdateUserCard: {e:#}");
            }
        }
    }
}

/// GamePlayer.OnEquipCardEvent -> the MissionEquipCard* record conditions.
fn on_equip_card(c: &ClientHandle, d: &mut PlayerData) {
    crate::achievement::fire_local(c, d, crate::quest::Ev::EquipCard);
}

/// RandomSafe.Next(min, max): 1-49 draws, the last one kept.
fn safe_next(world: &World, min: i32, max: i32) -> i32 {
    let n = world.rand_range(1, 50);
    let mut v = max - 1;
    for _ in 0..n {
        v = world.rand_range(min, max);
    }
    v
}

/// RandomSafe.NextSmallValue.
fn next_small_value(world: &World, min: i32, max: i32) -> i32 {
    let v = (safe_next(world, min, max) - max).abs();
    v.clamp(min, max.max(min))
}

/// CardDataHandler (216): `int cmd`, then its fields. Every call reads SP_Users_Items_Card_Equip
/// (unused) and runs inside BeginChanges; the early returns never commit.
pub async fn card_data(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let cmd = pkg.read_int()?;
    let uid = d.id();
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    let _ = crate::player::rows(world, DbName::Player, "SP_Users_Items_Card_Equip", &[("@UserID", uid.into())]).await;
    d.card_bag.begin_changes();
    let s = Sink { c: client, uid };
    match cmd {
        0 => {
            let slot = pkg.read_int()?;
            let place = pkg.read_int()?;
            if slot == place && slot >= 5 {
                return Ok(());
            }
            if (slot < 5 && place >= 5) || (slot == place && slot < 5) {
                d.card_bag.remove_card_at(&s, slot);
                props::update_player_properties(world, client, d).await;
            } else if slot >= 5 && place < 5 {
                if let Some(card) = d.card_bag.get(slot).cloned() {
                    if !d.card_bag.is_card_equip(card.template_id) {
                        d.card_bag.remove_card_at(&s, place);
                        let mut eq = card.clone_card();
                        eq.count = 0;
                        d.card_bag.add_card_to(&s, eq, place);
                        on_equip_card(client, d);
                        props::update_player_properties(world, client, d).await;
                    } else {
                        out::send_message(client, 0, &tr("CardDataHander.Msg12"));
                    }
                }
            } else {
                d.card_bag.move_card(&s, slot, place);
            }
        }
        1 => {
            // a free 314101 card (Count -1) at any empty place
            let place = pkg.read_int()?;
            let card = Card { count: -1, user_id: uid, place, template_id: 314101, is_first_get: true, dirty: true, ..Default::default() };
            d.card_bag.add_card_to(&s, card, place);
        }
        2 => {
            let slot = pkg.read_int()?;
            let count = pkg.read_int()?;
            let Some(item) = d.equip.get(slot).cloned() else {
                out::send_message(client, 0, &tr("CardDataHander.Msg13"));
                d.card_bag.commit_changes(&s);
                return Ok(());
            };
            if count <= 0 || count > item.count {
                out::send_message(client, 0, &tr("CardDataHander.Msg13"));
                return Ok(());
            }
            let property = item.template.map(|t| t.property5).unwrap_or(0);
            if world.template(property).map(|t| t.category_id != 26).unwrap_or(true) {
                out::send_message(client, 0, &tr("CardDataHander.Msg13"));
                return Ok(());
            }
            // the whole stack goes (not `count`); its Count is unchanged when it is removed
            d.equip.remove_count_from_stack(slot, item.count);
            crate::bag::commit_bag(world, client, d, 0).await;
            let mut n = item.count;
            for _ in 0..item.count {
                n += world.rand_range(1, 3);
            }
            d.card_bag.add_card(&s, property, n);
        }
        3 => {
            let slot = pkg.read_int()?;
            if slot < 5 {
                return Ok(());
            }
            if d.card_bag.get(slot).is_some() {
                upgrade(world, client, d, slot).await;
            }
        }
        4 => {
            pkg.read_int()?;
            pkg.read_int()?;
        }
        _ => {}
    }
    let s = Sink { c: client, uid };
    d.card_bag.commit_changes(&s);
    Ok(())
}

/// CardDataHandler cmd 3: spend the card's count on as many levels as it covers.
async fn upgrade(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, slot: i32) {
    let uid = d.id();
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    let max = world.tables.cards.max_level();
    let Some(mut card) = d.card_bag.get(slot).cloned() else { return };
    if card.level >= max {
        out::send_message(client, 0, &tr("CardDataHander.Msg14"));
        return;
    }
    let mut used = false;
    let mut levelled = false;
    while card.level < max {
        let Some(cond) = world.tables.cards.conditions.get(&(card.level + 1)).copied() else { break };
        if card.count < cond.update_card_count {
            break;
        }
        used = true;
        card.count -= cond.update_card_count;
        card.card_gp += world.rand_range(cond.min_exp, cond.max_exp);
        if card.card_gp >= cond.exp {
            let Some(u) = world.tables.cards.updates.get(&(card.template_id, cond.level)).copied() else {
                println!("cardUpInfo is null - {} - {} - exp: {}", card.template_id, cond.level, cond.exp);
                break;
            };
            card.level += 1;
            card.attack += u[0];
            card.defence += u[1];
            card.agility += u[2];
            card.luck += u[3];
            card.damage += u[4];
            card.guard += u[5];
            levelled = true;
        }
    }
    card.dirty = true;
    if let Some(c) = d.card_bag.get_mut(slot) {
        *c = card.clone();
    }
    if !used {
        out::send_message(client, 0, &tr("CardDataHander.Msg15"));
        return;
    }
    let s = Sink { c: client, uid };
    if levelled {
        if let Some(p) = d.card_bag.card_equip_place(card.template_id) {
            if let Some(eq) = d.card_bag.get_mut(p) {
                eq.copy_prop(&card);
            }
            d.card_bag.update_card(&s, p);
            props::update_player_properties(world, client, d).await;
            on_equip_card(client, d);
        }
    }
    let s = Sink { c: client, uid };
    d.card_bag.update_card(&s, slot);
}

/// CardResetHandler (196): `int type, int slot`. Type 0 rolls 4 reset values (paid with
/// ResetCardCount cards, else ResetMoney) and shows them (196 [4, ...]); another type applies
/// the last roll.
pub async fn card_reset(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let t = pkg.read_int()?;
    let slot = pkg.read_int()?;
    let uid = d.id();
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    let _ = crate::player::rows(world, DbName::Player, "SP_Users_Items_Card_Equip", &[("@UserID", uid.into())]).await;
    if slot < 5 {
        return Ok(());
    }
    let Some(card) = d.card_bag.get(slot).cloned() else { return Ok(()) };
    let s = Sink { c: client, uid };
    if t == 0 {
        let cond = world.tables.cards.conditions.get(&card.level).copied().filter(|c| c.reset_card_count > 0);
        let Some(cond) = cond else {
            out::send_message(client, 0, &tr("GameServer.CardReset.Msg3"));
            return Ok(());
        };
        let mut paid = false;
        if card.count >= cond.reset_card_count {
            paid = true;
            if let Some(c) = d.card_bag.get_mut(slot) {
                c.count -= cond.reset_card_count;
                c.dirty = true;
            }
            d.card_bag.update_card(&s, slot);
        } else if crate::shop::remove_money(world, client, d, cond.reset_money).await > 0 {
            paid = true;
        }
        if !paid {
            out::send_message(client, 0, &tr("GameServer.CardReset.Msg2"));
            return Ok(());
        }
        let always_max = world.prop("CardResetAlwaysMax").map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(false);
        let mut a = [0i32; 4];
        for v in a.iter_mut() {
            *v = if always_max {
                39
            } else {
                let inner = next_small_value(world, 6, 50);
                next_small_value(world, 5, inner)
            };
        }
        d.card_bag.reset_temp.insert(card.template_id, a);
        let mut p = Packet::new(196);
        p.write_int(4);
        p.write_int(card.attack + a[0]);
        p.write_int(card.defence + a[1]);
        p.write_int(card.agility + a[2]);
        p.write_int(card.luck + a[3]);
        client.send(&mut p);
    } else if let Some(a) = d.card_bag.reset_temp.get(&card.template_id).copied() {
        let mut card = card;
        if let Some(c) = d.card_bag.get_mut(slot) {
            c.attack_reset = a[0];
            c.defence_reset = a[1];
            c.agility_reset = a[2];
            c.luck_reset = a[3];
            c.dirty = true;
            card = c.clone();
        }
        if let Some(p) = d.card_bag.card_equip_place(card.template_id) {
            if let Some(eq) = d.card_bag.get_mut(p) {
                eq.copy_prop(&card);
            }
            d.card_bag.update_card(&s, p);
            props::update_player_properties(world, client, d).await;
        }
        let s = Sink { c: client, uid };
        d.card_bag.update_card(&s, slot);
        d.card_bag.reset_temp.remove(&card.template_id);
        out::send_message(client, 0, &tr("GameServer.CardReset.Msg1"));
    }
    Ok(())
}

/// SendUpdateCardData(PlayerInfo, cards): 216 with the given cards (slot = their Place).
fn send_cards(c: &ClientHandle, player_id: i32, cards: &[Card]) {
    let mut p = Packet::with_client(216, player_id);
    p.write_int(player_id);
    p.write_int(cards.len() as i32);
    for card in cards {
        p.write_int(card.place);
        card.write(&mut p);
    }
    c.send(&mut p);
}

/// GetPlayerCardHandler (18): `int id`: the equipped cards of an online player (slots 0-4), else
/// SP_Users_Items_Card_Equip, when the player exists.
pub async fn get_player_card(world: &World, client: &Arc<ClientHandle>, me: &crate::player::GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let id = pkg.read_int()?;
    let online = if id == me.id { client.player() } else { world.client_of(id).and_then(|c| c.player()) };
    let cards: Option<Vec<Card>> = match online {
        Some(pl) => pl.data.lock().await.as_ref().map(|d| d.card_bag.equipped().cloned().collect()),
        None => {
            let exists = !crate::player::rows(world, DbName::Player, "SP_Users_SingleByUserID", &[("@UserID", id.into())]).await.is_empty();
            let list: Vec<Card> = crate::player::rows(world, DbName::Player, "SP_Users_Items_Card_Equip", &[("@UserID", id.into())])
                .await
                .iter()
                .map(Card::from_row)
                .collect();
            exists.then_some(list)
        }
    };
    if let Some(cards) = cards {
        send_cards(client, id, &cards);
    }
    Ok(())
}

/// OpenAllCardBoxHandler (204): every caddy bag item is removed and gives 1-2 cards of its
/// Property5 template.
pub async fn open_all_card_box(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) -> anyhow::Result<()> {
    let uid = d.id();
    for i in 0..d.caddy.capacity {
        let Some(item) = d.caddy.get(i).cloned() else { continue };
        d.caddy.remove_at(i);
        crate::bag::commit_bag(world, client, d, 5).await;
        let property = item.template.map(|t| t.property5).unwrap_or(0);
        let n = world.rand_range(1, 3);
        let s = Sink { c: client, uid };
        d.card_bag.add_card(&s, property, n);
        let name = item.template.map(|t| t.name.clone()).unwrap_or_default();
        out::send_message(client, 0, &format!("Bạn vừa mở {name} và nhận được {n} thẻ bài."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suit_and_mission() {
        let mut b = CardBag::default();
        for (i, t) in [314101, 314102, 314103].iter().enumerate() {
            b.cards[i] = Some(Card { template_id: *t, place: i as i32, ..Default::default() });
        }
        assert!(b.suit_card_equip(314103));
        assert_eq!(b.mission_equip_card(), 3);
        b.cards[2] = None;
        b.cards[4] = Some(Card { template_id: 314103, place: 4, ..Default::default() });
        // slot 4 is outside FindPlaceByTamplateId(0, 4, ...)
        assert!(!b.suit_card_equip(314103));
    }
}
