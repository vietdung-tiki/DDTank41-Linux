//! C#: Fighting.Server/Rooms/ProxyRoomMgr.cs (+ IAction.cs, AddRoomAction.cs, RemoveRoomAction.cs)
//! -- matchmaking. C#'s statics are thread-locals of the core thread; the room thread's loop body
//! is [`room_tick`], called every 20 ms by [`crate::net`] or by the replay harness.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use game_logic::prelude::*;

use super::proxy_room::ProxyRoom;
use crate::console::console_line;
use crate::games::game_mgr;
use crate::guild::GuildMgr;

/// C#: ProxyRoomMgr.cs:17
pub const THREAD_INTERVAL: i64 = 20;
/// C#: ProxyRoomMgr.cs:19
pub const PICK_UP_INTERVAL: i64 = 5000;
/// C#: ProxyRoomMgr.cs:27
pub const CLEAR_ROOM_INTERVAL: i64 = 250;

/// C#: Rooms/IAction.cs + the two implementations.
pub enum RoomAction {
    /// C#: AddRoomAction.cs
    AddRoom(Rc<ProxyRoom>),
    /// C#: RemoveRoomAction.cs
    RemoveRoom(Rc<ProxyRoom>),
}

impl RoomAction {
    fn execute(&self) {
        match self {
            // C#: AddRoomAction.cs:12
            RoomAction::AddRoom(m_room) => {
                add_room_unsafe(m_room);
                if m_room.start_with_npc.get() {
                    start_with_npc_unsafe(m_room);
                } else if m_room.is_auto_bot() {
                    start_bot_with_waiting_room_unsafe(m_room);
                } else {
                    request_auto_bot_if_no_wait_unsafe(m_room);
                }
            }
            // C#: RemoveRoomAction.cs:12
            RoomAction::RemoveRoom(m_room) => {
                remove_room_unsafe(m_room.room_id());
                m_room.dispose();
            }
        }
    }
}

struct State {
    /// C#: 25 `AUTO_BOT_WAIT_TICKS` (static readonly, read by the type initializer)
    auto_bot_wait_ticks: Option<i32>,
    /// C#: 29 `startWithNpc` (the "thread running" flag)
    start_with_npc: bool,
    /// C#: 31
    server_id: i32,
    /// C#: 33
    m_action_queue: VecDeque<RoomAction>,
    /// C#: 37
    m_rooms: NetDict<i32, Rc<ProxyRoom>>,
    /// C#: 39
    room_index: i32,
    /// C#: 41
    m_next_pick_tick: i64,
    /// C#: 43
    m_next_clear_tick: i64,
}

thread_local! {
    static S: RefCell<State> = RefCell::new(State {
        auto_bot_wait_ticks: None,
        start_with_npc: false,
        server_id: 1,
        m_action_queue: VecDeque::new(),
        m_rooms: NetDict::new(),
        room_index: 0,
        m_next_pick_tick: 0,
        m_next_clear_tick: 0,
    });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    S.with(|s| f(&mut s.borrow_mut()))
}

/// C#: ProxyRoomMgr.cs:25 / 388 `AUTO_BOT_WAIT_TICKS = ReadAutoBotWaitTicks()` (type initializer).
pub fn auto_bot_wait_ticks() -> i32 {
    if let Some(v) = with(|s| s.auto_bot_wait_ticks) {
        return v;
    }
    let v = read_auto_bot_wait_ticks();
    with(|s| s.auto_bot_wait_ticks = Some(v));
    v
}

/// C#: ProxyRoomMgr.cs:388
fn read_auto_bot_wait_ticks() -> i32 {
    let seconds = match bussiness::app_setting("AutoBotWaitSeconds").and_then(|s| s.trim().parse::<i32>().ok()) {
        Some(s) => s,
        None => return 4,
    };
    if seconds <= 0 {
        0
    } else {
        (seconds.wrapping_mul(1000).wrapping_add(PICK_UP_INTERVAL as i32 - 1)) / PICK_UP_INTERVAL as i32
    }
}

/// C#: ProxyRoomMgr.cs:45 (the thread object is the caller's loop)
pub fn setup() -> bool {
    true
}

/// C#: ProxyRoomMgr.cs:51 + the first lines of RoomThread (:80-81): both counters start at "now".
pub fn start(now: i64) {
    with(|s| {
        if !s.start_with_npc {
            s.start_with_npc = true;
            s.m_next_clear_tick = now;
            s.m_next_pick_tick = now;
        }
    });
}

/// C#: ProxyRoomMgr.cs:60
pub fn stop() {
    with(|s| s.start_with_npc = false);
}

/// C#: ProxyRoomMgr.cs:69
pub fn add_action(action: RoomAction) {
    with(|s| s.m_action_queue.push_back(action));
}

/// Sets both next-run counters (the replay harness does this at step 0, like the thread start).
pub fn set_next_ticks(pick: i64, clear: i64) {
    with(|s| {
        s.m_next_pick_tick = pick;
        s.m_next_clear_tick = clear;
    });
}

/// C#: ProxyRoomMgr.cs:77 `RoomThread`, one iteration without the pacing (the `try` body and its
/// catch). `start` = TickHelper.GetTickCount() at the top of the iteration.
pub fn room_tick(start: i64) {
    let r = game_logic::try_catch(|| {
        execute_actions();
        let pick = with(|s| {
            if s.m_next_pick_tick <= start {
                s.m_next_pick_tick += PICK_UP_INTERVAL;
                true
            } else {
                false
            }
        });
        if pick {
            pick_up_rooms(start);
        }
        let clear = with(|s| {
            if s.m_next_clear_tick <= start {
                s.m_next_clear_tick += CLEAR_ROOM_INTERVAL;
                true
            } else {
                false
            }
        });
        if clear {
            clear_rooms(start);
            clear_auto_bot_rooms();
        }
    });
    if r.is_none() {
        tracing::error!("Room Mgr Thread Error:");
    }
}

/// C#: ProxyRoomMgr.cs:119
fn execute_actions() {
    let actions: Vec<RoomAction> = with(|s| s.m_action_queue.drain(..).collect());
    for action in actions.iter() {
        if game_logic::try_catch(|| action.execute()).is_none() {
            tracing::error!("RoomMgr execute action error:");
        }
    }
}

/// C#: ProxyRoomMgr.cs:148
fn pick_up_rooms(_long_2: i64) {
    let wait_match_room_unsafe = get_wait_match_room_unsafe();
    for red in wait_match_room_unsafe.iter() {
        let min_value = i32::MIN;
        let mut match_room: Option<Rc<ProxyRoom>> = None;
        if red.is_playing.get() {
            continue;
        }
        if red.room_type.get() == ERoomType::Match {
            let gt = red.game_type.get();
            if gt == EGameType::Guild {
                for current in wait_match_room_unsafe.iter() {
                    if (current.guild_id.get() == 0 || current.guild_id.get() != red.guild_id.get())
                        && !Rc::ptr_eq(current, red)
                        && current.game_type.get() == EGameType::Guild
                        && red.game_type.get() == EGameType::Guild
                        && !current.is_playing.get()
                        && current.player_count.get() == red.player_count.get()
                        && !red.is_auto_bot()
                        && !current.is_auto_bot()
                        && red.zone_id() == current.zone_id()
                        && current.player_count.get() > 1
                    {
                        let num9 = GuildMgr::find_guild_relation_ship(red.guild_id.get(), current.guild_id.get()) + 1;
                        let game_type = current.game_type.get().0;
                        let num2 = net_abs(red.fight_power.get().wrapping_sub(current.fight_power.get()));
                        let num4 = net_abs(red.avg_level.get().wrapping_sub(current.avg_level.get()));
                        let num6 = 10000;
                        if num9.wrapping_mul(num6).wrapping_add(game_type.wrapping_mul(1000)).wrapping_add(num2).wrapping_add(num4) > min_value {
                            match_room = Some(current.clone());
                            // C#: the `break` is commented out: the last qualifying room wins
                        }
                    }
                }
            } else if gt == EGameType::ALL {
                for blue in wait_match_room_unsafe.iter() {
                    if !Rc::ptr_eq(blue, red)
                        && !red.is_auto_bot()
                        && blue.player_count.get() == red.player_count.get()
                        && !blue.is_playing.get()
                        && !blue.is_cross_zone.get()
                        && blue.zone_id() == red.zone_id()
                        && (blue.game_type.get() == EGameType::ALL || blue.game_type.get() == EGameType::Free)
                    {
                        let score = calculate_score(red, blue);
                        if score < 2 && red.pick_up_count.get() < 3 && !blue.is_auto_bot() {
                            match_room = Some(blue.clone());
                        }
                    }
                }
            } else if !red.is_auto_bot() && !red.start_with_npc.get() {
                let unsafe_with_result = get_math_room_unsafe_with_result(red);
                if let Some(r) = unsafe_with_result {
                    match_room = Some(r);
                } else {
                    red.pick_up_rate_level.set(red.pick_up_rate_level.get() + 1);
                    red.pick_up_rate.set(red.pick_up_rate.get() + 10);
                }
            }
        }
        if let Some(m) = match_room {
            start_match_game(red, &m);
            continue;
        }
        if !red.is_cross_zone.get() {
            if red.pick_up_count.get() >= auto_bot_wait_ticks() && can_request_auto_bot(red) {
                request_auto_bot_unsafe(red);
            } else if red.start_with_npc.get() && !red.is_auto_bot() {
                if !try_start_with_bots_unsafe(red, &wait_match_room_unsafe) {
                    red.pick_up_npc_total.set(red.pick_up_npc_total.get() + 1);
                    console_line(&format!("Fight with AutoBot No.{} - Step: {} is error no room", red.npc_id(), red.pick_up_npc_total.get()));
                    if red.pick_up_npc_total.get() > 3 {
                        red.start_with_npc.set(false);
                        red.pick_up_npc_total.set(0);
                    }
                }
            }
        }
        if red.is_auto_bot() && !red.is_playing.get() {
            red.pick_up_count.set(red.pick_up_count.get() - 1);
        } else {
            red.pick_up_count.set(red.pick_up_count.get() + 1);
        }
    }
}

/// `Math.Abs(int)` (OverflowException for int.MinValue).
fn net_abs(v: i32) -> i32 {
    if v == i32::MIN {
        panic!("OverflowException: Negating the minimum value of a twos complement number is invalid.");
    }
    v.abs()
}

/// C#: ProxyRoomMgr.cs:260
fn calculate_score(red: &ProxyRoom, blue: &ProxyRoom) -> i32 {
    if red.pick_up_count.get() < 3 {
        let fight_power = net_abs(red.fight_power.get().wrapping_sub(blue.fight_power.get()));
        let rl = red.fight_power.get().to_string().len();
        let bl = blue.fight_power.get().to_string().len();
        if rl < 5 && bl < 5 && fight_power < 10000 {
            return 1;
        }
        if rl > 5 && bl > 5 && fight_power < 100000 {
            return 1;
        }
        if rl > 6 && bl > 6 && fight_power < 600000 {
            return 1;
        }
    }
    net_abs(red.avg_level.get().wrapping_sub(blue.avg_level.get()))
}

/// C#: ProxyRoomMgr.cs:283
fn clear_rooms(_tick: i64) {
    let proxy_room_list: Vec<Rc<ProxyRoom>> = with(|s| s.m_rooms.values().filter(|r| !r.is_playing.get() && r.game().is_some()).cloned().collect());
    for proxy_room in proxy_room_list.iter() {
        with(|s| s.m_rooms.remove(&proxy_room.room_id()));
        if game_logic::try_catch(|| proxy_room.dispose()).is_none() {
            tracing::error!("Room dispose error:");
        }
    }
}

/// C#: ProxyRoomMgr.cs:307
fn clear_auto_bot_rooms() {
    let proxy_room_list: Vec<Rc<ProxyRoom>> = with(|s| s.m_rooms.values().filter(|r| !r.is_playing.get() && r.pick_up_count.get() < -1).cloned().collect());
    for proxy_room in proxy_room_list.iter() {
        with(|s| s.m_rooms.remove(&proxy_room.room_id()));
        if game_logic::try_catch(|| proxy_room.dispose()).is_none() {
            tracing::error!("Room dispose error:");
        }
    }
}

/// C#: ProxyRoomMgr.cs StartMatchGame(proxyRoom_0, proxyRoom_1) = StartMatchGame(proxyRoom_0, null, proxyRoom_1)
fn start_match_game(proxy_room_0: &Rc<ProxyRoom>, proxy_room_1: &Rc<ProxyRoom>) {
    start_match_game_with(proxy_room_0, None, proxy_room_1);
}

/// C#: ProxyRoomMgr.cs StartMatchGame(proxyRoom_0, allies, proxyRoom_1): `allies` is an AutoBot room whose bots join
/// proxyRoom_0's side, or None.
fn start_match_game_with(proxy_room_0: &Rc<ProxyRoom>, allies: Option<&Rc<ProxyRoom>>, proxy_room_1: &Rc<ProxyRoom>) {
    let server_id = with(|s| s.server_id);
    let map_index = MapMgr::get_map_index(0, 0, server_id);
    let mut game_type = EGameType::Free;
    let room_type = ERoomType::Match;
    if proxy_room_0.game_type.get() == proxy_room_1.game_type.get() {
        game_type = proxy_room_0.game_type.get();
    }
    let mut red = proxy_room_0.get_players();
    if let Some(a) = allies {
        red.extend(a.get_players());
    }
    let game = game_mgr::start_battle_game(&red, proxy_room_0, allies, &proxy_room_1.get_players(), proxy_room_1, map_index, room_type, game_type, 2);
    if let Some(game) = game {
        proxy_room_1.start_game(&game);
        if let Some(a) = allies {
            a.start_game(&game);
        }
        proxy_room_0.start_game(&game);
        if game.game_type() == EGameType::Guild {
            let c1 = proxy_room_0.get_players()[0].player_character().consortia_id.get();
            let c2 = proxy_room_1.get_players()[0].player_character().consortia_id.get();
            proxy_room_0.client().send_consortia_ally(c1, c2, game.id());
        }
    }
}

/// C#: ProxyRoomMgr.cs TryStartWithBotsUnsafe: starts `red` (waiting for its requested AutoBot rooms) once they are
/// all there: the enemy bots (NpcId, WantedBotCount players) and, when asked for, the ally bots (AllyNpcId,
/// AllyBotCount players).
fn try_start_with_bots_unsafe(red: &Rc<ProxyRoom>, rooms: &[Rc<ProxyRoom>]) -> bool {
    let mut enemies: Option<&Rc<ProxyRoom>> = None;
    let mut allies: Option<&Rc<ProxyRoom>> = None;
    for bot in rooms.iter() {
        if Rc::ptr_eq(bot, red) || !bot.is_auto_bot() || bot.is_playing.get() || bot.game().is_some() {
            continue;
        }
        if enemies.is_none() && bot.npc_id() == red.npc_id() && bot.player_count.get() == red.wanted_bot_count() {
            enemies = Some(bot);
        } else if allies.is_none() && red.ally_bot_count.get() > 0 && bot.npc_id() == red.ally_npc_id() && bot.player_count.get() == red.ally_bot_count.get() {
            allies = Some(bot);
        }
    }
    let enemies = match enemies {
        Some(e) if !(red.ally_bot_count.get() > 0 && allies.is_none()) => e,
        _ => return false,
    };
    let with_allies = if allies.is_some() { format!(" and {} ally bots", red.ally_bot_count.get()) } else { String::new() };
    console_line(&format!("Start fight with AutoBot No.{}{}. RoomType: {}, GameType: {}", red.npc_id(), with_allies, red.room_type.get().0, red.game_type.get().0));
    start_match_game_with(red, allies, enemies);
    true
}

/// C#: ProxyRoomMgr.cs:352
pub fn start_with_npc_unsafe(room: &Rc<ProxyRoom>) {
    let npc_id = room.npc_id();
    let room_unsafe = get_room_unsafe(room.room_id());
    for proxy_room_1 in get_wait_match_room_unsafe().iter() {
        if proxy_room_1.is_auto_bot() && !proxy_room_1.is_playing.get() && proxy_room_1.game().is_none() && proxy_room_1.npc_id() == npc_id {
            console_line(&format!("Start fight with AutoBot or VPlayer No.{npc_id} "));
            // C#: StartMatchGame(roomUnsafe, ...) dereferences roomUnsafe (null if not registered)
            let r = room_unsafe.as_ref().expect("NullReferenceException: roomUnsafe");
            start_match_game(r, proxy_room_1);
        }
    }
}

/// C#: ProxyRoomMgr.cs:366
fn can_request_auto_bot(room: &ProxyRoom) -> bool {
    !room.start_with_npc.get() && !room.is_auto_bot() && !room.is_cross_zone.get() && room.room_type.get() == ERoomType::Match && room.npc_id() > 0 && room.game_type.get() != EGameType::Guild
}

/// C#: ProxyRoomMgr.cs:372
fn request_auto_bot_unsafe(red: &ProxyRoom) {
    red.start_with_npc.set(true);
    red.client().send_begin_fight_npc(red.self_id.get(), red.room_type.get().0, red.game_type.get().0, red.npc_id(), red.wanted_bot_count());
    if red.ally_bot_count.get() > 0 {
        red.client().send_begin_fight_npc(red.self_id.get(), red.room_type.get().0, red.game_type.get().0, red.ally_npc_id(), red.ally_bot_count.get());
    }
    let with_allies = if red.ally_bot_count.get() > 0 { format!(" with {} ally bots", red.ally_bot_count.get()) } else { String::new() };
    console_line(&format!("Call AutoBot No.{}{}", red.npc_id(), with_allies));
}

/// C#: ProxyRoomMgr.cs:380
pub fn request_auto_bot_if_no_wait_unsafe(room: &ProxyRoom) {
    if auto_bot_wait_ticks() == 0 && can_request_auto_bot(room) {
        request_auto_bot_unsafe(room);
    }
}

/// C#: ProxyRoomMgr.cs:401
pub fn start_bot_with_waiting_room_unsafe(bot: &Rc<ProxyRoom>) {
    let waiting = get_wait_match_room_unsafe();
    for red in waiting.iter() {
        if !Rc::ptr_eq(red, bot) && !red.is_auto_bot() && red.start_with_npc.get() && !red.is_playing.get() && (red.npc_id() == bot.npc_id() || (red.ally_bot_count.get() > 0 && red.ally_npc_id() == bot.npc_id())) {
            // the other bot room (enemies or allies) may not be there yet: then its own arrival starts it
            if try_start_with_bots_unsafe(red, &waiting) {
                return;
            }
        }
    }
}

/// C#: ProxyRoomMgr.cs:414
pub fn add_room_unsafe(room: &Rc<ProxyRoom>) -> bool {
    with(|s| {
        if s.m_rooms.contains_key(&room.room_id()) {
            return false;
        }
        s.m_rooms.insert(room.room_id(), room.clone());
        true
    })
}

/// C#: ProxyRoomMgr.cs:424
pub fn remove_room_unsafe(room_id: i32) -> bool {
    with(|s| s.m_rooms.remove(&room_id).is_some())
}

/// C#: ProxyRoomMgr.cs:434
pub fn get_room_unsafe(room_id: i32) -> Option<Rc<ProxyRoom>> {
    with(|s| s.m_rooms.get(&room_id).cloned())
}

/// C#: ProxyRoomMgr.cs:443 / 451
pub fn get_all_room() -> Vec<Rc<ProxyRoom>> {
    with(|s| s.m_rooms.values().cloned().collect())
}

/// C#: ProxyRoomMgr.cs:458
pub fn get_wait_match_room_unsafe() -> Vec<Rc<ProxyRoom>> {
    with(|s| s.m_rooms.values().filter(|r| !r.is_playing.get() && r.game().is_none()).cloned().collect())
}

/// C#: ProxyRoomMgr.cs:471
pub fn get_wait_match_room_without_bot_unsafe(room_compare: &ProxyRoom) -> Vec<Rc<ProxyRoom>> {
    with(|s| {
        s.m_rooms
            .values()
            .filter(|r| {
                !r.is_playing.get()
                    && r.game().is_none()
                    && !r.is_auto_bot()
                    && !r.start_with_npc.get()
                    && r.is_cross_zone.get() == room_compare.is_cross_zone.get()
                    && (r.is_cross_zone.get() || r.zone_id() == room_compare.zone_id())
            })
            .cloned()
            .collect()
    })
}

/// C#: ProxyRoomMgr.cs:484
pub fn get_math_room_unsafe_with_result(room_compare: &Rc<ProxyRoom>) -> Option<Rc<ProxyRoom>> {
    let mut source: Vec<Rc<ProxyRoom>> = Vec::new();
    let mut flag = false;
    let without_bot_unsafe = get_wait_match_room_without_bot_unsafe(room_compare);
    for proxy_room2 in without_bot_unsafe.iter() {
        if !proxy_room2.is_playing.get()
            && proxy_room2.game().is_none()
            && !Rc::ptr_eq(proxy_room2, room_compare)
            && (proxy_room2.pick_up_rate_level.get() >= room_compare.pick_up_rate_level.get() || room_compare.pick_up_rate_level.get() == 1)
            && proxy_room2.player_count.get() == room_compare.player_count.get()
        {
            let num2 = room_compare.avg_level.get().wrapping_sub(room_compare.pick_up_rate_level.get());
            let num4 = room_compare.avg_level.get().wrapping_add(room_compare.pick_up_rate_level.get());
            if proxy_room2.avg_level.get() >= num2 && proxy_room2.avg_level.get() <= num4 {
                source.push(proxy_room2.clone());
                flag = true;
            }
        }
    }
    if source.is_empty() {
        for proxy_room in without_bot_unsafe.iter() {
            if !proxy_room.is_playing.get()
                && proxy_room.game().is_none()
                && !Rc::ptr_eq(proxy_room, room_compare)
                && (proxy_room.pick_up_rate.get() >= room_compare.pick_up_rate.get() || room_compare.pick_up_rate.get() == 1)
                && proxy_room.player_count.get() == room_compare.player_count.get()
            {
                let fp = room_compare.fight_power.get();
                let rate = room_compare.pick_up_rate.get();
                let num1 = fp.wrapping_sub((fp / 100).wrapping_mul(rate));
                let num3 = fp.wrapping_add((fp / 100).wrapping_mul(rate));
                if proxy_room.fight_power.get() >= num1 && proxy_room.fight_power.get() <= num3 {
                    source.push(proxy_room.clone());
                }
            }
        }
    }
    if source.is_empty() {
        return None;
    }
    // LINQ OrderBy: a stable sort
    if flag {
        source.sort_by_key(|a| a.avg_level.get());
    } else {
        source.sort_by_key(|a| a.fight_power.get());
    }
    let n = source.len();
    Some(source[n / 2].clone())
}

/// C#: ProxyRoomMgr.cs:525
pub fn next_room_id() -> i32 {
    with(|s| {
        s.room_index = s.room_index.wrapping_add(1);
        s.room_index
    })
}

/// C#: ProxyRoomMgr.cs:530
pub fn add_room(room: Rc<ProxyRoom>) {
    add_action(RoomAction::AddRoom(room));
}

/// C#: ProxyRoomMgr.cs:535
pub fn remove_room(room: Rc<ProxyRoom>) {
    add_action(RoomAction::RemoveRoom(room));
}
