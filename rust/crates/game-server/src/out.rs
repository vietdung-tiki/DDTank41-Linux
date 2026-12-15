//! Game.Server/Packets/Packets/AbstractPacketLib.cs: the server packets phase 1 sends, byte for
//! byte (same codes, client ids and field order).


use chrono::{Datelike, Duration, NaiveDateTime};
use ddt_core::packet::Packet;

use crate::client::ClientHandle;
use crate::item::Inventory;
use crate::player::{Buffer, Extra, PlayerData, UserRank};
use crate::world::{now, World};

/// SendKitoff: code 2.
/// AbstractPacketLib.SendMessage(eMessageType, msg): code 3.
pub fn send_message(c: &ClientHandle, msg_type: i32, msg: &str) {
    let mut p = Packet::new(3);
    p.write_int(msg_type);
    p.write_string(msg);
    c.send(&mut p);
}

pub fn send_kitoff(c: &ClientHandle, msg: &str) {
    let mut p = Packet::new(2);
    p.write_string(msg);
    c.send(&mut p);
}

/// SendPingTime: code 4 with AntiAddiction.
pub fn send_ping_time(c: &ClientHandle, anti_addiction: i32) {
    let mut p = Packet::new(4);
    p.write_int(anti_addiction);
    c.send(&mut p);
}

/// SendUpdateInventorySlot: GRID_GOODS (64).
pub fn send_update_inventory_slot(c: &ClientHandle, player_id: i32, bag: &Inventory, places: &[i32]) {
    let mut p = Packet::with_client(64, player_id);
    p.write_int(bag.bag_type);
    p.write_int(places.len() as i32);
    for &slot in places {
        p.write_int(slot);
        let Some(it) = bag.get(slot) else {
            p.write_bool(false);
            continue;
        };
        p.write_bool(true);
        p.write_int(it.user_id);
        p.write_int(it.item_id);
        p.write_int(it.count);
        p.write_int(it.place);
        p.write_int(it.template_id);
        p.write_int(it.attack_compose);
        p.write_int(it.defend_compose);
        p.write_int(it.agility_compose);
        p.write_int(it.luck_compose);
        p.write_int(it.strengthen_level);
        p.write_int(it.strengthen_exp);
        p.write_bool(it.is_binds);
        p.write_bool(it.is_judge);
        p.write_datetime(&it.begin_date);
        p.write_int(it.valid_date);
        p.write_string(&it.color);
        p.write_string(&it.skin);
        p.write_bool(it.is_used);
        for h in it.hole {
            p.write_int(h);
        }
        p.write_string(&it.pic());
        p.write_int(it.refinery_level());
        p.write_datetime(&(now() + Duration::days(5)));
        p.write_int(it.strengthen_times);
        p.write_byte(it.hole5_level as u8);
        p.write_int(it.hole5_exp);
        p.write_byte(it.hole6_level as u8);
        p.write_int(it.hole6_exp);
        let gold = it.is_gold();
        p.write_bool(gold);
        if gold {
            p.write_int(it.gold_valid_date);
            p.write_datetime(&it.gold_begin_time);
        }
        p.write_string(&it.latent_energy_cur_str);
        p.write_string(&it.latent_energy_cur_str);
        p.write_datetime(&it.latent_energy_end_time);
    }
    c.send(&mut p);
}

/// GamePlayer.GetMedalNum: medals (11408) in the prop bag, the guild bag (IsConsortia) and the bank.
/// SendLoginSuccess: code 1 (client id = player id).
pub fn send_login_success(world: &World, c: &ClientHandle, d: &PlayerData) {
    let r = &d.row;
    let n = now();
    let mut p = Packet::with_client(1, r.i32("UserID"));
    p.write_byte(0);
    p.write_int(world.config.server_id); // GamePlayer.ZoneId = Configuration.ServerID
    p.write_int(r.i32("Attack"));
    p.write_int(r.i32("Defence"));
    p.write_int(r.i32("Agility"));
    p.write_int(r.i32("Luck"));
    p.write_int(r.i32("GP"));
    p.write_int(r.i32("Repute"));
    p.write_int(r.i32("Gold"));
    p.write_int(r.i32("Money") + if r.is_null("MoneyLock") { 0 } else { r.i32("MoneyLock") });
    p.write_int(d.medal_num());
    p.write_int(0);
    p.write_int(r.i32("Hide"));
    p.write_int(r.i32("FightPower"));
    p.write_int(r.i32("apprenticeshipState"));
    p.write_int(r.i32("masterID"));
    p.write_string(&r.str("masterOrApprentices"));
    p.write_int(r.i32("graduatesCount"));
    p.write_string(&r.str("honourOfMaster"));
    p.write_datetime(&r.opt_dt("freezesDate").unwrap_or(n));
    p.write_byte(r.i32("typeVIP") as u8);
    p.write_int(r.i32("VIPLevel"));
    p.write_int(r.i32("VIPExp"));
    p.write_datetime(&r.dt("VIPExpireDay"));
    p.write_datetime(&r.dt("LastDate"));
    p.write_int(d.vip_next_level_days_needed);
    p.write_datetime(&n);
    p.write_bool(r.bool("CanTakeVipReward"));
    p.write_int(r.i32("OptionOnOff"));
    p.write_int(r.i32("AchievementPoint"));
    p.write_string(&r.str("Honor"));
    p.write_int(r.i32("honorId"));
    p.write_int(r.i32("OnlineTime"));
    p.write_bool(r.bool("Sex"));
    p.write_string(&format!("{}&{}", r.str("Style"), r.str("Colors")));
    p.write_string(&r.str("Skin"));
    p.write_int(r.i32("ConsortiaID"));
    p.write_string(&r.str("ConsortiaName"));
    p.write_int(r.i32("BadgeID"));
    p.write_int(r.i32("DutyLevel"));
    p.write_string(&r.str("DutyName"));
    p.write_int(r.i32("Right"));
    p.write_string(&r.str("ChairmanName"));
    p.write_int(r.i32("ConsortiaHonor"));
    p.write_int(r.i32("ConsortiaRiches"));
    p.write_bool(!r.str("PasswordTwo").is_empty());
    p.write_string(&r.str("PasswordQuestion1"));
    p.write_string(&r.str("PasswordQuestion2"));
    let failed = if r.dt("LastFindDate").date() != n.date() { 5 } else { r.i32("FailedPasswordAttemptCount") };
    p.write_int(failed);
    p.write_string(&r.str("UserName"));
    p.write_int(r.i32("Nimbus"));
    p.write_string(&r.str("PvePermission"));
    p.write_string(&r.str("FightLabPermission"));
    p.write_int(99999);
    p.write_int(r.i32("BoxProgression"));
    p.write_int(r.i32("GetBoxLevel"));
    p.write_int(r.i32("AlreadyGetBox"));
    p.write_datetime(&d.extra.last_time_hot_spring);
    p.write_datetime(&r.opt_dt("ShopFinallyGottenTime").unwrap_or(n - Duration::days(1)));
    p.write_int(r.i32("RichesRob") + r.i32("RichesOffer"));
    let m = &d.match_info;
    p.write_int(m.daily_score);
    p.write_int(m.daily_win_count);
    p.write_int(m.daily_game_count);
    p.write_bool(m.daily_league_first);
    p.write_int(m.daily_league_last_score);
    p.write_int(m.weekly_score);
    p.write_int(m.weekly_game_count);
    p.write_int(m.weekly_ranking);
    let t = &d.texp;
    p.write_int(t.spd);
    p.write_int(t.att);
    p.write_int(t.def);
    p.write_int(t.hp);
    p.write_int(t.luk);
    p.write_int(t.texp_task_count);
    p.write_int(t.texp_count);
    p.write_datetime(&t.texp_task_date);
    p.write_bool(false);
    p.write_int(r.i32("badLuckNumber"));
    p.write_int(0);
    p.write_datetime(&n);
    p.write_int(0);
    p.write_int(r.i32("accumulativeLoginDays"));
    p.write_int(r.i32("accumulativeAwardDays"));
    p.write_int(r.i32("totemId"));
    p.write_int(r.i32("necklaceExp"));
    p.write_int(0);
    c.send(&mut p);
}

/// SendUpdatePublicPlayer: code 67.
pub fn send_update_public_player(c: &ClientHandle, d: &PlayerData) -> Packet {
    let r = &d.row;
    let mut p = Packet::with_client(67, r.i32("UserID"));
    for k in ["GP", "Offer", "RichesOffer", "RichesRob", "Win", "Total", "Escape", "Attack", "Defence", "Agility", "Luck", "hp", "Hide"] {
        p.write_int(r.i32(k));
    }
    p.write_string(&r.str("Style"));
    p.write_string(&r.str("Colors"));
    p.write_string(&r.str("Skin"));
    p.write_bool(r.bool("IsShowConsortia"));
    p.write_int(r.i32("ConsortiaID"));
    p.write_string(&r.str("ConsortiaName"));
    p.write_int(r.i32("BadgeID"));
    p.write_int(0);
    p.write_int(0);
    p.write_int(r.i32("Nimbus"));
    p.write_string(&r.str("PvePermission"));
    p.write_string(&r.str("FightLabPermission"));
    p.write_int(r.i32("FightPower"));
    p.write_int(r.i32("apprenticeshipState"));
    p.write_int(r.i32("masterID"));
    p.write_string(&r.str("masterOrApprentices"));
    p.write_int(r.i32("graduatesCount"));
    p.write_string(&r.str("honourOfMaster"));
    p.write_int(r.i32("AchievementPoint"));
    p.write_string(&r.str("Honor"));
    p.write_datetime(&r.dt("LastSpaDate"));
    p.write_int(if r.is_null("charmGP") { 0 } else { r.i32("charmGP") });
    p.write_int(0);
    p.write_datetime(&r.opt_dt("ShopFinallyGottenTime").unwrap_or(now() - Duration::days(1)));
    p.write_int(r.i32("RichesRob") + r.i32("RichesOffer"));
    let m = &d.match_info;
    p.write_int(m.add_day_prestge);
    p.write_int(m.daily_win_count);
    p.write_int(m.daily_game_count);
    p.write_int(m.total_prestige);
    p.write_int(m.weekly_game_count);
    let t = &d.texp;
    for v in [t.spd, t.att, t.def, t.hp, t.luk, t.texp_task_count, t.texp_count] {
        p.write_int(v);
    }
    p.write_datetime(&t.texp_task_date);
    p.write_int(0);
    p.write_int(r.i32("evolutionGrade"));
    p.write_int(r.i32("evolutionExp"));
    c.send(&mut p);
    p
}

/// SendWeaklessGuildProgress: code 15.
pub fn send_weakless_guild_progress(c: &ClientHandle, id: i32, w: &[u8]) {
    let mut p = Packet::with_client(15, id);
    p.write_int(w.len() as i32);
    p.write(w);
    c.send(&mut p);
}

/// SendDateTime: code 5.
pub fn send_date_time(c: &ClientHandle) {
    let mut p = Packet::new(5);
    p.write_datetime(&now());
    c.send(&mut p);
}

/// SendDailyAward: code 13 (whether LastAward is not today).
pub fn send_daily_award(c: &ClientHandle, d: &PlayerData) {
    let mut p = Packet::new(13);
    p.write_bool(now().date() != d.row.dt("LastAward").date());
    p.write_int(0);
    c.send(&mut p);
}

/// SendUserRanks: code 34.
pub fn send_user_ranks(c: &ClientHandle, id: i32, ranks: &[UserRank]) {
    let mut p = Packet::with_client(34, id);
    p.write_int(ranks.len() as i32);
    for r in ranks {
        p.write_int(r.new_title_id);
        p.write_string(&r.name);
        p.write_datetime(&r.begin_date);
        if r.validate == 0 {
            p.write_datetime(&add_years(now(), 1));
        } else {
            p.write_datetime(&(r.begin_date + Duration::days(r.validate as i64)));
        }
    }
    c.send(&mut p);
}

fn add_years(d: NaiveDateTime, n: i32) -> NaiveDateTime {
    // DateTime.AddYears: Feb 29 becomes Feb 28
    d.with_year(d.year() + n).unwrap_or_else(|| (d - Duration::days(1)).with_year(d.year() + n).unwrap_or(d))
}

/// SendOpenVIP: code 92.
pub fn send_open_vip(c: &ClientHandle, d: &PlayerData) {
    let r = &d.row;
    let mut p = Packet::with_client(92, r.i32("UserID"));
    p.write_byte(r.i32("typeVIP") as u8);
    p.write_int(r.i32("VIPLevel"));
    p.write_int(r.i32("VIPExp"));
    p.write_datetime(&r.dt("VIPExpireDay"));
    p.write_datetime(&r.dt("LastDate"));
    p.write_int(d.vip_next_level_days_needed);
    p.write_bool(r.bool("CanTakeVipReward"));
    c.send(&mut p);
}

/// SendEnthrallLight: code 227.
pub fn send_enthrall_light(c: &ClientHandle) {
    let mut p = Packet::new(227);
    p.write_bool(false);
    p.write_int(0);
    p.write_bool(false);
    p.write_bool(false);
    c.send(&mut p);
}

/// SendAvatarCollect: code 402, sub-code 5. The avatar collection (PlayerAvatarCollection) is not
/// loaded yet: sent empty (what C# sends for a player without one).
pub fn send_avatar_collect(c: &ClientHandle) {
    let mut p = Packet::new(402);
    p.write_byte(5);
    p.write_int(0);
    c.send(&mut p);
}

/// SendEdictumVersion: code 75 when a notice is current; each id plus Random.Next(10000).
pub fn send_edictum_version(world: &World, c: &ClientHandle) {
    let today = now().date();
    let ids: Vec<i32> = world.edictums.lock().iter().filter(|e| e.end.date() > today && e.begin.date() <= today).map(|e| e.id).collect();
    if ids.is_empty() {
        return;
    }
    let mut p = Packet::new(75);
    p.write_int(ids.len() as i32);
    for id in ids {
        // Random.Next(10000): 0..9999
        p.write_int(id + (rand::random::<u32>() % 10000) as i32);
    }
    c.send(&mut p);
}

/// SendBufferList: code 186 (buffers with TemplateID > 100: GetAllBufferByTemplate).
pub fn send_buffer_list(c: &ClientHandle, id: i32, buffers: &[Buffer]) {
    let list: Vec<&Buffer> = buffers.iter().filter(|b| b.template_id > 100).collect();
    let mut p = Packet::with_client(186, id);
    p.write_int(list.len() as i32);
    for b in list {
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
    c.send(&mut p);
}

/// SendUpdateAchievementData: code 231.
pub fn send_update_achievement_data(c: &ClientHandle, id: i32, list: &[(i32, NaiveDateTime)]) {
    let mut p = Packet::with_client(231, id);
    p.write_int(list.len() as i32);
    for (aid, d) in list {
        p.write_int(*aid);
        p.write_int(d.year());
        p.write_int(d.month() as i32);
        p.write_int(d.day() as i32);
    }
    c.send(&mut p);
}

fn prop_date(world: &World, name: &str) -> NaiveDateTime {
    world.prop(name).and_then(ddt_core::db::parse_net_date).unwrap_or_else(ddt_core::netfmt::dt_min)
}

/// SendOpenNoviceActive(0, activeId, condition, awardGot, ...): code 258.
pub fn send_open_novice_active(world: &World, c: &ClientHandle, active_id: i32, condition: i32, award_got: i32) {
    let mut p = Packet::new(258);
    p.write_int(0);
    p.write_int(active_id);
    p.write_int(condition);
    p.write_int(award_got);
    let (s, e) = if active_id == 3 || active_id == 4 { ("EventStartMoney", "EventEndMoney") } else { ("EventStartDate", "EventEndDate") };
    p.write_datetime(&prop_date(world, s));
    p.write_datetime(&prop_date(world, e));
    c.send(&mut p);
}

/// SendUpdateFirstRecharge: code 259.
pub fn send_update_first_recharge(c: &ClientHandle, is_recharge: bool, is_get_award: bool) {
    let mut p = Packet::new(259);
    p.write_bool(is_recharge);
    p.write_bool(is_get_award);
    c.send(&mut p);
}

/// `{0:N1}` (invariant culture: group separators, one decimal).
fn n1(v: f32) -> String {
    let s = format!("{:.1}", v.abs());
    let (int, frac) = s.split_once('.').unwrap_or((&s, "0"));
    let mut g = String::new();
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            g.push(',');
        }
        g.push(ch);
    }
    format!("{}{g}.{frac}", if v < 0.0 && s != "0.0" { "-" } else { "" })
}

/// SendLeftRouleteOpen: code 137.
pub fn send_left_roulete_open(world: &World, c: &ClientHandle, e: &Extra) {
    let mut p = Packet::new(137);
    p.write_int(1);
    p.write_int(1);
    p.write_bool(true);
    p.write_int(if e.left_routte_rate as f64 > 0.0 { 0 } else { e.left_routte_count });
    p.write_string(&n1(e.left_routte_rate));
    for ch in world.prop("LeftRouterRateData").unwrap_or("").chars() {
        p.write_int(if ch == '.' || ch == '|' { 0 } else { ch.to_digit(10).map(|d| d as i32).unwrap_or(0) });
    }
    c.send(&mut p);
}

/// SendLeagueNotice: LEAGUE_START_NOTICE (42).
pub fn send_league_notice(c: &ClientHandle, id: i32, rest_count: i32, max_count: i32, type_: u8) {
    let mut p = Packet::with_client(42, id);
    p.write_byte(type_);
    p.write_int(rest_count);
    if type_ == 1 {
        p.write_int(max_count);
    }
    c.send(&mut p);
}

/// SendGuildMemberWeekOpenClose: ACTIVITY_SYSTEM (145), GuildMemberWeekPackageType.OPEN (7).
pub fn send_guild_member_week_open_close(c: &ClientHandle, user_id: i32) {
    let mut p = Packet::with_client(145, user_id);
    p.write_byte(7);
    p.write_bool(false);
    p.write_string("2022-05-29 06:10:50.170");
    p.write_string("2023-05-12 00:42:54.000");
    c.send(&mut p);
}

/// SendNecklaceStrength: NECKLACE_STRENGTH (95).
pub fn send_necklace_strength(c: &ClientHandle, d: &PlayerData) {
    let mut p = Packet::with_client(95, d.row.i32("UserID"));
    p.write_int(d.row.i32("necklaceExp"));
    p.write_int(d.row.i32("necklaceExpAdd"));
    c.send(&mut p);
}


/// SendUpdatePrivateInfo(info, GetMedalNum()): code 38.
pub fn send_update_private_info(c: &ClientHandle, d: &PlayerData) {
    let r = &d.row;
    let mut p = Packet::with_client(38, r.i32("UserID"));
    p.write_int(r.i32("Money") + r.i32("MoneyLock"));
    p.write_int(d.medal_num());
    p.write_int(r.i32("Score"));
    p.write_int(r.i32("Gold"));
    p.write_int(r.i32("GiftToken"));
    p.write_int(r.i32("damageScores"));
    // GameProperties.IsOpenPetScore (default true)
    p.write_int(r.i32("petScore"));
    p.write_int(r.i32("hardCurrency"));
    p.write_int(r.i32("myHonor"));
    c.send(&mut p);
}

/// SendUpdatePlayerProperty (PlayerProp.ViewCurrent): code 167. Card, suit, bead and suit
/// damage/armor parts are 0 (not ported).
pub fn send_update_player_property(c: &ClientHandle, d: &PlayerData) {
    let id = d.id();
    let mut p = Packet::with_client(167, id);
    p.write_int(id);
    for k in 0..4 {
        p.write_int(0);
        p.write_int(d.prop_texp[k]);
        p.write_int(0); // Card
        p.write_int(0); // Suit
    }
    for _ in 0..6 {
        p.write_int(0);
    }
    c.send(&mut p);
}

/// SendEatPetsInfo: PET (68) sub-code 33.
pub fn send_eat_pets_info(c: &ClientHandle, id: i32, e: Option<&ddt_core::R>) {
    let mut p = Packet::with_client(68, id);
    p.write_byte(33);
    for k in ["weaponExp", "weaponLevel", "clothesExp", "clothesLevel", "hatExp", "hatLevel"] {
        p.write_int(e.map(|r| r.i32(k)).unwrap_or(0));
    }
    c.send(&mut p);
}

/// GameProperties.ConvertStringArrayToIntArray.
fn prop_ints(world: &World, name: &str) -> Vec<i32> {
    world.prop(name).unwrap_or("").split(',').map(|v| v.trim().parse().unwrap_or(0)).collect()
}

/// SendChickenBoxOpen(ID, flushPrice, openCardPrice, eagleEyePrice): NEWCHICKENBOX_SYS (87).
pub fn send_chicken_box_open(world: &World, c: &ClientHandle, id: i32) {
    let open = prop_ints(world, "NewChickenOpenCardPrice");
    let eye = prop_ints(world, "NewChickenEagleEyePrice");
    let mut p = Packet::with_client(87, id);
    p.write_int(1);
    p.write_int(open.len() as i32);
    for v in open.iter().rev() {
        p.write_int(*v);
    }
    p.write_int(eye.len() as i32);
    for v in eye.iter().rev() {
        p.write_int(*v);
    }
    p.write_int(world.prop_i32("NewChickenFlushPrice"));
    p.write_datetime(&prop_date(world, "NewChickenEndTime"));
    c.send(&mut p);
}

/// SendLuckStarOpen: NEWCHICKENBOX_SYS (87), ACTIVITY_OPEN (25).
pub fn send_luck_star_open(c: &ClientHandle, id: i32) {
    let mut p = Packet::with_client(87, id);
    p.write_int(25);
    c.send(&mut p);
}

/// SendOpenWorldBoss(X, Y): WORLDBOSS_CMD (102), RoomMgr.WorldBossRoom in its initial state (no
/// world boss event is ported).
pub fn send_open_world_boss(c: &ClientHandle, x: i32, y: i32) {
    let mut p = Packet::new(102);
    p.write_byte(0); // OPEN
    p.write_string("0"); // BossResourceId
    p.write_int(0); // CurrentPve
    p.write_string("Thần thú");
    p.write_string("boss");
    p.write_int(0); // MaxBlood
    p.write_int(0);
    p.write_int(0);
    p.write_int(1);
    p.write_int(if x == 0 { 265 } else { x });
    p.write_int(if y == 0 { 1030 } else { y });
    p.write_datetime(&ddt_core::netfmt::dt_min()); // BeginTime
    p.write_datetime(&ddt_core::netfmt::dt_min()); // EndTime
    p.write_int(0); // FightTime
    p.write_bool(true); // FightOver
    p.write_bool(true); // RoomClose
    p.write_int(11573); // TicketId
    p.write_int(0); // NeedTicketCount
    p.write_int(15); // TimeCd
    p.write_int(1000); // ReviveMoney
    p.write_int(1);
    p.write_int(1);
    p.write_string("Tăng Sát Thương");
    p.write_int(30);
    p.write_string("Sát thương cơ bản tăng 200.");
    p.write_int(-1);
    p.write_bool(true);
    p.write_bool(false);
    c.send(&mut p);
}

/// SendSceneAddPlayer: SCENE_ADD_USER (18).
pub fn scene_add_player(d: &PlayerData) -> Packet {
    let r = &d.row;
    let mut p = Packet::with_client(18, r.i32("UserID"));
    p.write_int(r.i32("Grade"));
    p.write_bool(r.bool("Sex"));
    p.write_string(&r.str("NickName"));
    p.write_byte(r.i32("typeVIP") as u8);
    p.write_int(r.i32("VIPLevel"));
    p.write_string(&r.str("ConsortiaName"));
    p.write_int(r.i32("Offer"));
    p.write_int(r.i32("Win"));
    p.write_int(r.i32("Total"));
    p.write_int(r.i32("Escape"));
    p.write_int(r.i32("ConsortiaID"));
    p.write_int(r.i32("Repute"));
    let married = r.bool("IsMarried");
    p.write_bool(married);
    if married {
        p.write_int(r.i32("SpouseID"));
        p.write_string(&r.str("SpouseName"));
    }
    p.write_string(&r.str("UserName"));
    p.write_int(r.i32("FightPower"));
    p.write_int(r.i32("apprenticeshipState"));
    p
}

/// SendSceneRemovePlayer: SCENE_REMOVE_USER (21), empty.
pub fn scene_remove_player(id: i32) -> Packet {
    Packet::with_client(21, id)
}

/// SendUpdateRoomList: GAME_ROOM (94) sub-code 9. Rooms are phase 3: always the empty list.
pub fn send_update_room_list_empty(c: &ClientHandle) {
    let mut p = Packet::new(94);
    p.write_byte(9);
    p.write_int(0);
    p.write_int(0);
    c.send(&mut p);
}

/// SendGetUserGift: USER_GET_GIFTS (218).
pub fn send_get_user_gift(c: &ClientHandle, id: i32, charm_gp: i32, gifts: &[(i32, i32)]) {
    let mut p = Packet::new(218);
    p.write_int(id);
    p.write_int(charm_gp);
    p.write_int(gifts.len() as i32);
    for (t, n) in gifts {
        p.write_int(*t);
        p.write_int(*n);
    }
    c.send(&mut p);
}

#[cfg(test)]
mod tests {
    #[test]
    fn n1_like_net() {
        assert_eq!(super::n1(0.0), "0.0");
        assert_eq!(super::n1(1234.5), "1,234.5");
    }
}

/// WorldMgr.SendSysNotice(type, msg, ItemID, TemplateID, key): code 10 to every player here
/// (SendToAll); the C# callers then send the same packet to the Center.
pub fn send_sys_notice(world: &World, msg_type: i32, msg: &str, item_id: i32, template_id: i32, key: Option<&str>) {
    let tid = template_id.to_string();
    // string.IndexOf counts UTF-16 units
    let val = msg.find(&tid).map(|b| msg[..b].encode_utf16().count() as i32).unwrap_or(-1);
    let mut p = Packet::new(10);
    p.write_int(msg_type);
    p.write_string(&msg.replace(&tid, ""));
    p.write_byte(1);
    p.write_int(val);
    p.write_int(template_id);
    p.write_int(item_id);
    if let Some(k) = key.filter(|k| !k.is_empty()) {
        p.write_string(k);
    }
    let clients: Vec<_> = world.players.lock().values().cloned().collect();
    for c in clients {
        c.send(&mut p.clone());
    }
    world.send_center(&mut p);
}
