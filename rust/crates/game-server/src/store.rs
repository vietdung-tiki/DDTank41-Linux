//! Store (blacksmith) handlers: Game.Server/Packets/Client and the managers they use
//! (StrengthenMgr, FusionMgr).
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 59 | ItemStrengthenHandler | full; the consortia smithy bonus (ConsortiaMgr) and the quest hook are not ported |
//! | 58 | ItemComposeHandler | full; consortia bonus and quest hook not ported |
//! | 78 | ItemFusionHandler (+ 76 preview) | full; quest hook not ported |
//! | 77 | ItemOverdueHandler | full |
//! | 79 | StoreItemHandler | reads only (the C# does nothing) |
//! | 122 | StoreClearItemHandler | full (ClearStoreBag, also run at login) |
//!
//! None of these handlers opens Begin/CommitChanges: every bag operation sends its GRID_GOODS at
//! once, so each one is committed right after it.

use std::sync::Arc;

use ddt_core::packet::Packet;

use crate::bag::{commit_bag, remove_gold, tr, MSG_ERROR, MSG_NORMAL, STORE};
use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::mail;
use crate::player::PlayerData;
use crate::world::World;
use crate::{out, props, save};

const MSG_GM_NOTICE: i32 = 0;
const MSG_CHAT_NORMAL: i32 = 2;

/// StrengthenMgr.RateItems.
const RATE_ITEMS: [f64; 6] = [0.75, 3.0, 12.0, 48.0, 240.0, 768.0];
/// StrengthenMgr.VIPStrengthenEx.
const VIP_STRENGTHEN_EX: f64 = 0.3;
/// ItemComposeHandler.composeRate.
const COMPOSE_RATE: [f64; 5] = [0.8, 0.5, 0.3, 0.1, 0.05];

fn bag_locked(d: &PlayerData) -> bool {
    // HasBagPassword && IsLocked (IsLocked starts true; the unlock handler is not ported)
    !d.row.str("PasswordTwo").is_empty()
}

fn is_player_warrior(d: &PlayerData) -> bool {
    d.extra.row.as_ref().map(|r| r.i32("coupleBossBoxNum")).unwrap_or(0) == 9
}

fn prop_bool(world: &World, name: &str) -> bool {
    world.prop(name).map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(false)
}

/// The answer packet C# builds with packet.Clone() + ClearContext().
fn clone_clear(pkg: &Packet) -> Packet {
    let mut p = pkg.clone();
    p.clear_context();
    p
}

/// StrengthenMgr.GetNeedRate: the Rock column of level StrengthenLevel + 1 for the category.
/// None where the C# throws (no row for that level and a strengthenable category).
fn need_rate(world: &World, item: &ItemInfo) -> Option<i32> {
    let info = world.tables.strengthens.get(&(item.strengthen_level + 1));
    let col = match item.category() {
        5 => 2,
        1 => 1,
        17 => 3,
        7 => 0,
        _ => return Some(0),
    };
    info.map(|r| r[col])
}

/// ItemStrengthenHandler (59).
pub async fn strengthen(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut resp = clone_clear(pkg);
    let is_consortia = pkg.read_bool()?;
    let Some(item) = d.store.get(5).filter(|i| i.template.map(|t| t.can_strengthen).unwrap_or(false) && i.count == 1).cloned() else {
        out::send_message(client, MSG_GM_NOTICE, &tr(world, "ItemStrengthenHandler.Success", &[]));
        return Ok(());
    };
    let mut is_binds = item.is_binds;
    let mut probability = 0.0f64;
    let mut num2 = 0.0f64;
    let mut num3 = 0.0f64;
    let mut num4 = 0.0f64;
    let mut stones = 0;
    let mut any_binds = false;
    for slot in 0..3 {
        if let Some(s) = d.store.get(slot) {
            let t = s.template.unwrap();
            if t.category_id == 11 && (t.property1 == 2 || t.property1 == 35) {
                let Some(r) = usize::try_from(t.level - 1).ok().and_then(|i| RATE_ITEMS.get(i)) else {
                    tracing::error!("ItemStrengthen: stone level {} out of RateItems", t.level);
                    return Ok(());
                };
                stones += 1;
                probability += r;
            }
            any_binds |= s.is_binds;
        }
    }
    let mut luck = false;
    if let Some(l) = d.store.get(4) {
        let t = l.template.unwrap();
        if t.category_id == 11 && t.property1 == 3 {
            num2 += probability + (t.property2 / 100) as f64;
            any_binds |= l.is_binds;
            luck = true;
        }
    }
    let _ = luck;
    let mut is_god = false;
    if let Some(g) = d.store.get(3) {
        let t = g.template.unwrap();
        if t.category_id == 11 && t.property1 == 7 {
            is_god = true;
            any_binds |= g.is_binds;
        }
    }
    let Some(need) = need_rate(world, &item) else {
        tracing::error!("ItemStrengthen: no strengthen row for level {}", item.strengthen_level + 1);
        return Ok(());
    };
    let num5 = probability * 100.0 / need as f64;
    let num6 = num2 * 100.0 / need as f64;
    if any_binds {
        is_binds = true;
    }
    if is_consortia {
        // ConsortiaMgr / GetConsortiaEuqipRiches: not ported, handled as "no guild"
        tracing::warn!("ItemStrengthen: consortia smithy bonus not ported");
        out::send_message(client, MSG_GM_NOTICE, &tr(world, "ItemStrengthenHandler.Fail", &[]));
    }
    if d.row.i32("typeVIP") > 0 {
        num3 += VIP_STRENGTHEN_EX * num5;
    }
    if stones < 1 {
        let m = format!("{}1{}", tr(world, "ItemStrengthenHandler.Content1", &[]), tr(world, "ItemStrengthenHandler.Content2", &[]));
        out::send_message(client, MSG_GM_NOTICE, &m);
        return Ok(());
    }
    // ClearBag: every store item removed (one GRID_GOODS)
    for slot in d.store.begin_slot..d.store.capacity {
        d.store.remove_at(slot);
    }
    commit_bag(world, client, d, STORE).await;
    let mut item = d.store.removed.iter().rev().find(|r| r.uid == item.uid).cloned().unwrap_or(item);
    item.strengthen_times += 1;
    item.is_binds = is_binds;
    item.dirty = true;
    let num7 = ((num5 + num6 + num4 + num3) * 100.0).floor();
    let _ = &mut num4;
    let mut num8 = world.rand_safe(0, 10000);
    if is_player_warrior(d) {
        num8 = 0;
    }
    let t = item.template.unwrap();
    if prop_bool(world, "StrengthenAlwaysSucceed") || num7 > num8 as f64 {
        resp.write_byte(0);
        resp.write_bool(true);
        item.strengthen_level += 1;
        if let Some(g) = world.tables.find_strengthen_goods(item.strengthen_level, item.template_id) {
            if t.category_id == 7 && g[crate::world::SG_GAIN] > item.template_id {
                if let Some(gt) = world.template(g[crate::world::SG_GAIN]) {
                    item = ItemInfo::clone_from_template(gt, &item);
                }
            }
        }
        item.open_hole();
        let (level, tid) = (item.strengthen_level, item.template_id);
        let cat = item.category();
        let item_id = item.item_id;
        let old_user = item.user_id;
        d.store.add_item_to(item, 5);
        crate::bag::commit_added(world, client, d, STORE, 5, old_user).await;
        crate::quest::fire(world, client, d, crate::quest::Ev::ItemStrengthen { category: cat, level });
        save::save_into_database(world, d).await;
        let item_id = d.store.get(5).map(|i| i.item_id).unwrap_or(item_id);
        if level >= 10 {
            let zone = world.config.server_name.clone();
            let m = tr(world, "ItemStrengthenHandler.congratulation", &[&zone, &d.row.str("NickName"), &tid, &level]);
            out::send_sys_notice(world, MSG_CHAT_NORMAL, &m, item_id, tid, None);
        }
        if cat == 7 {
            crate::player::update_event_condition(world, client, d, 2, level).await;
        }
    } else {
        resp.write_byte(1);
        resp.write_bool(false);
        let place_item;
        if !is_god {
            if t.level == 3 {
                if item.strengthen_level >= 5 {
                    item.strengthen_level -= 1;
                }
                if let Some(g) = world.tables.find_real_strengthen_goods(item.strengthen_level, item.template_id) {
                    if t.category_id == 7 && item.template_id != g[crate::world::SG_GAIN] {
                        if let Some(gt) = world.template(g[crate::world::SG_GAIN]) {
                            item = ItemInfo::clone_from_template(gt, &item);
                        }
                    }
                }
            } else {
                item.count -= 1;
            }
        }
        place_item = item;
        let old_user = place_item.user_id;
        d.store.add_item_to(place_item, 5);
        crate::bag::commit_added(world, client, d, STORE, 5, old_user).await;
        // OpenHole runs on the item after its GRID_GOODS went out
        if let Some(i) = d.store.items[5].as_mut() {
            i.open_hole();
        }
        save::save_into_database(world, d).await;
    }
    client.send(&mut resp);
    // item.Place < 31: the store slot 5 always is
    props::update_player_properties(world, client, d).await;
    Ok(())
}

/// ItemComposeHandler (58).
pub async fn compose(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut resp = Packet::with_client(58, d.id());
    let must_gold = world.prop_i32("PRICE_COMPOSE_GOLD");
    if bag_locked(d) {
        out::send_message(client, MSG_NORMAL, &tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    if d.row.i32("Gold") < must_gold {
        out::send_message(client, MSG_ERROR, &tr(world, "ItemComposeHandler.NoMoney", &[]));
        return Ok(());
    }
    let consortia = pkg.read_bool()?;
    let (Some(item), Some(stone)) = (d.store.get(1).cloned(), d.store.get(2).cloned()) else {
        out::send_message(client, MSG_ERROR, &tr(world, "ItemComposeHandler.Msg", &[]));
        return Ok(());
    };
    if stone.count <= 0 {
        out::send_message(client, MSG_ERROR, &tr(world, "ItemComposeHandler.Msg", &[]));
        return Ok(());
    }
    let (it, st) = (item.template.unwrap(), stone.template.unwrap());
    if !(it.can_compose && (it.category_id < 10 || (st.category_id == 11 && st.property1 == 1))) {
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemComposeHandler.Fail", &[]));
        return Ok(());
    }
    let mut is_binds = item.is_binds || stone.is_binds;
    let Some(rate) = usize::try_from(st.quality - 1).ok().and_then(|i| COMPOSE_RATE.get(i)) else {
        tracing::error!("ItemCompose: stone quality {} out of composeRate", st.quality);
        return Ok(());
    };
    let mut probability = rate * 100.0;
    // the slot-0 item stays "luck" even when it is no luck stone (it is consumed below)
    let luck = d.store.get(0).cloned();
    match &luck {
        Some(l) => {
            let lt = l.template.unwrap();
            if lt.category_id == 11 && lt.property1 == 3 {
                is_binds = is_binds || l.is_binds;
                probability += probability * lt.property2 as f64 / 100.0;
            }
        }
        None => probability += probability * 1.0 / 100.0,
    }
    if consortia {
        // ConsortiaMgr: not ported, handled as "no guild"
        tracing::warn!("ItemCompose: consortia smithy bonus not ported");
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemStrengthenHandler.Fail", &[]));
    }
    probability = (probability * 10.0).floor() / 10.0;
    let rand = world.rand(100);
    let mut result = false;
    let mut success = false;
    let p4 = st.property4;
    {
        let target = d.store.items[1].as_mut().unwrap();
        let field = match st.property3 {
            1 => Some(&mut target.attack_compose),
            2 => Some(&mut target.defend_compose),
            3 => Some(&mut target.agility_compose),
            4 => Some(&mut target.luck_compose),
            _ => None,
        };
        if let Some(f) = field {
            if p4 > *f {
                result = true;
                if probability > rand as f64 {
                    success = true;
                    *f = p4;
                }
            }
        }
        if result {
            target.is_binds = is_binds;
            target.dirty = true;
        }
    }
    if !result {
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemComposeHandler.NoLevel", &[]));
        return Ok(());
    }
    crate::quest::fire(world, client, d, crate::quest::Ev::ItemCompose { template_id: stone.template_id });
    d.store.remove_template(stone.template_id, 1);
    commit_bag(world, client, d, STORE).await;
    if let Some(l) = &luck {
        d.store.remove_template(l.template_id, 1);
        commit_bag(world, client, d, STORE).await;
    }
    remove_gold(client, d, must_gold);
    if let Some(p) = d.store.place_of(item.uid) {
        d.store.update_item(p);
        commit_bag(world, client, d, STORE).await;
    }
    resp.write_byte(if success { 0 } else { 1 });
    client.send(&mut resp);
    props::update_player_properties(world, client, d).await;
    Ok(())
}

/// FusionMgr.Fusion / FusionPreview: the template list GetGoodsbyFusionTypeandLevel gives for
/// levels Max+1, Max, Max+2 (missing ones skipped), and the two picks.
fn fusion_picks(
    world: &World,
    reward: i32,
    max_level: i32,
    total_rate: i32,
) -> (Option<&'static game_logic::data::item_template_info::ItemTemplateInfo>, Option<&'static game_logic::data::item_template_info::ItemTemplateInfo>) {
    let list: Vec<_> = [max_level + 1, max_level, max_level + 2].iter().filter_map(|&l| world.goods_by_fusion_type_and_level(reward, l)).collect();
    let ratio = |t: &game_logic::data::item_template_info::ItemTemplateInfo| total_rate as f64 / world.tmpl_i32(t.template_id, "FusionNeedRate") as f64;
    // OrderBy is stable: the first of equal ratios wins
    let mut max: Option<(&_, f64)> = None;
    let mut min: Option<(&_, f64)> = None;
    for t in &list {
        let r = ratio(t);
        if r <= 1.1 {
            if max.map(|(_, m)| r > m).unwrap_or(true) {
                max = Some((*t, r));
            }
        } else if min.map(|(_, m)| r < m).unwrap_or(true) {
            min = Some((*t, r));
        }
    }
    (max.map(|x| x.0), min.map(|x| x.0))
}

fn fusion_key(world: &World, items: &[ItemInfo]) -> String {
    let mut l: Vec<i32> = items.iter().map(|i| world.tmpl_i32(i.template_id, "FusionType")).collect();
    l.sort();
    l.iter().map(|x| x.to_string()).collect()
}

/// FusionMgr.Fusion: (reward template, result).
fn fusion(world: &World, items: &[ItemInfo], is_bind: &mut bool) -> (Option<&'static game_logic::data::item_template_info::ItemTemplateInfo>, bool) {
    let mut max_level = 0;
    let mut total_rate = 0;
    let mut num2 = 0;
    for i in items {
        let t = i.template.unwrap();
        max_level = max_level.max(t.level);
        total_rate += world.tmpl_i32(i.template_id, "FusionRate");
        num2 += world.tmpl_i32(i.template_id, "FusionNeedRate");
        if i.is_binds {
            *is_bind = true;
        }
    }
    let Some(&reward) = world.tables.fusions.get(&fusion_key(world, items)) else { return (None, false) };
    let (t2, t3) = fusion_picks(world, reward, max_level, total_rate);
    let mut result = false;
    let mut tmpl = None;
    let next = |max: i32| if max >= 0 { world.rand(max) } else { 0 };
    match (t2, t3) {
        (Some(a), None) => {
            tmpl = Some(a);
            if next(num2) < total_rate {
                result = true;
            }
        }
        (Some(a), Some(b)) => {
            let need = world.tmpl_i32(a.template_id, "FusionNeedRate") as f64;
            tmpl = if (100 * total_rate) as f64 / need > world.rand(100) as f64 { Some(a) } else { Some(b) };
            result = true;
        }
        (None, Some(b)) => {
            tmpl = Some(b);
            if next(num2) < total_rate {
                result = true;
            }
        }
        (None, None) => {}
    }
    if result {
        if let Some(t) = tmpl {
            if items.iter().any(|i| i.template_id == t.template_id) {
                result = false;
            }
        }
    }
    (tmpl, result)
}

/// FusionMgr.FusionPreview: (template id, rate) in Dictionary insertion order.
fn fusion_preview(world: &World, items: &[ItemInfo], is_bind: &mut bool) -> Vec<(i32, f64)> {
    let mut max_level = 0;
    let mut rate = 0;
    let mut need_rate = 0;
    for i in items {
        let t = i.template.unwrap();
        max_level = max_level.max(t.level);
        rate += world.tmpl_i32(i.template_id, "FusionRate");
        need_rate += world.tmpl_i32(i.template_id, "FusionNeedRate");
        if i.is_binds {
            *is_bind = true;
        }
    }
    let mut out = Vec::new();
    let Some(&reward) = world.tables.fusions.get(fusion_key(world, items).trim()) else { return out };
    let (tmax, tmin) = fusion_picks(world, reward, max_level, rate);
    let nr = |t: &game_logic::data::item_template_info::ItemTemplateInfo| world.tmpl_i32(t.template_id, "FusionNeedRate") as f64;
    match (tmax, tmin) {
        (Some(a), None) => out.push((a.template_id, (100 * rate) as f64 / need_rate as f64)),
        (Some(a), Some(b)) => {
            let total = if a.level - b.level == 2 { (100 * rate) as f64 * 0.6 / nr(a) } else { (100 * rate) as f64 / nr(a) };
            out.push((a.template_id, total));
            out.push((b.template_id, 100.0 - total));
        }
        (None, Some(b)) => out.push((b.template_id, (100 * rate) as f64 / need_rate as f64)),
        (None, None) => {}
    }
    out.retain(|(id, _)| !items.iter().any(|i| i.template_id == *id));
    out
}

/// Convert.ToInt32(double): banker's rounding (NaN/overflow throw in C#; clamped here).
fn to_int32(v: f64) -> i32 {
    let r = v.round_ties_even();
    if r.is_nan() {
        0
    } else {
        r.clamp(i32::MIN as f64, i32::MAX as f64) as i32
    }
}

/// ItemFusionHandler (78).
pub async fn fusion_handler(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let op = pkg.read_byte()?;
    if bag_locked(d) {
        out::send_message(client, MSG_NORMAL, &tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    let items: Vec<ItemInfo> = (1..=4).filter_map(|i| d.store.get(i).cloned()).collect();
    if items.len() >= 4 && items[1..4].iter().any(|i| i.template_id != items[0].template_id) {
        out::send_message(client, MSG_ERROR, &tr(world, "Tồn tại vật phẩm không cùng loại!", &[]));
        return Ok(());
    }
    let mut min_valid = i32::MAX;
    let mut min_valid_item = 0;
    if !items.is_empty() {
        if items.len() < 4 {
            // C#: Items[1..3] out of range in the MinValid loop (no answer)
            tracing::warn!("ItemFusion: {} items (IndexOutOfRange in C#)", items.len());
            return Ok(());
        }
        let mut valid: Vec<i32> = items.iter().map(|i| i.valid_date).collect();
        valid.sort();
        min_valid_item = if items.iter().all(|i| i.valid_date != 0) { valid[0] } else { valid[1] };
        min_valid = min_valid_item;
    }
    let mut is_bind = false;
    let (reward, result) = fusion(world, &items, &mut is_bind);
    if let Some(r) = reward {
        if r.category_id == 7 || r.category_id == 17 {
            min_valid = 7;
            is_bind = true;
        }
    }
    if items.len() != 4 {
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemFusionHandler.ItemNotEnough", &[]));
        return Ok(());
    }
    if op == 0 {
        let preview = fusion_preview(world, &items, &mut is_bind);
        if !preview.is_empty() {
            let mut p = Packet::with_client(76, d.id());
            p.write_int(preview.len() as i32);
            for (id, rate) in &preview {
                p.write_int(*id);
                p.write_int(min_valid);
                p.write_int(to_int32(*rate).clamp(0, 100));
            }
            p.write_bool(is_bind);
            client.send(&mut p);
        }
        return Ok(());
    }
    if d.row.i32("Gold") < 400 {
        out::send_message(client, MSG_ERROR, &tr(world, "ItemFusionHandler.NoMoney", &[]));
        return Ok(());
    }
    let Some(reward) = reward else {
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemFusionHandler.NoCondition", &[]));
        return Ok(());
    };
    if let Some(it0) = d.store.get(0).cloned() {
        let bt = crate::bag::item_bag_type(world, &it0);
        let begin = d.bag(bt).map(|b| b.begin_slot).unwrap_or(0);
        let slot = d.bag(bt).map(|b| b.find_first_empty_slot(begin)).unwrap_or(-1);
        if crate::bag::stack_to_another(d, STORE, 0, bt, crate::bag::Removal::TakeOut) || crate::bag::transfer(d, STORE, 0, bt, slot) {
            commit_bag(world, client, d, bt).await;
        } else {
            mail::send_items_to_mail(
                world,
                client,
                d,
                vec![it0],
                Some("Vật phẩm từ dung luyện thành công trả về thư do túi đầy"),
                Some("Vật phẩm dung luyện"),
                mail::MAIL_TYPE_STORE_CANEL,
            )
            .await;
            d.store.take_out_at(0);
        }
        commit_bag(world, client, d, STORE).await;
    }
    remove_gold(client, d, 400);
    for it in &items {
        if let Some(p) = d.store.place_of(it.uid) {
            if let Some(x) = d.store.items[p as usize].as_mut() {
                x.count -= 1;
                x.dirty = true;
            }
            d.store.update_item(p);
            commit_bag(world, client, d, STORE).await;
        }
    }
    if result {
        if crate::bag::template_bag_type(reward.category_id) == 0 {
            min_valid = min_valid_item;
        }
        let mut item = ItemInfo::create_from_template(reward, 1, 105);
        item.is_binds = is_bind;
        item.valid_date = min_valid;
        crate::quest::fire(world, client, d, crate::quest::Ev::ItemFusion { fusion_type: world.tmpl_i32(reward.template_id, "FusionType") });
        out::send_message(client, MSG_NORMAL, &format!("{}{}", tr(world, "ItemFusionHandler.Succeed1", &[]), reward.name));
        if matches!(reward.category_id, 7 | 8 | 9 | 14 | 16 | 17 | 35) {
            save::save_bag_of(world, d, 0).await;
            let zone = world.config.server_name.clone();
            let m = tr(world, "ItemFusionHandler.Notice", &[&zone, &d.row.str("NickName"), &item.template_id]);
            out::send_sys_notice(world, MSG_CHAT_NORMAL, &m, item.item_id, item.template_id, None);
            crate::shop::add_log(world, d, "Fusion", &format!("TemplateID: {}|Name: {}", item.template_id, reward.name)).await;
        }
        if let Err(item) = d.store.try_add_item_to(item, 0) {
            tracing::warn!("ItemFusion: store slot 0 busy, item {} -> mail", item.template_id);
            out::send_message(client, MSG_NORMAL, &tr(world, "ItemFusionHandler.NoPlace", &[]));
            crate::shop::add_log(world, d, "Error", &format!("ItemFusionError{}|TemplateID:{}", reward.name, item.template_id)).await;
            let name = mail::item_name(&item);
            let content = tr(world, "GameServer.Fustion.msg2", &[&name]);
            let title = tr(world, "GameServer.Fustion.Msg3", &[]);
            mail::send_items_to_mail(world, client, d, vec![item], Some(&content), Some(&title), mail::MAIL_TYPE_BUY_ITEM).await;
        } else {
            crate::bag::commit_added(world, client, d, STORE, 0, 0).await;
        }
        send_fusion_result(client, d.id(), true);
    } else {
        send_fusion_result(client, d.id(), false);
        out::send_message(client, MSG_NORMAL, &tr(world, "ItemFusionHandler.Failed", &[]));
    }
    save::save_into_database(world, d).await;
    Ok(())
}

fn send_fusion_result(c: &ClientHandle, id: i32, result: bool) {
    let mut p = Packet::with_client(78, id);
    p.write_bool(result);
    c.send(&mut p);
}

/// ItemOverdueHandler (77): an expired item in an equip slot moves to the bag (or is mailed),
/// elsewhere UpdateItem.
pub async fn overdue(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    // CurrentRoom.IsPlaying: rooms are phase 3 (never playing here)
    let bt = pkg.read_byte()? as i32;
    let place = pkg.read_int()?;
    let Some(item) = d.bag(bt).and_then(|b| b.get(place)).cloned() else { return Ok(()) };
    if item.is_valid_item() {
        return Ok(());
    }
    if bt == 0 && place < 30 {
        let b = d.bag(0).unwrap();
        let mut slot = b.find_first_empty_slot_in(b.begin_slot, 80);
        if crate::bag::is_avatar(item.template_id) {
            slot = b.find_first_empty_slot(81);
        }
        let moved = slot != -1 && crate::bag::move_item(world, client, d, 0, item.place, slot, item.count);
        if moved {
            commit_bag(world, client, d, 0).await;
        } else {
            // SendItemToMail(item, ...): a clone (CloneFromTemplate) is mailed, the item removed
            let content = tr(world, "ItemOverdueHandler.Content", &[]);
            let title = tr(world, "ItemOverdueHandler.Title", &[]);
            send_item_to_mail(world, client, d, &item, &content, &title, mail::MAIL_TYPE_ITEM_OVERDUE).await;
            mail::send_mail_response(world, d.id(), mail::MAIL_RESP_RECEIVER);
        }
    } else if let Some(b) = d.bag_mut(bt) {
        b.update_item(place);
        commit_bag(world, client, d, bt).await;
    }
    Ok(())
}

/// GamePlayer.SendItemToMail(item, content, title, type): one mail with the item (AddGoods when
/// it is new), TakeOutItem, then the original bag's SaveRemovedItems.
pub async fn send_item_to_mail(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, item: &ItemInfo, content: &str, title: &str, type_: i32) -> bool {
    let original = item.bag_type;
    let mut item = item.clone();
    let mut save_to_db = true;
    if item.item_id == 0 {
        save_to_db = false;
        save::add_goods(world, &mut item).await;
    }
    let mut m = mail::MailInfo {
        content: content.to_string(),
        title: title.to_string(),
        receiver: d.row.str("NickName"),
        receiver_id: d.id(),
        sender: d.row.str("NickName"),
        sender_id: d.id(),
        type_,
        ..Default::default()
    };
    m.annex[0] = item.item_id.to_string();
    m.annex_name[0] = item.template.map(|t| t.name.clone()).unwrap_or_default();
    if !mail::send_mail(world, &mut m).await {
        return false;
    }
    if let Some(bt) = mail::player_take_out(d, &item) {
        commit_bag(world, client, d, bt).await;
    }
    if original != -1 && save_to_db {
        save::save_bag_of(world, d, original).await;
    }
    true
}

/// StoreItemHandler (79): reads the bag type and place; the C# then does nothing.
pub fn store_item(d: &PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    if d.row.i32("ConsortiaID") == 0 {
        return Ok(());
    }
    pkg.read_byte()?;
    pkg.read_int()?;
    Ok(())
}

/// GamePlayer.ClearStoreBag (login, StoreClearItemHandler 122): each store item goes back to its
/// bag (PropBag first empty slot / EquipBag from 31; outside Begin/Commit, so each move commits
/// at once), whatever is left is mailed by StoreBag.SendAllItemsToMail (StoreCanel).
pub async fn clear_store_bag(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) {
    let cap = d.store.capacity;
    for i in 0..cap {
        let Some(item) = d.store.get(i).cloned() else { continue };
        let bt = item.template.map(|t| crate::bag::template_bag_type(t.category_id)).unwrap_or(0);
        if bt == 1 {
            let place = d.prop.find_first_empty_slot(0);
            if crate::bag::transfer(d, crate::bag::STORE, i, 1, place) {
                commit_bag(world, client, d, 1).await;
                commit_bag(world, client, d, crate::bag::STORE).await;
            }
        } else {
            let place = d.equip.find_first_empty_slot(31);
            if place > 0 && crate::bag::transfer(d, crate::bag::STORE, i, 0, place) {
                commit_bag(world, client, d, 0).await;
                commit_bag(world, client, d, crate::bag::STORE).await;
            }
        }
    }
    if d.store.items.iter().any(|i| i.is_some()) {
        let title = "Vật phẩm trả về từ Tiệm rèn.";
        mail::inventory_send_all_items_to_mail(world, client, d, crate::bag::STORE, "Hệ thống", title, mail::MAIL_TYPE_STORE_CANEL).await;
    }
}

/// StoreClearItemHandler (122).
pub async fn clear_item(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) -> anyhow::Result<()> {
    clear_store_bag(world, client, d).await;
    Ok(())
}
