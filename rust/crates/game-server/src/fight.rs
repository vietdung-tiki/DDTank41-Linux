//! FightServerConnector's player side: SendAddRoom (64, the room and its players' fight data) and
//! the handlers that change a player when the Fighting server says so (game over, GP, gold,
//! items, offer...), with the GamePlayer methods they call (AddGP, the Level setter, RemoveGP,
//! UsePropItem, AddTemplate(BatleTypeGet), ConsortiaMgr.ConsortiaFight...). Called from the room
//! task ([`crate::rooms`]).

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::DbName;

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::PlayerData;
use crate::rooms::{Mgr, RT_MATCH};
use crate::world::World;
use crate::{bag, mail, out, props};

/// GamePlayer.GPAddPlus / OfferAddPlus: 1.0, times the value of each GP (13) / offer (12) buffer.
fn add_plus(d: &PlayerData, type_: i32) -> f64 {
    let mut v = 1.0;
    for b in d.buffers.iter().filter(|b| b.type_ == type_ && b.is_exist) {
        v *= b.value as f64;
    }
    v
}

/// PropsBuffer (type 15) sets CanUseProp.
fn can_use_prop(d: &PlayerData) -> bool {
    d.buffers.iter().any(|b| b.type_ == 15 && b.is_exist)
}

/// "id|name,id|name" (PlayerInfo.MasterOrApprenticesArr).
fn master_or_apprentices(d: &PlayerData) -> Vec<i32> {
    d.row.str("masterOrApprentices").split(',').filter_map(|s| s.split('|').next()?.trim().parse().ok()).collect()
}

/// FightServerConnector.SendAddRoom.
pub async fn add_room_packet(m: &Mgr, ri: usize) -> Packet {
    let room = m.room(ri);
    let world = m.world.clone();
    let host_guild = match room.host() {
        Some(h) => m.read(h, |d| d.row.i32("ConsortiaID")).await.unwrap_or(0),
        None => 0,
    };
    let mut p = Packet::new(64);
    room.add_room_header(host_guild, &mut p);
    let players = room.all_players();
    p.write_int(players.len() as i32);
    let cfg = &world.config;
    for id in &players {
        let mem = m.member_of(*id);
        let others: Vec<i32> = players.iter().copied().filter(|o| o != id).collect();
        // GPApprenticeTeam / GPSpouseTeam look at the room's other players
        let mut apprentice_team = 0.0;
        let mut spouse_team = 0.0;
        for o in &others {
            if let Some((arr, spouse)) = m.read(*o, |d| (master_or_apprentices(d), d.row.i32("SpouseID"))).await {
                if apprentice_team == 0.0 && arr.contains(id) {
                    apprentice_team = 0.1;
                }
                if spouse_team == 0.0 && spouse == *id {
                    spouse_team = 0.05;
                }
            }
        }
        let online = |ids: &[i32]| ids.iter().any(|i| world.client_of(*i).is_some());
        let w = world.clone();
        let body = m
            .read(*id, |d| {
                let r = &d.row;
                let mut p = Packet::new(0);
                p.write_int(*id);
                p.write_string(&r.str("UserName"));
                p.write_bool(mem.is_viewer());
                // GamePlayer.ZoneId / ZoneName = Configuration.ServerID / ServerName
                p.write_int(cfg.server_id);
                p.write_string(&cfg.server_name);
                p.write_int(0); // CurrentEnemyId
                p.write_string(&r.str("NickName"));
                p.write_bool(r.bool("Sex"));
                p.write_int(r.i32("Hide"));
                p.write_string(&r.str("Style"));
                p.write_string(&r.str("Colors"));
                p.write_string(&r.str("Skin"));
                p.write_int(r.i32("Offer"));
                p.write_int(r.i32("GP"));
                p.write_int(r.i32("Grade"));
                p.write_int(r.i32("Repute"));
                p.write_int(r.i32("ConsortiaID"));
                p.write_string(&r.str("ConsortiaName"));
                p.write_int(r.i32("ConsortiaLevel"));
                p.write_int(r.i32("ConsortiaRepute"));
                p.write_bool(r.bool("IsShowConsortia"));
                p.write_int(r.i32("badgeID"));
                p.write_string(&r.str("Honor"));
                p.write_int(r.i32("AchievementPoint"));
                p.write_string(&crate::player::base64_encode(&d.weakless));
                p.write_int(0); // MoneyPlus
                p.write_int(r.i32("FightPower"));
                p.write_int(r.i32("Nimbus"));
                p.write_int(r.i32("apprenticeshipState"));
                p.write_int(r.i32("masterID"));
                p.write_string(&r.str("masterOrApprentices"));
                p.write_int(r.i32("Win"));
                p.write_int(r.i32("Total"));
                p.write_int(r.i32("Attack"));
                p.write_int(r.i32("Defence"));
                p.write_int(r.i32("Agility"));
                p.write_int(r.i32("Luck"));
                p.write_int(r.i32("hp"));
                p.write_double(props::base_attack(&w, d));
                p.write_double(props::base_defence(&w, d));
                p.write_double(1.0 - r.i32("Agility") as f64 * 0.001);
                p.write_double(props::base_blood(d));
                let weapon = d.equip.get(6);
                p.write_int(weapon.map(|i| i.template_id).unwrap_or(0));
                p.write_int(weapon.map(|i| i.strengthen_level).unwrap_or(0));
                // MainWeapon.GoldEquip: the getter falls back to the item's own template, so C# always
                // writes it (GoldEquipMgr is not ported: the gold template is the item's own)
                match weapon {
                    Some(w) => {
                        p.write_int(w.template_id);
                        p.write_datetime(&w.gold_begin_time);
                        p.write_int(w.gold_valid_date);
                    }
                    None => p.write_int(0),
                }
                p.write_bool(can_use_prop(d));
                match d.second_weapon.and_then(|uid| d.equip.items.iter().flatten().find(|i| i.item_id == uid)) {
                    Some(i) => {
                        p.write_int(i.template_id);
                        p.write_int(i.strengthen_level);
                    }
                    None => {
                        p.write_int(0);
                        p.write_int(0);
                    }
                }
                match d.equip.get(18) {
                    Some(i) => {
                        p.write_int(i.template_id);
                        p.write_int(i.count);
                    }
                    None => {
                        p.write_int(0);
                        p.write_int(0);
                    }
                }
                p.write_double(add_plus(d, 13));
                p.write_double(add_plus(d, 12));
                p.write_double(if online(&master_or_apprentices(d)) { 0.05 } else { 0.0 });
                p.write_double(apprentice_team);
                p.write_double(spouse_team);
                p.write_int(cfg.server_id);
                // BufferList.GetAllBuffer
                p.write_int(d.buffers.len() as i32);
                for b in &d.buffers {
                    p.write_int(b.type_);
                    p.write_bool(b.is_exist);
                    p.write_datetime(&b.begin_date);
                    p.write_int(b.valid_date);
                    p.write_int(b.value);
                }
                p.write_int(0); // EquipEffect
                p.write_int(0); // FightBuffs (world boss / consortia buffs: not ported)
                p.write_byte(r.i32("typeVIP") as u8);
                p.write_int(r.i32("VIPLevel"));
                p.write_datetime(&r.dt("VIPExpireDay"));
                p.write_bool(d.match_info.daily_league_first);
                p.write_int(d.match_info.daily_league_last_score);
                // GamePlayer.Pet (the equipped pet of the last UpdatePlayerProperties)
                match d.pets.active_pet() {
                    Some(pet) => {
                        p.write_bool(true);
                        p.write_int(pet.place);
                        p.write_int(pet.template_id);
                        p.write_int(pet.id);
                        p.write_string(pet.name.as_deref().unwrap_or(""));
                        p.write_int(pet.user_id);
                        p.write_int(pet.level);
                        p.write_string(pet.skill.as_deref().unwrap_or(""));
                        p.write_string(pet.skill_equip.as_deref().unwrap_or(""));
                    }
                    None => p.write_bool(false),
                }
                p.write_int(0); // CardBuff
                p
            })
            .await;
        if let Some(mut b) = body {
            let bytes = b.to_bytes();
            p.write(&bytes[ddt_core::packet::HDR_SIZE..]);
        }
    }
    p
}

/// The player's data and client for an effect (None when offline).
macro_rules! with_player {
    ($m:expr, $id:expr, |$w:ident, $c:ident, $d:ident| $body:expr) => {{
        if let (Some(gp), Some($c)) = ($m.game_player($id), $m.client($id)) {
            let $w = $m.world.clone();
            let mut g = gp.data.lock().await;
            if let Some($d) = g.as_mut() {
                $body
            }
        }
    }};
}

/// The FightServerConnector handlers of a player (pkg.ClientID).
pub async fn player_packet(m: &mut Mgr, n: usize, mut pkg: Packet) -> anyhow::Result<()> {
    let id = pkg.client_id;
    match pkg.code {
        // HandlePlayerChatSend: SendMessage (type 0)
        19 => {
            let msg = pkg.read_string()?;
            if let Some(c) = m.client(id) {
                out::send_message(&c, 0, &msg);
            }
        }
        // HandlePlayerOnGameOver
        35 => {
            let is_win = pkg.read_bool()?;
            let _gain_xp = pkg.read_int()?;
            let span = pkg.read_bool()?;
            let couple = pkg.read_bool()?;
            let blood = pkg.read_int()?;
            let count = pkg.read_int()?;
            if let Some(g) = m.current_game(id) {
                with_player!(m, id, |w, c, d| {
                    on_game_over(&w, &c, d, g.room_type, g.game_type, is_win, _gain_xp, span, couple, blood, count);
                })
            }
        }
        // HandlePlayerOnUsingItem
        36 => {
            let template_id = pkg.read_int()?;
            let is_living = pkg.read_bool()?;
            let (bag_t, place) = (pkg.param1, pkg.param2);
            let mut result = false;
            with_player!(m, id, |w, c, d| {
                result = use_prop_item(&w, &c, d, bag_t, place, template_id, is_living).await;
            });
            if m.client(id).is_some() {
                // playerById.CurrentRoom.Game.Id
                if let Some(g) = m.current_game(id) {
                    let mut p = Packet::with_client(36, g.id);
                    p.param1 = m.member_of(id).game_player_id;
                    p.param2 = template_id;
                    p.write_bool(result);
                    m.battle_send(n, &mut p);
                }
            }
        }
        38 => with_player!(m, id, |_w, c, d| {
            bag::add_gold(&c, d, pkg.param1);
        }),
        39 => with_player!(m, id, |w, c, d| {
            add_gp(&w, &c, d, pkg.param1).await;
        }),
        // HandlePlayerOnKillingLiving: OnKillingLiving(game, type, pkg.ClientID, isLiving, damage):
        // the quest conditions (AfterKillingLiving; GameKillDrop is PvE). Achievements and the
        // world-boss titles (id 1243 / 30004, never the player's own id) are not ported.
        40 => {
            let type_ = pkg.read_int()?;
            let living = pkg.read_bool()?;
            let _damage = pkg.read_int()?;
            if let Some(g) = m.current_game(id) {
                with_player!(m, id, |w, c, d| {
                    let guild_counts = crate::quest::guild_war_counts(&w, g.room_type, g.game_type);
                    let ev = crate::quest::Ev::KillingLiving { room_type: g.room_type, game_type: g.game_type, guild_counts, type_, id, living };
                    crate::quest::fire(&w, &c, d, ev);
                })
            }
        }
        41 => tracing::warn!("Fighting {n}: mission over (PvE) is not ported"),
        42 => consortia_fight(m, &mut pkg).await?,
        43 => tracing::warn!("Fighting {n}: SendConsortiaFight is not ported"),
        44 => {
            let v = pkg.read_int()?;
            with_player!(m, id, |_w, c, d| {
                bag::remove_gold(&c, d, v);
            })
        }
        45 => {
            let v = pkg.read_int()?;
            with_player!(m, id, |w, c, d| {
                crate::shop::remove_money(&w, &c, d, v).await;
            })
        }
        48 => {
            let template_id = pkg.read_int()?;
            let bag_t = pkg.read_byte()? as i32;
            let Some(t) = m.world.template(template_id) else { return Ok(()) };
            let count = pkg.read_int()?;
            let mut item = ItemInfo::create_from_template(t, count, 118);
            item.count = count;
            item.valid_date = pkg.read_int()?;
            item.is_binds = pkg.read_bool()?;
            item.is_used = pkg.read_bool()?;
            item.strengthen_level = pkg.read_int()?;
            item.attack_compose = pkg.read_int()?;
            item.defend_compose = pkg.read_int()?;
            item.agility_compose = pkg.read_int()?;
            item.luck_compose = pkg.read_int()?;
            if pkg.read_bool()? {
                // GoldEquipMgr: gold equipment is not ported (the date and valid date stay unread)
                tracing::warn!("AddTemplate {template_id}: gold equipment is not ported");
            }
            with_player!(m, id, |w, c, d| {
                add_template_battle(&w, &c, d, item, bag_t).await;
            })
        }
        49 => with_player!(m, id, |w, c, d| {
            remove_gp(&w, &c, d, pkg.param1).await;
        }),
        50 => {
            let v = pkg.read_int()?;
            with_player!(m, id, |_w, c, d| {
                remove_offer(&c, d, v);
            })
        }
        51 => {
            let v = pkg.read_int()?;
            with_player!(m, id, |_w, c, d| {
                add_offer(&c, d, v, false);
            })
        }
        52 => {
            let v = pkg.read_int()?;
            // AddRobRiches: value > 0 only
            if v == pkg.param1 && v > 0 {
                with_player!(m, id, |_w, c, d| {
                    // AddRobRiches
                    d.row.set("RichesRob", d.row.i32("RichesRob") + v);
                    crate::achievement::fire_local(&c, d, crate::quest::Ev::AddItem { kind: "RichesRob", value: v });
                    props::on_properties_changed(&c, d);
                })
            }
        }
        // HandlePlayerHealstone: GamePlayer.RemoveHealstone (slot 18)
        73 => with_player!(m, id, |w, c, d| {
            if d.equip.get(18).is_some() {
                d.equip.remove_count_from_stack(18, 1);
                bag::commit_bag(&w, &c, d, 0).await;
            }
        }),
        74 => with_player!(m, id, |w, c, d| {
            // AddMoney(value, igroneAll): the same AddLog + OnPropertiesChanged
            mail::add_money(&w, &c, d, pkg.param1).await;
        }),
        75 => with_player!(m, id, |_w, c, d| {
            bag::add_gift_token(&c, d, pkg.param1);
        }),
        76 => tracing::warn!("Fighting {n}: AddMedal is not ported"),
        77 => tracing::warn!("Fighting {n}: FindConsortiaAlly is not ported"),
        84 => tracing::warn!("Fighting {n}: AddLeagueMoney is not ported"),
        // HandlePlayerAddPrestige
        85 => {
            let is_win = pkg.read_bool()?;
            with_player!(m, id, |_w, c, d| {
                if d.row.i32("Grade") >= 20 {
                    // BattleData.AddPrestige (league): not ported
                    tracing::warn!("AddPrestige({is_win}): the league data is not ported");
                    props::on_properties_changed(&c, d);
                } else {
                    out::send_message(&c, 0, "Cấp nhỏ hơn 20 không thể nhận lệnh bài!");
                }
            })
        }
        // HandlePlayerUpdateRestCount: BattleData.Update
        86 => with_player!(m, id, |_w, c, d| {
            d.match_info.rest_count -= 1;
            d.match_info.dirty = true;
            out::send_league_notice(&c, id, d.match_info.rest_count, 30, 3);
        }),
        89 => tracing::warn!("Fighting {n}: AddActiveMoney is not ported"),
        _ => {}
    }
    Ok(())
}

/// GamePlayer.OnGameOver: Win/Total for Match rooms, then the events in the C# order
/// (FightOneBloodIsWin, GameOver2v2, GameMarryTeam, GameOver) and ClearFightBuffOneMatch.
#[allow(clippy::too_many_arguments)]
pub fn on_game_over(w: &Arc<World>, c: &Arc<ClientHandle>, d: &mut PlayerData, room_type: i32, game_type: i32, is_win: bool, _gain_xp: i32, span: bool, couple: bool, blood: i32, count: i32) {
    if room_type == RT_MATCH {
        if is_win {
            d.row.set("Win", d.row.i32("Win") + 1);
        }
        d.row.set("Total", d.row.i32("Total") + 1);
    }
    use crate::quest::{fire, guild_war_counts, Ev};
    if blood == 1 {
        fire(w, c, d, Ev::FightOneBloodIsWin { room_type, win: is_win });
    }
    if count == 4 {
        fire(w, c, d, Ev::GameOver2v2 { win: is_win });
    }
    if couple {
        fire(w, c, d, Ev::MarryTeam { room_type, win: is_win });
    }
    let guild_counts = guild_war_counts(w, room_type, game_type);
    fire(w, c, d, Ev::GameOver { room_type, game_type, win: is_win, guild_counts, span, couple });
    crate::buffer::clear_fight_buff_one_match(d);
}

/// GamePlayer.AddGP.
pub async fn add_gp(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, gp: i32) -> i32 {
    add_gp_x2(world, c, d, gp, true).await
}

/// GamePlayer.AddGP(gp, x2): GPAddPlus only applies when x2 (the count_addgp counter, unused,
/// is only bumped by AddGP(gp)).
pub async fn add_gp_x2(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, mut gp: i32, x2: bool) -> i32 {
    if crate::rooms::is_player_warrior(d) || gp < 0 {
        return 0;
    }
    // RateMgr Experience_Rate: the `rate` table is empty (1)
    let plus = add_plus(d, 13);
    if plus > 0.0 && x2 {
        gp = (gp as f64 * plus) as i32;
    }
    let mut v = d.row.i32("GP").wrapping_add(gp);
    if v < 1 {
        v = 1;
    }
    d.row.set("GP", v);
    set_level(world, c, d, world.tables.level_of(v)).await;
    let max = world.tables.max_level();
    if d.row.i32("Grade") == max {
        if let Some(l) = world.tables.levels.get(&max) {
            d.row.set("GP", l.0);
            let num = gp / 100;
            if num > 0 {
                add_offer(c, d, num, true);
                // SendHideMessage
                let mut p = Packet::new(3);
                p.write_int(5);
                p.write_string("Đã đạt đến cấp độ tối đa, kinh nghiệm nhận được sẽ được quy đổi thành công trạng.");
                c.send(&mut p);
            }
        }
    }
    props::update_fight_power(world, c, d);
    props::on_properties_changed(c, d);
    gp
}

/// GamePlayer.Level's setter.
async fn set_level(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, value: i32) {
    let old = d.row.i32("Grade");
    if value == old {
        return;
    }
    let id = d.id();
    let _ = world
        .db
        .call(DbName::Player, "SP_DailyRecordInfo_Add", &[("@UserID", id.into()), ("@Type", 2.into()), ("@Value", format!("{old},{value}").into())])
        .await
        .map_err(|e| tracing::error!("AddDailyRecord: {e:#}"));
    crate::player::update_event_condition(world, c, d, 1, value).await;
    d.row.set("Grade", value);
    if value == 6 {
        if let Some(t) = world.template(112098) {
            mail::add_template_item(world, c, d, ItemInfo::create_from_template(t, 1, 104)).await;
        }
    }
    if value == 8 {
        let s = "////b7D/ht8WDQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        d.weakless = crate::player::base64_decode(s);
        d.row.set("WeaklessGuildProgressStr", s);
    }
    // AcademyMgr.UpdateAwardApp (masters): not ported
    crate::achievement::fire_local(c, d, crate::quest::Ev::LevelUp { level: value });
    props::on_properties_changed(c, d);
}

/// GamePlayer.RemoveGP.
pub async fn remove_gp(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, gp: i32) {
    if gp <= 0 {
        return;
    }
    let mut v = d.row.i32("GP") - gp;
    if v < 1 {
        v = 1;
    }
    d.row.set("GP", v);
    if d.row.i32("Grade") > world.tables.level_of(v) {
        d.row.set("GP", v + gp);
    }
    props::on_properties_changed(c, d);
    // UpdateLevel
    let level = world.tables.level_of(d.row.i32("GP"));
    set_level(world, c, d, level).await;
    crate::player::update_event_condition(world, c, d, 1, level).await;
    crate::achievement::fire_local(c, d, crate::quest::Ev::LevelUp { level });
    let max = world.tables.max_level();
    if level == max {
        if let Some(l) = world.tables.levels.get(&max) {
            d.row.set("GP", l.0);
        }
    }
}

/// GamePlayer.AddOffer(value, IsRate).
pub fn add_offer(c: &ClientHandle, d: &mut PlayerData, mut value: i32, is_rate: bool) -> i32 {
    if value <= 0 {
        return 0;
    }
    if is_rate {
        let plus = add_plus(d, 12) as i32;
        value *= if plus == 0 { 1 } else { plus };
    }
    d.row.set("Offer", d.row.i32("Offer") + value);
    crate::achievement::fire_local(c, d, crate::quest::Ev::FightAddOffer { offer: value });
    props::on_properties_changed(c, d);
    value
}

/// GamePlayer.RemoveOffer.
pub fn remove_offer(c: &ClientHandle, d: &mut PlayerData, mut value: i32) -> i32 {
    if value > 0 {
        if value >= d.row.i32("Offer") {
            value = d.row.i32("Offer");
        }
        d.row.set("Offer", d.row.i32("Offer") - value);
        props::on_properties_changed(c, d);
        props::on_properties_changed(c, d);
        return value;
    }
    0
}

/// GamePlayer.UsePropItem.
pub async fn use_prop_item(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, bag_t: i32, place: i32, template_id: i32, is_living: bool) -> bool {
    if bag_t == 1 && (10001..=10008).contains(&template_id) {
        // PropItemMgr.FindFightingProp: the fight props are templates 10001-10008
        if is_living && world.template(template_id).is_some() {
            crate::quest::fire(world, c, d, crate::quest::Ev::UsingItem { template_id });
            if place == -1 && can_use_prop(d) {
                return true;
            }
            let ok = d.prop.get(place).map(|i| i.is_valid_item() && i.count >= 0).unwrap_or(false);
            if ok {
                d.prop.remove_count_from_stack(place, 1);
                bag::commit_bag(world, c, d, 1).await;
                return true;
            }
        }
    } else if let Some(used) = d.fight.get(place).map(|i| i.template_id) {
        crate::quest::fire(world, c, d, crate::quest::Ev::UsingItem { template_id: used });
        if used == template_id {
            let ok = d.fight.remove_at(place).is_some();
            bag::commit_bag(world, c, d, d.fight.bag_type).await;
            return ok;
        }
    }
    false
}

/// GamePlayer.AddTemplate(cloneItem, bagType, count, BatleTypeGet).
async fn add_template_battle(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, item: ItemInfo, bag_t: i32) {
    add_template_view(world, c, d, item, bag_t, "BatleTypeGet").await;
}

/// GamePlayer.AddTemplate(cloneItem, bagType, count, gameView): the fight bag takes it directly
/// (FightBag.AddItem), else AddTemplate(..., "no").
pub async fn add_template_view(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, item: ItemInfo, bag_t: i32, view: &str) -> bool {
    if bag_t == d.fight.bag_type {
        let begin = d.fight.begin_slot;
        let added = d.fight.try_add_item(item, begin).is_ok();
        if added {
            bag::commit_bag(world, c, d, bag_t).await;
        }
        return added;
    }
    mail::add_template_item_view(world, c, d, item, bag_t, view).await
}

/// HandlePlayerConsortiaFight -> ConsortiaMgr.ConsortiaFight.
async fn consortia_fight(m: &mut Mgr, pkg: &mut Packet) -> anyhow::Result<()> {
    let win = pkg.read_int()?;
    let lose = pkg.read_int()?;
    let num = pkg.read_int()?;
    let mut players = Vec::new();
    for _ in 0..num {
        let pid = pkg.read_int()?;
        if m.client(pid).is_some() {
            players.push(pid);
        }
    }
    let room_type = pkg.read_byte()? as i32;
    let game_class = pkg.read_byte()? as i32;
    let _total_kill_health = pkg.read_int()?;
    if m.client(pkg.client_id).is_none() || room_type != RT_MATCH {
        return Ok(());
    }
    let db = &m.world.db;
    let mut n2 = num / 2;
    let mut riches = 0;
    let (mut num3, num2) = (3, 1);
    if game_class == crate::rooms::GT_GUILD {
        // Offer_Rate: the `rate` table is empty (1); SP_Consortia_Fight: guild fights are not ported
        num3 = 10;
        tracing::warn!("ConsortiaFight: guild fights (SP_Consortia_Fight) are not ported");
    }
    if game_class == crate::rooms::GT_FREE {
        n2 = 0;
    }
    for g in [win, lose] {
        let _ = db.call(DbName::Player, "SP_Consortia_Single", &[("@ID", g.into())]).await;
    }
    if riches <= 0 {
        riches = 1;
    }
    match db
        .call(DbName::Player, "SP_Consortia_Riches_Add", &[("@ConsortiaID", win.into()), ("@Riches", riches.into()), ("@Type", 0.into()), ("@UserName", "".into())])
        .await
    {
        Ok(r) => riches = r.out_i32("Riches").unwrap_or(riches),
        Err(e) => tracing::error!("ConsortiaRichAdd: {e:#}"),
    }
    for pid in players {
        with_player!(m, pid, |_w, c, d| {
            let cid = d.row.i32("ConsortiaID");
            if cid == win {
                add_offer(&c, d, (n2 + num3) * num2, true);
                d.row.set("RichesRob", d.row.i32("RichesRob") + riches);
            } else if cid == lose {
                add_offer(&c, d, ((n2 as f64 * 0.5).round_ties_even() as i32) * num2, true);
                remove_offer(&c, d, num3);
            }
        })
    }
    Ok(())
}
