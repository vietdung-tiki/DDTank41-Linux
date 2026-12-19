//! C#: Fighting.Server/Games/GameMgr.cs -- the running battles. C#'s statics are thread-locals of
//! the core thread; the game thread's loop body is [`game_tick`] (every 40 ms).

use std::cell::RefCell;
use std::rc::Rc;

use game_logic::battle_game::new_battle_game;
use game_logic::prelude::*;

use crate::game_objects::ProxyPlayer;
use crate::rooms::proxy_room::ProxyRoom;

/// C#: GameMgr.cs:279
pub const THREAD_INTERVAL: i64 = 40;
/// C#: GameMgr.cs:280 `int_3`
const INT_3: i64 = 60000;

struct State {
    /// C#: 24 `m_games`
    m_games: NetDict<i32, Rc<BaseGame>>,
    /// C#: 28 `bool_0` (thread running)
    bool_0: bool,
    m_server_id: i32,
    /// C#: 32 `int_1` (BoxBroadcastLevel)
    int_1: i32,
    m_game_id: i32,
    /// C#: 38 `long_0` (next stopped-game sweep)
    long_0: i64,
}

thread_local! {
    static S: RefCell<State> = RefCell::new(State { m_games: NetDict::new(), bool_0: false, m_server_id: 0, int_1: 0, m_game_id: 0, long_0: 0 });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    S.with(|s| f(&mut s.borrow_mut()))
}

/// C#: GameMgr.cs:40
pub fn box_broadcast_level() -> i32 {
    with(|s| s.int_1)
}

/// C#: GameMgr.cs:42
pub fn setup(server_id: i32, box_broadcast_level: i32) -> bool {
    with(|s| {
        s.m_games = NetDict::new();
        s.m_server_id = server_id;
        s.int_1 = box_broadcast_level;
        s.m_game_id = 0;
    });
    true
}

/// C#: GameMgr.cs:52 + the first line of smethod_0 (:73): `long_0 = now`.
pub fn start(now: i64) {
    with(|s| {
        if !s.bool_0 {
            s.bool_0 = true;
            s.long_0 = now;
        }
    });
}

/// C#: GameMgr.cs:61
pub fn stop() {
    with(|s| s.bool_0 = false);
}

/// Sets the next stopped-game sweep tick (the replay harness does this at step 0).
pub fn set_next_sweep_tick(t: i64) {
    with(|s| s.long_0 = t);
}

/// C#: GameMgr.cs:70 `smethod_0`, one iteration without the pacing.
pub fn game_tick(tick_count1: i64) {
    let r = game_logic::try_catch(|| {
        smethod_1(tick_count1);
        smethod_2(tick_count1);
    });
    if r.is_none() {
        tracing::error!("Room Mgr Thread Error:");
    }
}

/// C#: GameMgr.cs:101
fn smethod_1(long_1: i64) {
    let games = get_games();
    for base_game in games.iter() {
        if game_logic::try_catch(|| base_game.update(long_1)).is_none() {
            tracing::error!("Game  updated error:");
        }
    }
}

/// C#: GameMgr.cs:121
fn smethod_2(long_1: i64) {
    let go = with(|s| {
        if s.long_0 > long_1 {
            return false;
        }
        s.long_0 += INT_3;
        true
    });
    if !go {
        return;
    }
    let array_list: Vec<Rc<BaseGame>> = with(|s| s.m_games.values().filter(|g| g.game_state() == EGameState::Stopped).cloned().collect());
    for base_game in array_list.iter() {
        with(|s| s.m_games.remove(&base_game.id()));
        if game_logic::try_catch(|| base_game.dispose()).is_none() {
            tracing::error!("game dispose error:");
        }
        // Not in C# (the GC collects the game): break the game <-> ProxyRoom reference cycle
        // so the stopped game is freed. Nothing reaches a game once it is out of m_games.
        *base_game.battle.borrow_mut() = None;
    }
}

/// C#: GameMgr.cs:153
pub fn get_games() -> Vec<Rc<BaseGame>> {
    with(|s| s.m_games.values().cloned().collect())
}

/// C#: GameMgr.cs:163
pub fn find_game(id: i32) -> Option<Rc<BaseGame>> {
    with(|s| s.m_games.get(&id).cloned())
}

/// Rust only: the shortest turn of a battle, as a room time type (5 = 20 s, BaseGame.get_turn_wait_time_next).
const MIN_TIME_TYPE: i32 = 5;

/// C#: GameMgr.cs StartBattleGame(red, roomRed, roomRedAllies, blue, roomBlue, ...): `room_red_allies` (an AutoBot
/// room, or None) plays on the red side; its players are in `red`. The C# overload without it passes null.
#[allow(clippy::too_many_arguments)]
pub fn start_battle_game(red: &[Rc<dyn GamePlayer>], room_red: &Rc<ProxyRoom>, room_red_allies: Option<&Rc<ProxyRoom>>, blue: &[Rc<dyn GamePlayer>], room_blue: &Rc<ProxyRoom>, map_index: i32, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Option<Rc<BaseGame>> {
    let r = game_logic::try_catch(|| {
        let server_id = with(|s| s.m_server_id);
        let map = MapMgr::clone_map(MapMgr::get_map_index(map_index, room_type.0 as u8, server_id))?;
        let id = with(|s| {
            let id = s.m_game_id;
            s.m_game_id = s.m_game_id.wrapping_add(1);
            id
        });
        let rr: Rc<dyn BattleRoom> = room_red.clone();
        let rb: Rc<dyn BattleRoom> = room_blue.clone();
        let ra: Option<Rc<dyn BattleRoom>> = room_red_allies.map(|a| a.clone() as Rc<dyn BattleRoom>);
        // Rust only: at least 20 s a turn (time type 5): the rooms send 3 (10 s), too short on a phone. The
        // client counts down what START_TURN sends (BaseGame.get_turn_time), so this is all it takes.
        let time_type = time_type.max(MIN_TIME_TYPE);
        let game = new_battle_game(id, red, rr, ra, blue, rb, map, room_type, game_type, time_type);
        with(|s| {
            // Dictionary.Add throws on a duplicate key
            if !s.m_games.try_add(game.id(), game.clone()) {
                panic!("ArgumentException: An item with the same key has already been added. Key: {}", game.id());
            }
        });
        game.prepare();
        send_start_message(&game);
        Some(game)
    });
    match r {
        Some(g) => g,
        None => {
            tracing::error!("Create battle game error:");
            None
        }
    }
}

/// C#: GameMgr.cs:224
pub fn send_start_message(game: &Rc<BaseGame>) {
    let mut pkg1 = Packet::new(3);
    pkg1.write_int(2);
    let gt = game.game_type();
    if gt != EGameType::EliteGameScore && gt != EGameType::EliteGameChampion {
        if gt == EGameType::Free {
            for all_fight_player in game.get_all_fight_players() {
                let detail = all_fight_player.player_detail();
                let proxy = detail.as_any().downcast_ref::<ProxyPlayer>().expect("NullReferenceException: PlayerDetail as ProxyPlayer");
                proxy.m_anti_addiction_rate.set(1.0);
                let mut pkg2 = send_buffer_list(&all_fight_player, &proxy.buffers);
                game.send_to_all(&mut pkg2);
            }
            pkg1.write_string(&LanguageMgr::get_translation("FightServer.MergeRoom.Match.Success", &[]));
        } else {
            pkg1.write_string(&LanguageMgr::get_translation("FightServer.MergeRoom.Guild.Success", &[]));
        }
    } else {
        pkg1.write_string(&LanguageMgr::get_translation("FightServer.MergeRoom.EliteGame.Success", &[]));
    }
    game.send_to_all_except(&mut pkg1, None);
}

/// C#: GameMgr.cs:254
pub fn send_buffer_list(player: &Rc<Player>, infos: &[Rc<BufferInfo>]) -> Packet {
    let mut gs_packet_in = Packet::with_client(186, player.id());
    gs_packet_in.write_int(infos.len() as i32);
    for info in infos {
        gs_packet_in.write_int(info.type_.get());
        gs_packet_in.write_bool(info.is_exist.get());
        gs_packet_in.write_datetime(&info.begin_date.get());
        gs_packet_in.write_int(info.valid_date.get());
        gs_packet_in.write_int(info.value.get());
    }
    gs_packet_in
}
