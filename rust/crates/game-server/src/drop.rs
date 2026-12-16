//! Game.Logic DropInventory / Bussiness DropMgr as Road uses them (GamePlayer.CopyDrop).
//! The Fighting server has its own port in game-logic (`drop_inventory.rs`); this one draws from
//! `World::rand` and builds Road `ItemInfo`s.
//!
//! DropInfoMgr.CanDrop (the Center's macro drop limits, packet 178) is not ported: every item
//! can drop, as when DropInfoMgr.DropInfo has no row for the template.

use std::collections::HashMap;

use crate::item::ItemInfo;
use crate::world::World;

/// eDropType values used here.
pub const DROP_COPY: i32 = 5;

/// SP_Drop_Condiction_All row.
#[derive(Clone, Debug)]
pub struct DropCond {
    pub drop_id: i32,
    pub condiction_type: i32,
    pub para1: String,
    pub para2: String,
}

/// SP_Drop_Item_All row.
#[derive(Clone, Debug)]
pub struct DropItem {
    pub item_id: i32,
    pub value_date: i32,
    pub is_bind: bool,
    pub random: i32,
    pub begin_data: i32,
    pub end_data: i32,
}

#[derive(Default)]
pub struct DropTables {
    pub conds: Vec<DropCond>,
    pub items: HashMap<i32, Vec<DropItem>>,
}

impl DropTables {
    /// DropMgr.ReLoad: the items of each condition's DropId (in SP order). A DropId used by two
    /// conditions makes Dictionary.Add throw: the reload fails and no item can drop.
    pub fn from_rows(conds: Vec<ddt_core::R>, items: Vec<ddt_core::R>) -> DropTables {
        let conds: Vec<DropCond> = conds
            .iter()
            .map(|r| DropCond { drop_id: r.i32("DropID"), condiction_type: r.i32("CondictionType"), para1: r.str("Para1"), para2: r.str("Para2") })
            .collect();
        let all: Vec<(i32, DropItem)> = items
            .iter()
            .map(|r| {
                (
                    r.i32("DropId"),
                    DropItem {
                        item_id: r.i32("ItemId"),
                        value_date: r.i32("ValueDate"),
                        is_bind: r.bool("IsBind"),
                        random: r.i32("Random"),
                        begin_data: r.i32("BeginData"),
                        end_data: r.i32("EndData"),
                    },
                )
            })
            .collect();
        let mut map: HashMap<i32, Vec<DropItem>> = HashMap::new();
        for c in &conds {
            if map.contains_key(&c.drop_id) {
                tracing::error!("DropMgr: duplicate DropId {}", c.drop_id);
                return DropTables { conds, items: HashMap::new() };
            }
            map.insert(c.drop_id, all.iter().filter(|x| x.0 == c.drop_id).map(|x| x.1.clone()).collect());
        }
        DropTables { conds, items: map }
    }

    /// DropMgr.FindCondiction: the first condition of the type whose Para1 / Para2 contain
    /// ",para1," / ",para2,".
    pub fn find_condiction(&self, type_: i32, para1: &str, para2: &str) -> i32 {
        let s1 = format!(",{para1},");
        let s2 = format!(",{para2},");
        self.conds
            .iter()
            .find(|c| c.condiction_type == type_ && c.para1.contains(&s1) && c.para2.contains(&s2))
            .map(|c| c.drop_id)
            .unwrap_or(0)
    }
}

/// DropInventory.GetRandomUnrepeatArray.
fn random_unrepeat(world: &World, min: i32, max: i32, count: i32) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    while (out.len() as i32) < count {
        let n = world.rand_range(min, max + 1);
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// DropInventory.GetDropItems: one item among those whose Random is at least a draw below the
/// highest Random, its count drawn in [BeginData, EndData).
fn get_drop_items(world: &World, type_: i32, drop_id: i32) -> Option<Vec<ItemInfo>> {
    if drop_id == 0 {
        return None;
    }
    let list = world.tables.drops.items.get(&drop_id).map(|v| v.as_slice()).unwrap_or(&[]);
    // list.Max() on an empty list throws: caught, "Drop Error"
    let Some(max) = list.iter().map(|s| s.random).max() else {
        tracing::error!("Drop Error：{type_} dropId {drop_id}");
        return None;
    };
    let max_round = world.rand(max);
    let source: Vec<&DropItem> = list.iter().filter(|s| s.random >= max_round).collect();
    let n = source.len() as i32;
    if n == 0 {
        return None;
    }
    let mut out = Vec::new();
    for i in random_unrepeat(world, 0, n - 1, 1.min(n)) {
        let d = source[i as usize];
        let count = world.rand_range(d.begin_data, d.end_data);
        let Some(t) = world.template(d.item_id) else { continue };
        let mut item = ItemInfo::create_from_template(t, count, 101);
        item.is_binds = d.is_bind;
        item.valid_date = if d.value_date > 999 { 365 } else { d.value_date };
        out.push(item);
    }
    Some(out)
}

/// DropInventory.CopyDrop(copyId, user) (GamePlayer.CopyDrop(SessionId, missionInfoId) passes
/// them as (missionInfoId, SessionId)). None when nothing drops (C# leaves the list null).
pub fn copy_drop(world: &World, copy_id: i32, user: i32) -> Option<Vec<ItemInfo>> {
    let drop_id = world.tables.drops.find_condiction(DROP_COPY, &copy_id.to_string(), &user.to_string());
    if drop_id > 0 {
        return get_drop_items(world, DROP_COPY, drop_id);
    }
    None
}

/// eDropType.Trminhpc.
const DROP_TRMINHPC: i32 = 13;

/// DropInventory.GetPetDrop(copyId, user) (GetDropPets): Some(list) when the drop runs, the list
/// None when its pet template is missing (C# hands back null); None when there is no drop.
pub fn pet_drop(world: &World, copy_id: i32, user: i32) -> Option<Option<Vec<i32>>> {
    let drop_id = world.tables.drops.find_condiction(DROP_TRMINHPC, &copy_id.to_string(), &user.to_string());
    if drop_id <= 0 {
        return None;
    }
    let list = world.tables.drops.items.get(&drop_id).map(|v| v.as_slice()).unwrap_or(&[]);
    let Some(max) = list.iter().map(|s| s.random).max() else {
        tracing::error!("Drop Error：{DROP_TRMINHPC} @ empty drop {drop_id}");
        return None;
    };
    let max_round = world.rand(max);
    let filt: Vec<&DropItem> = list.iter().filter(|s| s.random >= max_round).collect();
    let n = filt.len() as i32;
    if n == 0 {
        return None;
    }
    let mut out: Option<Vec<i32>> = None;
    for i in random_unrepeat(world, 0, n - 1, 1.min(n)) {
        let d = filt[i as usize];
        let _count = world.rand_range(d.begin_data, d.end_data);
        if world.tables.pets.templates.contains_key(&d.item_id) {
            out.get_or_insert_with(Vec::new).push(d.item_id);
        }
    }
    Some(out)
}
