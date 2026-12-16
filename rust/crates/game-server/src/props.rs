//! PlayerEquipInventory.UpdatePlayerProperties and the GamePlayer members it calls
//! (UpdateBaseProperties, UpdateStyle, GetUserNimbus, ApertureEquip, UpdateWeapon,
//! UpdateSecondWeapon, UpdateFightPower, PlayerProp.ViewCurrent, CommitChanges), with their
//! packets in the C# order. Contributions ported: equipment (template + compose), latent energy,
//! hole gems (category 11), exercise (Texp), rank titles (NewTitleMgr), totem, necklace blood,
//! cards, pets (pet.rs: totals, evolution, pet-equip moe levels and HoGiap).
//! Not ported (logged when a player has them): gold equipment (GoldEquipMgr), fight-spirit gems,
//! suits (PropertySuit), avatar collection.

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::out;
use crate::player::{rows, PlayerData};
use crate::world::{World, TOTEM_AGI, TOTEM_ATT, TOTEM_BLO, TOTEM_DAM, TOTEM_DEF, TOTEM_GUA, TOTEM_LUC};
use ddt_core::DbName;

/// PlayerEquipInventory.StyleIndex.
const STYLE_INDEX: [usize; 15] = [1, 2, 3, 4, 5, 6, 11, 13, 14, 15, 16, 17, 18, 19, 20];

/// GamePlayer.OnPropertiesChanged -> UpdateProperties: SendUpdatePrivateInfo (38) +
/// SendUpdatePublicPlayer (67), which also goes to the other players of the current room.
/// (Not suppressed by BeginChanges in C#.) Then OnPlayerPropertyChanged (the achievement
/// records).
pub fn on_properties_changed(c: &ClientHandle, d: &mut PlayerData) {
    out::send_update_private_info(c, d);
    let p = out::send_update_public_player(c, d);
    crate::rooms::post(crate::rooms::Msg::ToRoomOthers(d.row.i32("UserID"), p));
    crate::achievement::fire_local(c, d, crate::quest::Ev::PropertyChanged);
}

fn template_prop<'a>(world: &'a World, id: i32) -> Option<&'a game_logic::data::item_template_info::ItemTemplateInfo> {
    world.template(id).filter(|t| t.category_id == 11 && t.property1 == 31 && t.property2 == 3)
}

/// PlayerEquipInventory.AddProperty: the hole gems' Property3-6.
fn add_hole_props(world: &World, item: &ItemInfo, v: &mut [i32; 4]) {
    for h in item.holes() {
        if let Some(t) = template_prop(world, h) {
            v[0] += t.property3;
            v[1] += t.property4;
            v[2] += t.property5;
            v[3] += t.property6;
        }
    }
}

/// GamePlayer.getHertAddition.
fn hert_addition(p1: f64, p2: f64) -> f64 {
    (p1 * 1.1f64.powf(p2) - p1).round_ties_even()
}

/// GamePlayer.GetBaseBlood: slot 12 (necklace) Property1 + necklaceExpAdd, in percent.
pub fn base_blood(d: &PlayerData) -> f64 {
    match d.equip.get(12) {
        Some(i) => (100.0 + i.template.map(|t| t.property1).unwrap_or(0) as f64 + d.row.i32("necklaceExpAdd") as f64) / 100.0,
        None => 1.0,
    }
}

/// Rank.GetSingleRank(PlayerCharacter.Honor): the first valid rank whose name contains Honor.
fn honor_rank(d: &PlayerData) -> Option<&crate::player::UserRank> {
    let honor = d.row.str("Honor");
    d.ranks.iter().find(|r| r.name.contains(&honor) && r.is_valid())
}

/// The equipped cards' template Property4/5 + Damage/Guard (CardBag.GetCards(0, 4)).
fn card_base(world: &World, d: &PlayerData, guard: bool) -> i32 {
    d.card_bag
        .equipped()
        .filter_map(|c| world.template(c.template_id).map(|t| if guard { t.property5 + c.guard } else { t.property4 + c.damage }))
        .sum()
}

/// GamePlayer.GetBaseAttack (avatar collection not ported).
pub fn base_attack(world: &World, d: &PlayerData) -> f64 {
    let mut num2 = card_base(world, d, false);
    if let Some(r) = honor_rank(d) {
        num2 += r.damage;
    }
    let mut a = num2;
    let gem_attack = |item: &ItemInfo, a: &mut i32| {
        for h in item.holes() {
            if let Some(t) = template_prop(world, h) {
                *a += t.property7;
            }
        }
    };
    if let Some(w) = d.equip.get(6) {
        let p7 = w.template.map(|t| t.property7).unwrap_or(0) as f64;
        let para = (w.strengthen_level + if w.is_gold() { 1 } else { 0 }) as f64;
        a += (hert_addition(p7, para) + p7) as i32;
        gem_attack(w, &mut a);
    }
    for slot in [0, 4] {
        if let Some(i) = d.equip.get(slot) {
            gem_attack(i, &mut a);
        }
    }
    a += world.tables.totem_prop(d.row.i32("totemId"), TOTEM_DAM);
    a as f64
}

/// GamePlayer.GetBaseDefence (avatar collection not ported). HoGiap is added at the end.
pub fn base_defence(world: &World, d: &PlayerData) -> f64 {
    let mut num = card_base(world, d, true);
    if let Some(r) = honor_rank(d) {
        num += r.guard;
    }
    let mut def = 0;
    let gem_def = |item: &ItemInfo, def: &mut i32| {
        for h in item.holes() {
            if let Some(t) = template_prop(world, h) {
                *def += t.property8;
            }
        }
    };
    for slot in [0, 4] {
        if let Some(i) = d.equip.get(slot) {
            let p7 = i.template.map(|t| t.property7).unwrap_or(0) as f64;
            let para = (i.strengthen_level + if i.is_gold() { 1 } else { 0 }) as f64;
            def += (hert_addition(p7, para) + p7) as i32;
            gem_def(i, &mut def);
        }
    }
    if let Some(w) = d.equip.get(6) {
        gem_def(w, &mut def);
    }
    def += num;
    def += world.tables.totem_prop(d.row.i32("totemId"), TOTEM_GUA);
    def as f64 + d.ho_giap as f64
}

/// GamePlayer.UpdateFightPower (ends with OnPlayerPropertyChanged).
pub fn update_fight_power(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let r = &d.row;
    let hp = r.i32("hp");
    let num = r.i32("Attack") + r.i32("Defence") + r.i32("Agility") + r.i32("Luck");
    let ba = base_attack(world, d);
    let bd = base_defence(world, d);
    let mut fp = ((num + 1000) as f64 * (ba * ba * ba + 3.5 * bd * bd * bd) / 100000000.0 + hp as f64 * 0.95) as i32;
    if let Some(w) = d.second_weapon.and_then(|id| d.equip.items.iter().flatten().find(|i| i.item_id == id)) {
        fp += (w.template.map(|t| t.property7).unwrap_or(0) as f64 * 1.1f64.powi(w.strengthen_level)) as i32;
    }
    if fp < 0 {
        fp = i32::MAX;
    }
    d.row.set("FightPower", fp);
    crate::achievement::fire_local(c, d, crate::quest::Ev::PropertyChanged);
}

/// PlayerEquipInventory.GetUserNimbus: Nimbus from the strengthen levels of hat/cloth (1, 5) and
/// weapon (7, 27), then SendUpdatePublicPlayer.
fn user_nimbus(c: &ClientHandle, d: &mut PlayerData) {
    let (mut num, mut num2) = (0, 0);
    for i in 0..31 {
        let Some(it) = d.equip.get(i) else { continue };
        let cat = it.category();
        let head = cat == 1 || cat == 5;
        let weapon = cat == 7 || cat == 27;
        let tier = match it.strengthen_level {
            5..=8 => 1,
            9..=11 => 2,
            12..=14 => 3,
            15 => 4,
            _ => 0,
        };
        if tier == 1 {
            if head {
                num = if num <= 1 { 1 } else { num };
            }
            if weapon {
                num2 = if num2 <= 1 { 1 } else { num2 };
            }
        } else if tier > 1 {
            if head {
                num = if num > 1 { num } else { tier };
            }
            if weapon {
                num2 = if num2 > 1 { num2 } else { tier };
            }
        }
        if it.is_gold() {
            if head {
                num = 5;
            }
            if weapon {
                num2 = 5;
            }
        }
    }
    d.row.set("Nimbus", num * 100 + num2);
    out::send_update_public_player(c, d);
}

/// PlayerEquipInventory.UpdatePlayerProperties.
pub async fn update_player_properties(world: &World, c: &ClientHandle, d: &mut PlayerData) {
    let id = d.id();
    // GetUserCardEuqip (SP_Users_Items_Card_Equip): read and unused, as in C#
    let _ = rows(world, DbName::Player, "SP_Users_Items_Card_Equip", &[("@UserID", id.into())]).await;
    // m_player.UpdatePet(PetBag.GetPetIsEquip())
    d.pets.update_active();
    let mut v = [0i32; 4]; // attack, defence, agility, luck
    let mut hp = 0;
    let mut strengthen = 0;
    let style0 = d.equip.get(0).map(|i| format!("{}|{}", i.template_id, i.pic()));
    let mut style = style0.unwrap_or_default();
    let mut color = d.equip.get(0).map(|i| i.color.clone()).unwrap_or_default();
    let skin = d.equip.get(5).map(|i| i.skin.clone()).unwrap_or_default();
    for i in 0..31 {
        let Some(item) = d.equip.get(i) else { continue };
        v[0] += item.attack();
        v[1] += item.defence();
        v[2] += item.agility();
        v[3] += item.luck();
        strengthen = strengthen.max(item.strengthen_level);
        // AddBaseLatentProperty
        if item.latent_active() {
            let parts: Vec<i32> = item.latent_energy_cur_str.split(',').map(|x| x.trim().parse().unwrap_or(0)).collect();
            for k in 0..4 {
                v[k] += parts.get(k).copied().unwrap_or(0);
            }
        }
        // AddBaseGemstoneProperty: GemStone is only loaded for grade > 19 (not ported)
        if item.is_gold() {
            tracing::warn!("UpdatePlayerProperties: gold item {} (GoldEquipMgr not ported)", item.item_id);
        }
        add_hole_props(world, item, &mut v);
    }
    for &i in &STYLE_INDEX {
        style.push(',');
        color.push(',');
        if let Some(it) = d.equip.get(i as i32) {
            style.push_str(&format!("{}|{}", it.template_id, it.pic()));
            color.push_str(&it.color);
        }
    }
    let t = &d.texp;
    let tx = [
        world.tables.exercise(t.att, "A"),
        world.tables.exercise(t.def, "D"),
        world.tables.exercise(t.spd, "AG"),
        world.tables.exercise(t.luk, "L"),
        world.tables.exercise(t.hp, "H"),
    ];
    // CardBag.GetCards(0, 4): template + card values into the card sum, the CardUpdate rows of
    // levels 1..=Level into the base sum (CardBuff is fight-only)
    let mut card = [0i32; 4];
    for c in d.card_bag.equipped() {
        let Some(t) = world.template(c.template_id) else { continue };
        card[0] += t.attack + c.total_attack();
        card[1] += t.defence + c.total_defence();
        card[2] += t.agility + c.total_agility();
        card[3] += t.luck + c.total_luck();
        for lv in 1..=c.level {
            if let Some(u) = world.tables.cards.updates.get(&(c.template_id, lv)) {
                for k in 0..4 {
                    v[k] += u[k];
                }
            }
        }
    }
    // m_player.Rank.AddBaseRankProperty: the loaded ranks (empty during LoadFromDatabase's pass)
    for r in d.ranks.iter().filter(|r| r.is_valid()) {
        v[0] += r.attack;
        v[1] += r.defence;
        v[2] += r.agility;
        v[3] += r.luck;
        if let Some(nt) = world.tables.new_titles.get(&r.new_title_id) {
            v[0] += nt.att;
            v[1] += nt.def;
            v[2] += nt.agi;
            v[3] += nt.luck;
        }
    }
    // PropertySuit: Reset_Suit_Kill, then the suit bonuses (not ported)
    if let Err(e) = world.db.call(DbName::Player, "SP_Suit_Manager_Reset", &[("@UserID", id.into())]).await {
        tracing::error!("SP_Suit_Manager_Reset: {e:#}");
    }
    {
        let suits: Vec<i32> = (0..31).filter_map(|i| d.equip.get(i)).filter_map(|i| world.suit_ids.get(&i.template_id).copied()).filter(|&s| s > 0).collect();
        if suits.iter().any(|s| suits.iter().filter(|x| *x == s).count() > 1) {
            tracing::warn!("UpdatePlayerProperties: player {id} wears a suit (PropertySuit not ported)");
        }
    }
    let totem = d.row.i32("totemId");
    v[0] += world.tables.totem_prop(totem, TOTEM_ATT);
    v[1] += world.tables.totem_prop(totem, TOTEM_DEF);
    v[2] += world.tables.totem_prop(totem, TOTEM_AGI);
    v[3] += world.tables.totem_prop(totem, TOTEM_LUC);
    hp += world.tables.totem_prop(totem, TOTEM_BLO);
    let (pet, pet_guard) = crate::pet::property_bonus(world, d);
    for k in 0..4 {
        v[k] += tx[k] + card[k] + pet[k];
    }
    hp += tx[4] + pet[4];
    // UpdateBaseProperties
    let r = &d.row;
    if v[0] != r.i32("Attack") || v[1] != r.i32("Defence") || v[2] != r.i32("Agility") || v[3] != r.i32("Luck") {
        d.row.set("Attack", v[0]);
        d.row.set("Defence", v[1]);
        d.row.set("Agility", v[2]);
        d.row.set("Luck", v[3]);
        on_properties_changed(c, d);
    }
    let grade = d.row.i32("Grade");
    let new_hp = ((hp + world.tables.level_plus_blood(grade) + d.row.i32("Defence") / 10) as f64 * base_blood(d)) as i32;
    d.row.set("hp", new_hp);
    d.ho_giap = pet_guard;
    // UpdateStyle
    if style != d.row.str("Style") || color != d.row.str("Colors") || skin != d.row.str("Skin") {
        d.row.set("Style", style);
        d.row.set("Colors", color);
        d.row.set("Skin", skin);
        on_properties_changed(c, d);
    }
    user_nimbus(c, d);
    // ApertureEquip -> EquipShowImp(0, ...) -> UpdateHide
    let para = if strengthen < 5 { 1 } else if strengthen < 7 { 2 } else { 3 };
    let hide = d.row.i32("Hide");
    let new_hide = hide + (para - hide % 10);
    if new_hide != hide {
        d.row.set("Hide", new_hide);
        on_properties_changed(c, d);
    }
    // UpdateWeapon(slot 6) / UpdateSecondWeapon(slot 15): changed reference -> OnPropertiesChanged
    let w = d.equip.get(6).map(|i| i.item_id);
    if w != d.main_weapon {
        d.main_weapon = w;
        on_properties_changed(c, d);
    }
    let w2 = d.equip.get(15).map(|i| i.item_id);
    if w2 != d.second_weapon {
        d.second_weapon = w2;
        on_properties_changed(c, d);
    }
    // UpdateReduceDame / UpdateHealstone: fight-only state; PlayerProp "Texp"
    d.prop_texp = tx;
    update_fight_power(world, c, d);
    // PlayerProp.ViewCurrent
    if d.show_pp {
        out::send_update_player_property(c, d);
    }
    // CommitChanges
    on_properties_changed(c, d);
}
