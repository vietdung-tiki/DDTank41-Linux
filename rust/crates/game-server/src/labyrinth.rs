//! The labyrinth (Warrior Fam Raid) outside the game: LabyrinthHandler (131), GamePlayer's
//! LoadLabyrinth / InitProcessAward / LabyrinthTryAgainMoney / CalculatorClearnOutLabyrinth, and
//! PlayerActives' clean-out timer (one tick a second, one floor every 120 ticks).
//!
//! The floors themselves: `update_labyrinth` / `out_labyrinth` (GamePlayer.UpdateLabyrinth /
//! OutLabyrinth, called by PVEGame through RoadPlayer).

use std::sync::Arc;
use std::time::Duration;

use chrono::NaiveDateTime;
use ddt_core::packet::Packet;
use ddt_core::{DbName, R};

use crate::client::ClientHandle;
use crate::player::PlayerData;
use crate::world::{now, World};
use crate::{out, props};

/// GamePlayer.labyrinthGolds: "item count|hard currency" of floor index (floor - 1). Only 40
/// entries for 99 floors.
pub const LABYRINTH_GOLDS: [(i32, i32); 40] = [
    (0, 0), (2, 2), (0, 0), (2, 2), (0, 0), (2, 3), (0, 0), (3, 3), (0, 0), (3, 4),
    (0, 0), (3, 4), (0, 0), (4, 5), (0, 0), (4, 5), (0, 0), (4, 6), (0, 0), (5, 6),
    (0, 0), (5, 7), (0, 0), (5, 7), (0, 0), (6, 8), (0, 0), (6, 8), (0, 0), (6, 10),
    (0, 0), (8, 10), (0, 0), (8, 11), (0, 0), (8, 11), (0, 0), (10, 12), (0, 0), (10, 12),
];

/// The double reward item (PropBag).
const DOUBLE_AWARD_ID: i32 = 11916;

/// UserLabyrinthInfo.
#[derive(Clone, Debug, Default)]
pub struct LabyInfo {
    pub user_id: i32,
    pub s_type: i32,
    pub my_progress: i32,
    pub my_ranking: i32,
    pub complete_challenge: bool,
    pub is_double_award: bool,
    pub current_floor: i32,
    pub accumulate_exp: i32,
    pub remain_time: i32,
    pub current_remain_time: i32,
    pub clean_out_all_time: i32,
    pub clean_out_gold: i32,
    pub try_again_complete: bool,
    pub is_in_game: bool,
    pub is_clean_out: bool,
    pub server_multiplying_power: bool,
    pub last_date: NaiveDateTime,
    pub process_award: String,
}

impl LabyInfo {
    fn from_row(r: &R) -> LabyInfo {
        LabyInfo {
            user_id: r.i32("UserID"),
            s_type: 0,
            my_progress: r.i32("myProgress"),
            my_ranking: r.i32("myRanking"),
            complete_challenge: r.bool("completeChallenge"),
            is_double_award: r.bool("isDoubleAward"),
            current_floor: r.i32("currentFloor"),
            accumulate_exp: r.i32("accumulateExp"),
            remain_time: r.i32("remainTime"),
            current_remain_time: r.i32("currentRemainTime"),
            clean_out_all_time: r.i32("cleanOutAllTime"),
            clean_out_gold: r.i32("cleanOutGold"),
            try_again_complete: r.bool("tryAgainComplete"),
            is_in_game: r.bool("isInGame"),
            is_clean_out: r.bool("isCleanOut"),
            server_multiplying_power: r.bool("serverMultiplyingPower"),
            last_date: r.dt("LastDate"),
            process_award: r.str("ProcessAward"),
        }
    }

    /// The SP_Users_Labyrinth_Add / SP_UpdateLabyrinthInfo parameters.
    fn params(&self) -> Vec<(&'static str, ddt_core::P)> {
        vec![
            ("@UserID", self.user_id.into()),
            ("@myProgress", self.my_progress.into()),
            ("@myRanking", self.my_ranking.into()),
            ("@completeChallenge", self.complete_challenge.into()),
            ("@isDoubleAward", self.is_double_award.into()),
            ("@currentFloor", self.current_floor.into()),
            ("@accumulateExp", self.accumulate_exp.into()),
            ("@remainTime", self.remain_time.into()),
            ("@currentRemainTime", self.current_remain_time.into()),
            ("@cleanOutAllTime", self.clean_out_all_time.into()),
            ("@cleanOutGold", self.clean_out_gold.into()),
            ("@tryAgainComplete", self.try_again_complete.into()),
            ("@isInGame", self.is_in_game.into()),
            ("@isCleanOut", self.is_clean_out.into()),
            ("@serverMultiplyingPower", self.server_multiplying_power.into()),
            ("@LastDate", self.last_date.into()),
            ("@ProcessAward", self.process_award.clone().into()),
        ]
    }

    /// UserLabyrinthInfo.isValidDate: LastDate is before today.
    fn is_valid_date(&self) -> bool {
        self.last_date.date() < now().date()
    }
}

/// GamePlayer.userLabyrinthInfo / ProcessLabyrinthAward and PlayerActives' labyrinth timer.
#[derive(Debug, Default)]
pub struct LabyState {
    pub info: Option<LabyInfo>,
    pub process_award: String,
    /// PlayerActives.int_0: the ticks left of the current floor (WarriorFamRaidTimeRemain at
    /// login, then 120 after each floor; never reset by a new clean-out).
    pub tick: i32,
    /// PlayerActives._labyrinthTimer: the running timer's generation (None when stopped).
    pub timer: Option<u64>,
    timer_gen: u64,
}

impl LabyState {
    pub fn new(world: &World) -> LabyState {
        LabyState { tick: world.prop_i32("WarriorFamRaidTimeRemain"), ..Default::default() }
    }
}

/// GamePlayer.InitProcessAward: "0-1-...-98", also kept as ProcessLabyrinthAward.
pub fn init_process_award(st: &mut LabyState) -> String {
    let s = (0..99).map(|i| i.to_string()).collect::<Vec<_>>().join("-");
    st.process_award = s.clone();
    s
}

/// GamePlayer.CreateExps: 660 + 690 * index, 99 floors.
pub fn create_exps() -> [i32; 99] {
    let mut a = [0; 99];
    for (i, v) in a.iter_mut().enumerate() {
        *v = 660 + 690 * i as i32;
    }
    a
}

/// GamePlayer.LoadLabyrinth(sType): SP_GetSingleLabyrinth, else a new row (SP_Users_Labyrinth_Add).
pub async fn load(world: &World, d: &mut PlayerData, s_type: i32) {
    if d.laby.info.is_some() {
        return;
    }
    let id = d.id();
    let row = match world.db.call(DbName::Player, "SP_GetSingleLabyrinth", &[("@ID", id.into())]).await {
        Ok(r) => r.rows().first().map(LabyInfo::from_row),
        Err(e) => {
            tracing::error!("SP_GetSingleUserLabyrinth: {e:#}");
            None
        }
    };
    let info = match row {
        Some(mut info) => {
            d.laby.process_award = info.process_award.clone();
            info.s_type = s_type;
            info
        }
        None => {
            let info = LabyInfo {
                user_id: id,
                s_type,
                complete_challenge: true,
                current_floor: 1,
                clean_out_gold: 50,
                try_again_complete: true,
                last_date: now(),
                process_award: init_process_award(&mut d.laby),
                ..Default::default()
            };
            if let Err(e) = world.db.call(DbName::Player, "SP_Users_Labyrinth_Add", &info.params()).await {
                tracing::error!("SP_Users_Labyrinth_Add: {e:#}");
            }
            info
        }
    };
    d.laby.info = Some(info);
}

/// SaveIntoDatabase's PlayerBussiness.UpdateLabyrinthInfo (once loaded). C# only writes it when
/// the character is dirty; here every save writes it.
pub async fn save(world: &World, d: &PlayerData) {
    if let Some(info) = &d.laby.info {
        if let Err(e) = world.db.call(DbName::Player, "SP_UpdateLabyrinthInfo", &info.params()).await {
            tracing::error!("SP_UpdateLabyrinthInfo: {e:#}");
        }
    }
}

/// AbstractPacketLib.SendLabyrinthUpdataInfo: 131 [2, ...].
pub fn send_update_info(c: &ClientHandle, id: i32, l: &LabyInfo) {
    let mut p = Packet::with_client(131, id);
    p.write_byte(2);
    p.write_int(l.my_progress);
    p.write_int(l.current_floor);
    p.write_bool(l.complete_challenge);
    p.write_int(l.remain_time);
    p.write_int(l.accumulate_exp);
    p.write_int(l.clean_out_all_time);
    p.write_int(l.clean_out_gold);
    p.write_int(l.my_ranking);
    p.write_bool(l.is_double_award);
    p.write_bool(l.is_in_game);
    p.write_bool(l.is_clean_out);
    p.write_bool(l.server_multiplying_power);
    c.send(&mut p);
}

fn send_info(c: &ClientHandle, d: &PlayerData) {
    if let Some(l) = &d.laby.info {
        send_update_info(c, d.id(), l);
    }
}

/// GamePlayer.LabyrinthTryAgainMoney: WarriorFamRaidPriceBig on an even floor below myProgress.
pub fn try_again_money(world: &World, l: &LabyInfo) -> i32 {
    let mut i = 0;
    while i < l.my_progress {
        if l.current_floor == i {
            return world.prop_i32("WarriorFamRaidPriceBig");
        }
        i += 2;
    }
    world.prop_i32("WarriorFamRaidPriceSmall")
}

/// GamePlayer.CalculatorClearnOutLabyrinth: 2 minutes a floor from currentFloor to myProgress.
fn calculator_clean_out(l: &mut LabyInfo) {
    let floors = (l.my_progress - l.current_floor + 1).max(0);
    let t = floors * 2 * 60;
    l.remain_time = t;
    l.current_remain_time = t;
    l.clean_out_all_time = t;
}

/// GamePlayer.AddHardCurrency.
fn add_hard_currency(c: &ClientHandle, d: &mut PlayerData, value: i32) {
    if value > 0 {
        d.row.set("hardCurrency", d.row.i32("hardCurrency") + value);
        props::on_properties_changed(c, d);
    }
}

/// `PropBag.GetItemByTemplateID(0, 11916) == null || !RemoveTemplate(11916, 1)`: true when the
/// item was there and one was taken (whether or not the double reward is on).
async fn take_double_award_item(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) -> bool {
    if d.prop.item_count(DOUBLE_AWARD_ID) == 0 {
        return false;
    }
    let ok = crate::quest::player_remove_template(world, d, DOUBLE_AWARD_ID, 1);
    crate::bag::commit_bags(world, c, d, &[0, 1, 11, 51]).await;
    ok
}

/// PlayerActives.method_1: the clean-out reward of currentFloor (exp, and on even floors the
/// 40002 copy drop with the floor's item count plus hard currency), then the 131 [7] report.
/// Err for the floors past the reward tables (C# IndexOutOfRangeException).
async fn award_floor(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) -> anyhow::Result<()> {
    let Some(l) = d.laby.info.as_ref() else { return Ok(()) };
    let floor = l.current_floor;
    let num = floor - 1;
    let exps = create_exps();
    if num < 0 || num as usize >= exps.len() || num as usize >= LABYRINTH_GOLDS.len() {
        anyhow::bail!("IndexOutOfRangeException: labyrinth floor {floor}");
    }
    let mut exp = exps[num as usize];
    let (mut count, mut hard) = LABYRINTH_GOLDS[num as usize];
    if !take_double_award_item(world, c, d).await {
        if let Some(l) = d.laby.info.as_mut() {
            l.is_double_award = false;
        }
    }
    let Some(l) = d.laby.info.as_mut() else { return Ok(()) };
    if l.is_double_award {
        exp *= 2;
        count *= 2;
        hard *= 2;
    }
    l.accumulate_exp += exp;
    // method_2: floor is even and at most myProgress
    let even = floor >= 0 && floor <= l.my_progress && floor % 2 == 0;
    let mut list: Vec<(i32, i32)> = Vec::new();
    if even {
        if let Some(items) = crate::drop::copy_drop(world, 40002, 2) {
            // AddTemplate(list, count, dungeonTypeGet): bound, Count = count, else by mail
            let mut full = Vec::new();
            let mut bags = Vec::new();
            for mut it in items {
                it.is_binds = true;
                it.count = count;
                list.push((it.template_id, it.count));
                match crate::mail::stack_or_add(world, d, it) {
                    Ok((bt, _)) => bags.push(bt),
                    Err(it) => full.push(it),
                }
            }
            crate::bag::commit_bags(world, c, d, &bags).await;
            crate::mail::bag_full_send_to_mail(world, c, d, full).await;
        }
        add_hard_currency(c, d, hard);
    }
    crate::fight::add_gp_x2(world, c, d, exp, false).await;
    // method_3
    let mut p = Packet::with_client(131, d.id());
    p.write_byte(7);
    p.write_int(floor);
    p.write_int(exp);
    p.write_int(list.len() as i32);
    for (tid, n) in &list {
        p.write_int(*tid);
        p.write_int(*n);
    }
    p.write_int(hard);
    c.send(&mut p);
    Ok(())
}

/// GamePlayer.CompleteGetAward(floor): `floor` "i" then ProcessAward's parts from `floor` on.
fn complete_get_award(info: &LabyInfo, floor: i32) -> String {
    let parts: Vec<&str> = info.process_award.split('-').collect();
    let mut text = vec!["i"; floor.max(0) as usize].join("-");
    for p in parts.iter().skip(floor.max(0) as usize) {
        text.push('-');
        text.push_str(p);
    }
    text
}

/// GamePlayer.UpdateLabyrinth(floor, m_missionInfoId, bigAward) (GamePlayer.cs:4387). Err for
/// the C# exceptions: labyrinthGolds has 40 entries (IndexOutOfRange past floor 40), floor 100
/// indexes exps[99], and `Out.SendLabyrinthUpdataInfo(userLabyrinthInfo.UserID, ...)` is a
/// NullReference without a labyrinth row.
pub async fn update_labyrinth(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, floor: i32, _m_mission_info_id: i32, big_award: bool) -> anyhow::Result<()> {
    let exps = create_exps();
    let num = if floor - 1 > exps.len() as i32 { exps.len() as i32 - 1 } else { floor - 1 };
    let num2 = num.max(0) as usize;
    let Some(&exp0) = exps.get(num2) else { anyhow::bail!("IndexOutOfRangeException: CreateExps()[{num2}]") };
    let Some(&(count0, hard0)) = LABYRINTH_GOLDS.get(num2) else { anyhow::bail!("IndexOutOfRangeException: labyrinthGolds[{num2}]") };
    let (mut num3, mut num4, mut num5) = (exp0, count0, hard0);
    if d.laby.info.is_some() {
        let floor = floor + 1;
        let award = complete_get_award(d.laby.info.as_ref().unwrap(), floor);
        d.laby.process_award = award.clone();
        d.laby.info.as_mut().unwrap().process_award = award;
        if !take_double_award_item(world, c, d).await {
            d.laby.info.as_mut().unwrap().is_double_award = false;
        }
        let l = d.laby.info.as_mut().unwrap();
        if l.is_double_award {
            num3 *= 2;
            num4 *= 2;
            num5 *= 2;
        }
        if floor > l.my_progress {
            l.my_progress = floor;
        }
        if floor > l.current_floor {
            l.current_floor = floor;
        }
        l.accumulate_exp += num3;
        let mut text2 = crate::bag::tr(world, "UpdateLabyrinth.Exp", &[&num3]);
        crate::fight::add_gp_x2(world, c, d, num3, false).await;
        if big_award {
            if let Some(list) = crate::drop::copy_drop(world, 40002, 2) {
                for mut item in list {
                    item.is_binds = true;
                    let name = item.template.map(|t| t.name.clone()).unwrap_or_default();
                    add_template_back_to_mail(world, c, d, item, num4).await;
                    text2 += &format!(", {name} x{num4}");
                }
            }
            add_hard_currency(c, d, num5);
            text2 = text2 + &crate::bag::tr(world, "UpdateLabyrinth.GoldLaby", &[]) + &num5.to_string();
        }
        out::send_message(c, 3, &text2);
    }
    let Some(l) = &d.laby.info else { anyhow::bail!("NullReferenceException: userLabyrinthInfo") };
    send_update_info(c, l.user_id, l);
    Ok(())
}

/// GamePlayer.AddTemplate(cloneItem, cloneItem.Template.BagType, count, backToMail: true):
/// the bag's AddTemplate, else (not a category 10 item) a mail. The SendItemNotice of an item
/// added while the room plays (quality >= 3: a 14 to the team or the whole world) is not ported.
async fn add_template_back_to_mail(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, item: crate::item::ItemInfo, count: i32) -> bool {
    let Some(t) = item.template else { return false };
    let bt = crate::bag::template_bag_type(t.category_id);
    if t.is_special() {
        return false;
    }
    let Some(bag) = d.bag_mut(bt) else { return false };
    if bag.add_template_all(&item, count) {
        crate::bag::commit_bag(world, c, d, bt).await;
        if t.quality >= 3 {
            tracing::warn!("UpdateLabyrinth: SendItemNotice({}) not ported", item.template_id);
        }
        return true;
    }
    if t.category_id != 10 {
        let m = crate::bag::tr(world, "GamePlayer.Msg18", &[]);
        crate::mail::send_items_to_mail(world, c, d, vec![item], Some(&m), Some(&m), crate::mail::MAIL_TYPE_BUY_ITEM).await;
    }
    false
}

/// GamePlayer.OutLabyrinth(isWin) (GamePlayer.cs:4320): the "try again" offer (131 [9]) after a
/// lost floor past the first, then ResetLabyrinth.
pub fn out_labyrinth(world: &World, c: &ClientHandle, d: &mut PlayerData, is_win: bool) {
    if let Some(l) = &d.laby.info {
        if !is_win && l.current_floor > 1 {
            let mut p = Packet::with_client(131, d.id());
            p.write_byte(9);
            p.write_int(try_again_money(world, l));
            c.send(&mut p);
        }
    }
    // ResetLabyrinth
    if d.laby.info.is_some() {
        let award = init_process_award(&mut d.laby);
        let l = d.laby.info.as_mut().unwrap();
        l.is_in_game = false;
        l.complete_challenge = false;
        l.process_award = award;
    }
}

/// PlayerActives.method_0 (CleantOutLabyrinth): (re)start the 1 s timer.
fn start_timer(world: &Arc<World>, c: &Arc<ClientHandle>, d: &mut PlayerData) {
    d.laby.timer_gen += 1;
    let gen = d.laby.timer_gen;
    d.laby.timer = Some(gen);
    let world = world.clone();
    let weak = Arc::downgrade(c);
    tokio::spawn(async move {
        let start = tokio::time::Instant::now() + Duration::from_secs(1);
        let mut iv = tokio::time::interval_at(start, Duration::from_secs(1));
        loop {
            iv.tick().await;
            let Some(c) = weak.upgrade() else { break };
            let Some(pl) = c.player() else { break };
            let mut g = pl.data.lock().await;
            let Some(d) = g.as_mut() else { break };
            if d.laby.timer != Some(gen) {
                break;
            }
            // LabyrinthCheck catches and prints
            if let Err(e) = update_time(&world, &c, d).await {
                println!("LabyrinthCheck: {e}");
            }
        }
    });
}

/// PlayerActives.StopLabyrinthTimer.
fn stop_timer(d: &mut PlayerData) {
    d.laby.timer = None;
}

/// PlayerActives.UpdateLabyrinthTime (a timer tick).
async fn update_time(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) -> anyhow::Result<()> {
    let Some(l) = d.laby.info.as_mut() else { return Ok(()) };
    l.is_clean_out = true;
    l.is_in_game = true;
    if l.remain_time > 0 && l.current_remain_time > 0 {
        l.remain_time -= 1;
        l.current_remain_time -= 1;
        d.laby.tick -= 1;
    }
    if d.laby.tick == 0 {
        award_floor(world, c, d).await?;
        d.laby.tick = 120;
        let mut stop = false;
        if let Some(l) = d.laby.info.as_mut() {
            l.current_floor += 1;
            if l.current_floor > l.my_progress {
                l.current_floor = l.my_progress;
                l.is_clean_out = false;
                l.is_in_game = false;
                l.complete_challenge = false;
                l.remain_time = 0;
                l.current_remain_time = 0;
                l.clean_out_all_time = 0;
                stop = true;
            }
        }
        if stop {
            stop_timer(d);
        }
    }
    send_info(c, d);
    Ok(())
}

/// PlayerActives.StopCleantOutLabyrinth.
fn stop_clean_out(c: &ClientHandle, d: &mut PlayerData) {
    if let Some(l) = d.laby.info.as_mut() {
        l.is_clean_out = false;
    }
    send_info(c, d);
    stop_timer(d);
}

/// PlayerActives.SpeededUpCleantOutLabyrinth: every floor left at once.
async fn speeded_up_clean_out(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData) -> anyhow::Result<()> {
    let Some(l) = d.laby.info.as_mut() else { return Ok(()) };
    l.is_clean_out = false;
    l.is_in_game = false;
    l.complete_challenge = false;
    l.remain_time = 0;
    l.current_remain_time = 0;
    l.clean_out_all_time = 0;
    // for (i = currentFloor; i <= myProgress; i++) { method_1(); currentFloor++; }
    let mut i = l.current_floor;
    while d.laby.info.as_ref().map(|l| i <= l.my_progress).unwrap_or(false) {
        award_floor(world, c, d).await?;
        if let Some(l) = d.laby.info.as_mut() {
            l.current_floor += 1;
        }
        i += 1;
    }
    if let Some(l) = d.laby.info.as_mut() {
        l.current_floor = l.my_progress;
    }
    send_info(c, d);
    stop_timer(d);
    Ok(())
}

/// LabyrinthHandler (131): `int type` (LabyrinthPackageType), then its fields.
pub async fn handle(world: &Arc<World>, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let t = pkg.read_int()?;
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    load(world, d, 0).await;
    match t {
        // DOUBLE_REWARD
        1 => {
            let flag = pkg.read_bool()?;
            if d.prop.item_count(DOUBLE_AWARD_ID) == 0 {
                return Ok(());
            }
            let already = d.laby.info.as_ref().map(|l| l.is_double_award).unwrap_or(false);
            if flag && !already && take_double_award_item(world, c, d).await {
                if let Some(l) = d.laby.info.as_mut() {
                    l.is_double_award = flag;
                }
            }
            send_info(c, d);
        }
        // REQUEST_UPDATE
        2 => {
            let valid = d.laby.info.as_ref().map(|l| l.is_valid_date()).unwrap_or(false);
            if valid {
                let award = init_process_award(&mut d.laby);
                if let Some(l) = d.laby.info.as_mut() {
                    l.complete_challenge = true;
                    l.accumulate_exp = 0;
                    l.is_in_game = false;
                    l.current_floor = 1;
                    l.try_again_complete = true;
                    l.last_date = now();
                    l.process_award = award;
                }
            }
            if let Some(l) = d.laby.info.as_mut() {
                calculator_clean_out(l);
            }
            send_info(c, d);
        }
        // CLEAN_OUT
        3 => {
            let price = world.prop_i32("WarriorFamRaidDDTPrice");
            if d.row.i32("GiftToken") < price {
                out::send_message(c, 0, &tr("Labyrinth.Msg1"));
                stop_clean_out(c, d);
            } else {
                if let Some(l) = d.laby.info.as_mut() {
                    l.is_clean_out = true;
                }
                crate::bag::remove_gift_token(c, d, price);
                start_timer(world, c, d);
            }
        }
        // SPEEDED_UP_CLEAN_OUT
        4 => {
            let Some(l) = d.laby.info.as_ref() else { return Ok(()) };
            if !l.is_clean_out {
                out::send_message(c, 0, &tr("Labyrinth.Msg2"));
                return Ok(());
            }
            let minutes = (l.current_remain_time / 60).abs();
            let value = world.prop_i32("WarriorFamRaidPricePerMin").wrapping_mul(minutes);
            if crate::actives::money_direct(world, c, d, value).await {
                speeded_up_clean_out(world, c, d).await?;
            }
        }
        // STOP_CLEAN_OUT
        5 => stop_clean_out(c, d),
        // RESET_LABYRINTH
        6 => {
            if d.laby.info.as_ref().map(|l| l.try_again_complete).unwrap_or(false) {
                let award = init_process_award(&mut d.laby);
                if let Some(l) = d.laby.info.as_mut() {
                    l.current_floor = 1;
                    l.accumulate_exp = 0;
                    l.try_again_complete = false;
                    l.process_award = award;
                }
                out::send_message(c, 0, &tr("Labyrinth.Msg4"));
                send_info(c, d);
            } else {
                out::send_message(c, 0, &tr("Labyrinth.Msg5"));
            }
        }
        // TRY_AGAIN
        9 => {
            let again = pkg.read_bool()?;
            pkg.read_bool()?;
            if again {
                let value = d.laby.info.as_ref().map(|l| try_again_money(world, l)).unwrap_or(0);
                if crate::shop::remove_money(world, c, d, value).await > 0 {
                    if let Some(l) = d.laby.info.as_mut() {
                        l.complete_challenge = true;
                        l.is_in_game = true;
                    }
                    out::send_message(c, 0, &tr("Labyrinth.Msg6"));
                }
            } else {
                out::send_message(c, 0, &tr("Labyrinth.Msg4"));
            }
        }
        _ => println!("LabyrinthPackageType: {}", type_name(t)),
    }
    Ok(())
}

/// LabyrinthPackageType's enum name (Console.WriteLine of the enum), the number when undefined.
fn type_name(t: i32) -> String {
    match t {
        7 => "PUSH_CLEAN_OUT_INFO".into(),
        8 => "CLEAN_OUT_COMPLETE".into(),
        _ => t.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn process_award_and_exps() {
        let mut st = super::LabyState::default();
        let s = super::init_process_award(&mut st);
        assert!(s.starts_with("0-1-2-"));
        assert!(s.ends_with("-97-98"));
        assert_eq!(st.process_award, s);
        let e = super::create_exps();
        assert_eq!(e[0], 660);
        assert_eq!(e[1], 1350);
        assert_eq!(e[98], 660 + 690 * 98);
    }
}
