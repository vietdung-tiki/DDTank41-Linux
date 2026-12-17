//! Road's own GameMgr (Game.Server/Games/GameMgr.cs): the games Road runs itself, Freedom PvP
//! rooms and (phase 6) PvE, on one thread with the 40 ms loop of GameMgr.GameThread.
//!
//! The battle engine (crate `game-logic`) is single-threaded (`Rc` objects), so every game, its
//! players ([`crate::road_player`]) and the engine's managers live on the game thread. Other
//! threads reach it with [`run`]: a closure executed on the game thread before the next update
//! (C#: client threads call `game.ProcessData`, which only queues an action for the game thread).
//!
//! The engine's managers (MapMgr, ItemMgr, PropItemMgr, BallMgr, BallConfigMgr, DropMgr, WindMgr,
//! LanguageMgr) and its database hook are set up by [`setup`]; they read the same tables Road's
//! own loaders read.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use ddt_core::db::{Db, DbName, ProcResult, P};
use ddt_core::AppSettings;
use game_logic::mgr::bussiness::{self, BattleDb};
use game_logic::prelude::*;

/// GameMgr.THREAD_INTERVAL.
pub const THREAD_INTERVAL: i64 = 40;
/// GameMgr.CLEAR_GAME_INTERVAL.
const CLEAR_GAME_INTERVAL: i64 = 10000;

type Job = Box<dyn FnOnce() + Send>;

static TX: OnceLock<mpsc::Sender<Job>> = OnceLock::new();

/// The game thread's state (GameMgr's statics).
struct State {
    games: Vec<Rc<BaseGame>>,
    /// Each game's players as the engine knows them (it compares IGamePlayer references).
    players: Vec<(i32, Vec<(i32, Rc<dyn GamePlayer>)>)>,
    server_id: i32,
    box_broadcast_level: i32,
    game_id: i32,
    clear_games_timer: i64,
}

thread_local! {
    static S: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    S.with(|s| f(s.borrow_mut().as_mut().expect("GameMgr used outside the game thread")))
}

/// Runs `f` on the game thread (before its next update).
pub fn run(f: impl FnOnce() + Send + 'static) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(Box::new(f));
    }
}

/// `Sql_DbObject` for the engine: Road's database, driven by a private runtime so the game thread
/// (not a tokio thread) can call stored procedures.
struct RoadDb {
    rt: tokio::runtime::Runtime,
    db: Db,
}

impl BattleDb for RoadDb {
    fn call(&self, db: DbName, procedure: &str, params: &[(&str, P)]) -> anyhow::Result<ProcResult> {
        self.rt.block_on(self.db.call(db, procedure, params))
    }
}

fn init_component(ok: bool, text: &str) -> bool {
    tracing::info!("{text}: {}", if ok { "True" } else { "False" });
    ok
}

/// `int.Parse(AppSettings[key])` of PVPGame's static readonly fields.
fn app_int(key: &str) -> i32 {
    let v = bussiness::app_setting(key).unwrap_or_else(|| panic!("TypeInitializationException: PVPGame: appSettings \"{key}\" missing"));
    v.trim().parse::<i32>().unwrap_or_else(|_| panic!("TypeInitializationException: PVPGame: appSettings \"{key}\" = {v:?}"))
}

/// PVPGame's type initializer (Game.Logic/PVPGame.cs:24-52).
fn pvp_game_type_init() {
    use game_logic::pvp_game::{PvpStatics, PVP_STATICS};
    let s = PvpStatics {
        MONEY_MIN_RATE_LOSE: app_int("MONEY_MIN_RATE_LOSE"),
        MONEY_MAX_RATE_LOSE: app_int("MONEY_MAX_RATE_LOSE"),
        MONEY_MIN_RATE_WIN: app_int("MONEY_MIN_RATE_WIN"),
        MONEY_MAX_RATE_WIN: app_int("MONEY_MAX_RATE_WIN"),
        EXP_MIN_RATE_LOSE: app_int("EXP_MIN_RATE_LOSE"),
        EXP_MAX_RATE_LOSE: app_int("EXP_MAX_RATE_LOSE"),
        EXP_MIN_RATE_WIN: app_int("EXP_MIN_RATE_WIN"),
        EXP_MAX_RATE_WIN: app_int("EXP_MAX_RATE_WIN"),
        GIFT_MIN_RATE_LOSE: app_int("GIFT_MIN_RATE_LOSE"),
        GIFT_MAX_RATE_LOSE: app_int("GIFT_MAX_RATE_LOSE"),
        GIFT_MIN_RATE_WIN: app_int("GIFT_MIN_RATE_WIN"),
        GIFT_MAX_RATE_WIN: app_int("GIFT_MAX_RATE_WIN"),
        GP_RATE: app_int("GP_RATE") as f64,
        LeagueMoney_Lose: rnd::next_range(1, app_int("LeagueMoney_Lose")),
        LeagueMoney_Win: rnd::next_range(3, app_int("LeagueMoney_Win")),
    };
    let _ = PVP_STATICS.set(s);
}

/// The engine's managers, in GameServer.Start's order (the ones Road's own loaders do not cover).
fn init_engine(settings: &AppSettings) -> anyhow::Result<bool> {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("game-db").enable_all().build()?;
    let db = rt.block_on(async { Db::new(settings) })?;
    bussiness::set_db(Arc::new(RoadDb { rt, db }));
    bussiness::set_app_settings(settings.entries().map(|(k, v)| (k.to_string(), v.to_string())).collect());
    let ok = init_component(MapMgr::init(), "MapMgr Init")
        && init_component(ItemMgr::init(), "Engine ItemMgr Init")
        && init_component(BallMgr::init(), "BallMgr Init")
        && init_component(BallConfigMgr::init(), "BallConfigMgr Init")
        && init_component(NPCInfoMgr::init(), "NPCInfoMgr Init")
        && init_component(MissionInfoMgr::init(), "MissionInfoMgr Init")
        && init_component(PveInfoMgr::init(), "PveInfoMgr Init")
        && init_component(DropMgr::init(), "Drop Init")
        && init_component(PropItemMgr::init(), "PropItemMgr Init")
        && init_component(WindMgr::init(), "WindMgr Init")
        && init_component(CardBuffMgr::init(), "CardBuffMgr Init");
    if !ok {
        return Ok(false);
    }
    let lang_path = settings.get("LanguagePath", "Languages/Language-vn.txt");
    let lang = ddt_core::lang::Language::load(std::path::Path::new(&lang_path));
    if lang.is_empty() {
        return Ok(init_component(false, "Engine LanguageMgr Init"));
    }
    LanguageMgr::setup(lang);
    if game_logic::try_catch(pvp_game_type_init).is_none() {
        tracing::error!("PVPGame type initializer failed (missing appSettings): every Freedom game will fail");
    }
    Ok(true)
}

/// GameMgr.Setup + Start: the engine's managers, then the game thread. False when a manager
/// fails to load.
pub fn setup(settings: AppSettings, server_id: i32, box_broadcast_level: i32) -> bool {
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (ready_tx, ready_rx) = mpsc::channel::<bool>();
    let spawned = std::thread::Builder::new().name("GameMgr".into()).spawn(move || {
        let ok = match init_engine(&settings) {
            Ok(ok) => ok,
            Err(e) => {
                tracing::error!("GameMgr engine setup: {e:#}");
                false
            }
        };
        S.with(|s| {
            *s.borrow_mut() = Some(State { games: Vec::new(), players: Vec::new(), server_id, box_broadcast_level, game_id: 0, clear_games_timer: clock::ticks() });
        });
        let _ = ready_tx.send(ok);
        if ok {
            game_thread(job_rx);
        }
    });
    if spawned.is_err() {
        return false;
    }
    let ok = ready_rx.recv().unwrap_or(false);
    if ok {
        let _ = TX.set(job_tx);
    }
    ok
}

/// GameMgr.GameThread.
fn game_thread(rx: mpsc::Receiver<Job>) {
    let mut num: i64 = 0;
    loop {
        let tick = clock::ticks();
        let mut count = 0;
        // the client threads' calls (ProcessData, StartPVPGame from the room thread, ...)
        loop {
            match rx.try_recv() {
                Ok(job) => {
                    if game_logic::try_catch(job).is_none() {
                        tracing::error!("Game Mgr Thread Error: a queued call panicked");
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        if game_logic::try_catch(|| {
            count = update_games(tick);
            clear_stopped(tick);
        })
        .is_none()
        {
            tracing::error!("Game Mgr Thread Error:");
        }
        let tick2 = clock::ticks();
        num += THREAD_INTERVAL - (tick2 - tick);
        if tick2 - tick > THREAD_INTERVAL * 2 {
            tracing::warn!("Game Mgr spent too much times: {} ms, count:{count}", tick2 - tick);
        }
        if num > 0 {
            std::thread::sleep(Duration::from_millis(num as u64));
            num = 0;
        } else if num < -1000 {
            num += 1000;
        }
    }
}

/// GameMgr.UpdateGames.
fn update_games(tick: i64) -> usize {
    let games = with(|s| s.games.clone());
    for g in &games {
        if game_logic::try_catch(|| g.update(tick)).is_none() {
            tracing::error!("Game  updated error:");
        }
    }
    games.len()
}

/// The stopped games leave `m_games` every CLEAR_GAME_INTERVAL and are disposed.
fn clear_stopped(tick: i64) {
    let stopped = with(|s| {
        if s.clear_games_timer > tick {
            return Vec::new();
        }
        s.clear_games_timer += CLEAR_GAME_INTERVAL;
        let stopped: Vec<Rc<BaseGame>> = s.games.iter().filter(|g| g.game_state() == EGameState::Stopped).cloned().collect();
        s.games.retain(|g| g.game_state() != EGameState::Stopped);
        s.players.retain(|(id, _)| !stopped.iter().any(|g| g.id() == *id));
        stopped
    });
    for g in stopped {
        if game_logic::try_catch(|| g.dispose()).is_none() {
            tracing::error!("game dispose error:");
        }
    }
}

/// GameMgr.BoxBroadcastLevel.
pub fn box_broadcast_level() -> i32 {
    with(|s| s.box_broadcast_level)
}

/// A running game by id (game thread only).
pub fn find_game(id: i32) -> Option<Rc<BaseGame>> {
    with(|s| s.games.iter().find(|g| g.id() == id).cloned())
}

/// GameMgr.StartPVPGame (game thread only): MapMgr picks the map, `new PVPGame`, Prepare.
#[allow(clippy::too_many_arguments)]
pub fn start_pvp_game(room_id: i32, red: &[Rc<dyn GamePlayer>], blue: &[Rc<dyn GamePlayer>], map_index: i32, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Option<Rc<BaseGame>> {
    let r = game_logic::try_catch(|| {
        let server_id = with(|s| s.server_id);
        let map = MapMgr::clone_map(MapMgr::get_map_index(map_index, room_type.0 as u8, server_id))?;
        let id = with(|s| {
            let id = s.game_id;
            s.game_id = s.game_id.wrapping_add(1);
            id
        });
        let game = BaseGame::new_pvp(id, room_id, red, blue, map, room_type, game_type, time_type);
        with(|s| s.games.push(game.clone()));
        game.prepare();
        Some(game)
    });
    match r {
        Some(g) => g,
        None => {
            tracing::error!("Create game error:");
            None
        }
    }
}

/// What the room learns about a local game it started (StartGame(game)).
#[derive(Clone, Copy, Debug)]
pub struct Started {
    pub id: i32,
    pub room_type: i32,
    pub game_type: i32,
    pub time_type: i32,
}

/// StartGameAction's Freedom branch on the game thread: the players of SendAddRoom's packet
/// (`add_room`, built by the room task with the specs in the same order) become RoadPlayers, red =
/// CurrentRoomTeam 1, then GameMgr.StartPVPGame. The game's GameStopped reaches the room task as
/// `Msg::LocalGameStopped`.
#[allow(clippy::too_many_arguments)]
pub fn start_freedom(ri: usize, room_id: i32, mut add_room: Packet, specs: Vec<crate::road_player::Spec>, map_index: i32, room_type: i32, game_type: i32, time_type: i32) -> Option<Started> {
    let decoded = (|| -> anyhow::Result<Vec<Rc<crate::road_player::RoadPlayer>>> {
        add_room.set_offset(ddt_core::packet::HDR_SIZE);
        for _ in 0..5 {
            add_room.read_int()?;
        }
        for _ in 0..3 {
            add_room.read_bool()?;
        }
        add_room.read_int()?;
        let n = add_room.read_int()?;
        anyhow::ensure!(n as usize == specs.len(), "SendAddRoom lists {n} players, the room {}", specs.len());
        let mut v = Vec::new();
        for spec in specs {
            v.push(Rc::new(crate::road_player::RoadPlayer::decode(spec, &mut add_room)?));
        }
        Ok(v)
    })();
    let players = match decoded {
        Ok(p) => p,
        Err(e) => {
            tracing::error!("Create game error: {e:#}");
            return None;
        }
    };
    let mut red: Vec<Rc<dyn GamePlayer>> = Vec::new();
    let mut blue: Vec<Rc<dyn GamePlayer>> = Vec::new();
    let mut all: Vec<(i32, Rc<dyn GamePlayer>)> = Vec::new();
    for p in &players {
        let gp: Rc<dyn GamePlayer> = p.clone();
        if p.team() == 1 {
            red.push(gp.clone());
        } else {
            blue.push(gp.clone());
        }
        all.push((p.id(), gp));
    }
    let game = start_pvp_game(room_id, &red, &blue, map_index, ERoomType(room_type), EGameType(game_type), time_type)?;
    with(|s| s.players.push((game.id(), all)));
    static ROOM: u8 = 0;
    game.game_stopped.add(game_logic::event::HandlerKey::of(&ROOM, "m_game_GameStopped"), move |g: &Rc<BaseGame>| {
        crate::rooms::post(crate::rooms::Msg::LocalGameStopped(ri, g.id()));
    });
    Some(Started { id: game.id(), room_type: game.room_type().0, game_type: game.game_type().0, time_type })
}

/// `m_game.RemovePlayer(player, isKick)` for a local game (game thread).
pub fn remove_player(game_id: i32, player_id: i32, is_kick: bool) {
    let Some(game) = find_game(game_id) else { return };
    let gp = with(|s| s.players.iter().find(|(g, _)| *g == game_id).and_then(|(_, v)| v.iter().find(|(id, _)| *id == player_id).map(|(_, p)| p.clone())));
    if let Some(gp) = gp {
        if game_logic::try_catch(|| game.remove_player(&gp, is_kick)).is_none() {
            tracing::error!("game RemovePlayer error: game {game_id} player {player_id}");
        }
    }
}

/// `m_game.ProcessData(packet)` for a local game (game thread).
pub fn process_data(game_id: i32, mut pkt: Packet) {
    if let Some(game) = find_game(game_id) {
        game.process_data(&mut pkt);
    }
}
