//! C#: Game.Logic/BaseGame.cs (class BaseGame : AbstractGame); see DESIGN.md.

use crate::actions::check_pvp_game_state_action::CheckPVPGameStateAction;
use crate::actions::process_packet_action::ProcessPacketAction;
use crate::actions::remove_player_action::RemovePlayerAction;
use crate::prelude::*;

/// C#: BaseGame.cs:16 + AbstractGame.cs:7 + PVPGame.cs:18 (+ Fighting.Server BattleGame). The one game
/// object of a battle, shared as `Rc<BaseGame>`. Fighting only builds `BattleGame : PVPGame`, so the PVPGame
/// fields are always present (`pvp`), and `battle` holds BattleGame's two ProxyRooms when built by
/// [`crate::battle_game::new_battle_game`]. A PVEGame (Road's dungeons, [`BaseGame::new_pve`]) is the same
/// struct with `is_pve == true` and PVEGame's fields in `pve` (`pvp` then stays at its defaults, unused).
/// `game is PVEGame` = `is_pve_game()`, `game is PVPGame` = `is_pvp_game()`.
pub struct BaseGame {
    pub me: Weak<BaseGame>,
    // ---- AbstractGame
    /// C#: AbstractGame.cs:9 int_0
    pub int_0: Cell<i32>,
    /// C#: AbstractGame.cs:11 m_roomType
    pub room_type: Cell<ERoomType>,
    /// C#: AbstractGame.cs:13 m_gameType
    pub game_type: Cell<EGameType>,
    /// C#: AbstractGame.cs:15 m_mapType
    pub map_type: Cell<EMapType>,
    /// C#: AbstractGame.cs:17 m_timeType
    pub time_type: Cell<i32>,
    /// C#: AbstractGame.cs:19 int_1
    pub int_1: Cell<i32>,
    /// C#: AbstractGame.cs:29 event GameEventHandle GameStarted
    pub game_started: Event<Rc<BaseGame>>,
    /// C#: AbstractGame.cs:31 event GameEventHandle GameStopped
    pub game_stopped: Event<Rc<BaseGame>>,
    // ---- BaseGame
    /// C#: BaseGame.cs:22 blueScore
    pub blue_score: Cell<i32>,
    /// C#: BaseGame.cs:24 BossWarField
    pub boss_war_field: RefCell<String>,
    /// C#: BaseGame.cs:26 Cards
    pub cards: RefCell<Vec<i32>>,
    /// C#: BaseGame.cs:28 ConsortiaAlly
    pub consortia_ally: Cell<i32>,
    /// C#: BaseGame.cs:30 CurrentActionCount
    pub current_action_count: Cell<i32>,
    /// C#: BaseGame.cs:32 CurrentTurnTotalDamage
    pub current_turn_total_damage: Cell<i32>,
    /// C#: BaseGame.cs:34 LastTurnLiving
    pub last_turn_living: RefCell<Option<Rc<dyn TurnedLivingObj>>>,
    // C#: BaseGame.cs:36 log: log4net, not ported
    /// C#: BaseGame.cs:38 EquipPlace
    pub equip_place: Vec<i32>,
    /// C#: BaseGame.cs:40 long_1
    pub long_1: Cell<i64>,
    /// C#: BaseGame.cs:42 m_actions
    pub actions: RefCell<Vec<Rc<dyn IAction>>>,
    /// C#: BaseGame.cs:44 m_currentLiving
    pub current_living: RefCell<Option<Rc<dyn TurnedLivingObj>>>,
    /// C#: BaseGame.cs:46 m_gameState
    pub game_state: Cell<EGameState>,
    /// C#: BaseGame.cs:48 m_gameStateModify
    pub game_state_modify: Cell<EGameState>,
    /// C#: BaseGame.cs:50 m_GetBlood
    pub get_blood: Cell<bool>,
    /// C#: BaseGame.cs:52 m_lifeTime
    pub life_time: Cell<i32>,
    /// C#: BaseGame.cs:54 m_livings
    pub livings: RefCell<Vec<Rc<dyn LivingObj>>>,
    /// C#: BaseGame.cs:56 m_loadingFiles (only PVEGame adds to it)
    pub loading_files: RefCell<Vec<LoadingFileInfo>>,
    /// C#: BaseGame.cs:58 m_map
    pub map: RefCell<Rc<Map>>,
    /// C#: BaseGame.cs:60 m_nextPlayerId
    pub next_player_id: Cell<i32>,
    /// C#: BaseGame.cs:62 m_nextWind
    pub next_wind: Cell<i32>,
    /// C#: BaseGame.cs:64 m_confineWind
    pub confine_wind: Cell<bool>,
    /// C#: BaseGame.cs:66 m_passTick
    pub pass_tick: Cell<i64>,
    /// C#: BaseGame.cs:68 m_players
    pub players: RefCell<NetDict<i32, Rc<Player>>>,
    // C#: BaseGame.cs:70 m_random: stream A: crate::rnd (one shared stream, engine.md 4.8)
    /// C#: BaseGame.cs:72 m_roomId
    pub room_id: Cell<i32>,
    /// C#: BaseGame.cs:74 m_tempBall (only PVEGame adds to it)
    pub temp_ball: RefCell<Vec<Rc<Ball>>>,
    /// C#: BaseGame.cs:76 m_tempBox
    pub temp_box: RefCell<Vec<Rc<GameBox>>>,
    /// C#: BaseGame.cs:78 m_tempPoints
    pub temp_points: RefCell<Vec<Point>>,
    /// C#: BaseGame.cs:80 m_tempGhostPoints
    pub temp_ghost_points: RefCell<Vec<Point>>,
    /// C#: BaseGame.cs:82 m_turnQueue
    pub turn_queue: RefCell<Vec<Rc<dyn TurnedLivingObj>>>,
    /// C#: BaseGame.cs:84 m_waitTimer
    pub wait_timer: Cell<i64>,
    /// C#: BaseGame.cs:86 PhysicalId
    pub physical_id: Cell<i32>,
    /// C#: BaseGame.cs:88 redScore
    pub red_score: Cell<i32>,
    /// C#: BaseGame.cs:90 RichesRate
    pub riches_rate: Cell<i32>,
    /// C#: BaseGame.cs:92 TotalCostGold
    pub total_cost_gold: Cell<i32>,
    /// C#: BaseGame.cs:94 TotalCostMoney
    pub total_cost_money: Cell<i32>,
    /// C#: BaseGame.cs:96 TotalHurt
    pub total_hurt: Cell<i32>,
    /// C#: BaseGame.cs:98 Top (= 0)
    pub top: Cell<i32>,
    /// C#: BaseGame.cs:100 BloodBuff (= 0)
    pub blood_buff: Cell<i32>,
    /// C#: BaseGame.cs:102 StopLiving (= false)
    pub stop_living: Cell<bool>,
    /// C#: BaseGame.cs:104 turnIndex
    pub turn_index: Cell<i32>,
    /// C#: BaseGame.cs:106 FrozenWind
    pub frozen_wind: Cell<bool>,
    /// C#: BaseGame.cs:108 FreeFatal
    pub free_fatal: Cell<bool>,
    /// C#: BaseGame.cs:110 m_decklivings
    pub decklivings: RefCell<Vec<Rc<dyn LivingObj>>>,
    /// C#: BaseGame.cs:112 m_isWrong
    pub is_wrong: Cell<bool>,
    /// C#: BaseGame.cs:114 CanEnd (= false)
    pub can_end: Cell<bool>,
    /// C#: BaseGame.cs:224 event GameEventHandle BeginNewTurn
    pub begin_new_turn: Event<Rc<BaseGame>>,
    /// C#: BaseGame.cs:226 event GameNpcDieEventHandle GameNpcDie
    pub game_npc_die: Event<i32>,
    /// C#: BaseGame.cs:228 event GameOverLogEventHandle GameOverLog
    pub game_over_log: Event<GameOverLogArgs>,
    /// C#: BaseGame.cs:230 event GameEventHandle GameOverred
    pub game_overred: Event<Rc<BaseGame>>,
    // ---- PVPGame
    pub pvp: PvpGameData,
    // ---- PVEGame (Game.Logic/PVEGame.cs)
    /// The C# runtime class is PVEGame (fixed at construction).
    pub is_pve: bool,
    pub pve: PveGameData,
    // ---- BattleGame (Fighting.Server/Games/BattleGame.cs)
    pub battle: RefCell<Option<BattleRooms>>,
}

/// C# reference equality of two `Rc`s (compares the data addresses, ignoring vtables).
pub(crate) fn rc_eq<T: ?Sized, U: ?Sized>(a: &Rc<T>, b: &Rc<U>) -> bool {
    Rc::as_ptr(a) as *const () == Rc::as_ptr(b) as *const ()
}

/// `gp != except` where `except` may be null.
fn gp_ne(gp: &Rc<dyn GamePlayer>, except: Option<&Rc<dyn GamePlayer>>) -> bool {
    match except {
        None => true,
        Some(e) => !rc_eq(gp, e),
    }
}

/// `List.Remove(item)`: removes the first element that is the same object.
fn remove_first<T: ?Sized, U: ?Sized>(v: &mut Vec<Rc<T>>, item: &Rc<U>) -> bool {
    if let Some(i) = v.iter().position(|x| rc_eq(x, item)) {
        v.remove(i);
        true
    } else {
        false
    }
}

/// `string.IsNullOrEmpty(s) ? "" : s` (a Rust `&str` is never null).
fn or_empty(s: &str) -> &str {
    if s.is_empty() { "" } else { s }
}

/// `eGameState.ToString()`.
fn game_state_name(s: EGameState) -> String {
    match s.0 {
        0 => "Inited".to_string(),
        1 => "Prepared".to_string(),
        2 => "Loading".to_string(),
        3 => "GameStartMovie".to_string(),
        4 => "GameStart".to_string(),
        5 => "Playing".to_string(),
        6 => "GameOverMovie".to_string(),
        7 => "PrepareGameOver".to_string(),
        8 => "GameOver".to_string(),
        9 => "TryAgain".to_string(),
        10 => "Stopped".to_string(),
        11 => "SessionPrepared".to_string(),
        12 => "ALLSessionStopped".to_string(),
        13 => "Waiting".to_string(),
        v => v.to_string(),
    }
}

impl BaseGame {
    /// `this` (strong).
    pub fn me(&self) -> Rc<BaseGame> {
        self.me.upgrade().expect("BaseGame dropped")
    }

    /// C# `game is PVPGame`: true for every game but a PVEGame (BattleGame in Fighting, Road's Freedom games).
    pub fn is_pvp_game(&self) -> bool {
        !self.is_pve
    }

    /// C# `game is PVEGame` (built by [`BaseGame::new_pve`]).
    pub fn is_pve_game(&self) -> bool {
        self.is_pve
    }

    /// `m_players.Values`, copied out of the borrow (iteration order = .NET Dictionary order).
    fn player_values(&self) -> Vec<Rc<Player>> {
        self.players.borrow().values().cloned().collect()
    }

    /// `PhysicalId++` (post-increment).
    pub(crate) fn next_physical_id(&self) -> i32 {
        let id = self.physical_id.get();
        self.physical_id.set(id + 1);
        id
    }

    /// C#: AbstractGame.cs:55 + BaseGame.cs:232 constructors (fields only; `m_random` is the shared
    /// stream, so nothing is drawn). The PVPGame constructor body then runs in [`BaseGame::new_pvp`].
    pub fn new_base(id: i32, room_id: i32, map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Rc<BaseGame> {
        BaseGame::new_base_kind(id, room_id, map, room_type, game_type, time_type, false)
    }

    /// [`BaseGame::new_base`] for a game whose C# class is PVEGame (`is_pve`) or a PVPGame.
    pub(crate) fn new_base_kind(id: i32, room_id: i32, map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32, is_pve: bool) -> Rc<BaseGame> {
        // AbstractGame.cs:61
        let map_type = match room_type {
            ERoomType::Match | ERoomType::EliteGameScore | ERoomType::EliteGameChampion => EMapType::PairUp,
            ERoomType::Freedom => EMapType::Normal,
            _ => EMapType::Normal,
        };
        // BaseGame.cs:272
        let cards = if room_type == ERoomType::Dungeon { vec![0; 21] } else { vec![0; 9] };
        Rc::new_cyclic(|me| BaseGame {
            me: me.clone(),
            int_0: Cell::new(id),
            room_type: Cell::new(room_type),
            game_type: Cell::new(game_type),
            map_type: Cell::new(map_type),
            time_type: Cell::new(time_type),
            int_1: Cell::new(0),
            game_started: Event::default(),
            game_stopped: Event::default(),
            blue_score: Cell::new(0),
            boss_war_field: RefCell::new(String::new()),
            cards: RefCell::new(cards),
            consortia_ally: Cell::new(0),
            current_action_count: Cell::new(0),
            current_turn_total_damage: Cell::new(0),
            last_turn_living: RefCell::new(None),
            equip_place: vec![1, 2, 3, 4, 5, 6, 11, 13, 14, 15, 16, 17, 18, 19, 20],
            long_1: Cell::new(0),
            actions: RefCell::new(Vec::new()),
            current_living: RefCell::new(None),
            game_state: Cell::new(EGameState::Inited),
            game_state_modify: Cell::new(EGameState::Playing),
            get_blood: Cell::new(false),
            life_time: Cell::new(0),
            livings: RefCell::new(Vec::new()),
            loading_files: RefCell::new(Vec::new()),
            map: RefCell::new(map),
            next_player_id: Cell::new(0),
            next_wind: Cell::new(0),
            confine_wind: Cell::new(false),
            pass_tick: Cell::new(0),
            players: RefCell::new(NetDict::new()),
            room_id: Cell::new(room_id),
            temp_box: RefCell::new(Vec::new()),
            temp_ball: RefCell::new(Vec::new()),
            temp_points: RefCell::new(Vec::new()),
            temp_ghost_points: RefCell::new(Vec::new()),
            turn_queue: RefCell::new(Vec::new()),
            wait_timer: Cell::new(0),
            physical_id: Cell::new(0),
            red_score: Cell::new(0),
            riches_rate: Cell::new(0),
            total_cost_gold: Cell::new(0),
            total_cost_money: Cell::new(0),
            total_hurt: Cell::new(0),
            top: Cell::new(0),
            blood_buff: Cell::new(0),
            stop_living: Cell::new(false),
            turn_index: Cell::new(0),
            frozen_wind: Cell::new(false),
            free_fatal: Cell::new(false),
            decklivings: RefCell::new(Vec::new()),
            is_wrong: Cell::new(false),
            can_end: Cell::new(false),
            begin_new_turn: Event::default(),
            game_npc_die: Event::default(),
            game_over_log: Event::default(),
            game_overred: Event::default(),
            pvp: PvpGameData::default(),
            is_pve,
            pve: PveGameData::default(),
            battle: RefCell::new(None),
        })
    }

    /// C#: BaseGame.cs:116 property `ConFineWind`
    pub fn con_fine_wind(&self) -> bool { self.confine_wind.get() }
    pub fn set_con_fine_wind(&self, value: bool) { self.confine_wind.set(value) }
    /// C#: BaseGame.cs:128 property `CurrentLiving`
    pub fn current_living(&self) -> Option<Rc<dyn TurnedLivingObj>> { self.current_living.borrow().clone() }
    /// C#: BaseGame.cs:130 property `GameState`
    pub fn game_state(&self) -> EGameState { self.game_state.get() }
    /// C#: BaseGame.cs:131 property `GameStateModify`
    pub fn game_state_modify(&self) -> EGameState { self.game_state_modify.get() }
    pub fn set_game_state_modify(&self, value: EGameState) { self.game_state_modify.set(value) }
    /// C#: BaseGame.cs:137 property `GetBlood`
    pub fn get_blood(&self) -> bool { self.get_blood.get() }
    pub fn set_get_blood(&self, value: bool) { self.get_blood.set(value) }
    /// C#: BaseGame.cs:149 property `HasPlayer` (get)
    pub fn has_player(&self) -> bool {
        self.players.borrow().len() > 0
    }
    /// C#: BaseGame.cs:151 property `LifeTime`
    pub fn life_time(&self) -> i32 { self.life_time.get() }
    /// C#: BaseGame.cs:153 property `m_turnIndex`
    pub fn m_turn_index(&self) -> i32 { self.turn_index.get() }
    pub fn set_m_turn_index(&self, value: i32) { self.turn_index.set(value) }
    /// C#: BaseGame.cs:165 property `Map`
    pub fn map(&self) -> Rc<Map> { self.map.borrow().clone() }
    /// C#: BaseGame.cs:167 property `nextPlayerId`
    pub fn next_player_id(&self) -> i32 { self.next_player_id.get() }
    pub fn set_next_player_id(&self, value: i32) { self.next_player_id.set(value) }
    /// C#: BaseGame.cs:179 property `PlayerCount` (get)
    pub fn player_count(&self) -> i32 {
        self.players.borrow().len() as i32
    }
    /// C#: BaseGame.cs:190 property `IsWrong`
    pub fn is_wrong(&self) -> bool { self.is_wrong.get() }
    pub fn set_is_wrong(&self, value: bool) { self.is_wrong.set(value) }
    /// C#: BaseGame.cs:202 property `Players`
    pub fn players(&self) -> NetDict<i32, Rc<Player>> { self.players.borrow().clone() }
    // C#: BaseGame.cs:204 property `Random` (m_random): removed, every draw uses crate::rnd.
    /// C#: BaseGame.cs:206 property `RoomId`
    pub fn room_id(&self) -> i32 { self.room_id.get() }
    /// C#: BaseGame.cs:208 property `TurnIndex` (get)
    pub fn turn_index(&self) -> i32 {
        self.m_turn_index()
    }
    /// C#: BaseGame.cs:208 property `TurnIndex` (set)
    pub fn set_turn_index(&self, value: i32) {
        self.set_m_turn_index(value);
    }
    /// C#: BaseGame.cs:220 property `TurnQueue`
    pub fn turn_queue(&self) -> Vec<Rc<dyn TurnedLivingObj>> { self.turn_queue.borrow().clone() }
    /// C#: BaseGame.cs:222 property `Wind` (get)
    pub fn wind(&self) -> f32 {
        self.map().wind()
    }
    /// C#: BaseGame.cs:284
    pub fn get_same_team_player(&self, player: &Rc<Player>) -> Vec<Rc<Player>> {
        let mut teammates = Vec::new();
        for p in self.get_all_fight_players() {
            if !rc_eq(&p, player) && p.team() == player.team() {
                teammates.push(p);
            }
        }
        teammates
    }
    /// C#: BaseGame.cs:297
    pub fn couple_fight(&self, player: &Rc<Player>) -> bool {
        let array = self.get_same_team_player(player);
        for p in array.iter() {
            if p.player_detail().player_character().spouse_id.get() == player.player_detail().player_character().id.get() {
                return true;
            }
        }
        false
    }
    /// C#: BaseGame.cs:310
    pub fn add_action(&self, action: &Rc<dyn IAction>) {
        self.actions.borrow_mut().push(action.clone());
    }
    /// C#: BaseGame.cs:318 `AddAction(ArrayList actions)` (`m_actions.AddRange`)
    pub fn add_action_list(&self, actions: &[Rc<dyn IAction>]) {
        self.actions.borrow_mut().extend(actions.iter().cloned());
    }
    /// C#: BaseGame.cs:326 (virtual): dispatches to the PVEGame override (PVEGame.cs:284) for a PVEGame.
    pub fn add_living(&self, living: &Rc<dyn LivingObj>) {
        if self.is_pve {
            return self.pve_add_living(living);
        }
        self.base_add_living(living)
    }
    /// C#: BaseGame.cs:326 (virtual) -- BaseGame body
    pub fn base_add_living(&self, living: &Rc<dyn LivingObj>) {
        let phy: Rc<dyn PhysObj> = living.clone();
        self.map().add_physical(&phy);
        let player = living.as_player();
        let cond = match &player {
            None => true,
            Some(p) => p.weapon().is_some() && !p.player_detail().is_viewer(),
        };
        if cond {
            if let Some(t) = living.as_turned_living() {
                self.turn_queue.borrow_mut().push(t);
            } else {
                self.livings.borrow_mut().push(living.clone());
            }
            if player.is_none() {
                self.send_add_living(living);
            }
        }
    }
    /// C#: BaseGame.cs:346 (virtual)
    pub fn add_ghost_box_obj(&self, phy: &Rc<dyn PhysicalObject>) {
        let p: Rc<dyn PhysObj> = phy.clone();
        self.map().add_physical(&p);
        phy.pobj().set_game(&self.me());
    }
    /// C#: BaseGame.cs:352 (only PVEGame calls it). `file`/`class_name` None = C# null (not added).
    pub fn add_loading_file(&self, type_: i32, file: Option<&str>, class_name: Option<&str>) {
        if let (Some(file), Some(class_name)) = (file, class_name) {
            self.loading_files.borrow_mut().push(LoadingFileInfo::new(type_, file, class_name));
        }
    }
    /// C#: BaseGame.cs:360 (virtual)
    pub fn add_normal_boss(&self, living: &Rc<dyn LivingObj>) {
        let phy: Rc<dyn PhysObj> = living.clone();
        self.map().add_physical(&phy);
        let cond = match living.as_player() {
            None => true,
            Some(p) => p.weapon().is_some(),
        };
        if cond {
            self.livings.borrow_mut().push(living.clone());
            self.send_add_living(living);
        }
    }
    /// C#: BaseGame.cs:370 (protected)
    pub fn add_player_fp(&self, _gp: &Rc<dyn GamePlayer>, fp: &Rc<Player>) {
        let id = fp.id();
        if !self.players.borrow_mut().try_add(id, fp.clone()) {
            panic!("ArgumentException: An item with the same key has already been added. Key: {}", id);
        }
        if fp.weapon().is_some() && !fp.player_detail().is_viewer() {
            let t: Rc<dyn TurnedLivingObj> = fp.clone();
            self.turn_queue.borrow_mut().push(t);
        }
    }
    /// C#: BaseGame.cs:382 (virtual)
    pub fn add_physical_obj(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        let p: Rc<dyn PhysObj> = phy.clone();
        self.map().add_physical(&p);
        phy.pobj().set_game(&self.me());
        if send_to_client {
            self.send_add_physical_obj(phy);
        }
    }
    /// C#: BaseGame.cs:392 (virtual)
    pub fn add_physical_tip(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        let p: Rc<dyn PhysObj> = phy.clone();
        self.map().add_physical(&p);
        phy.pobj().set_game(&self.me());
        if send_to_client {
            self.send_add_physical_tip(phy);
        }
    }
    /// C#: BaseGame.cs:402
    pub fn add_temp_point(&self, x: i32, y: i32) {
        self.temp_points.borrow_mut().push(Point::new(x, y));
    }
    /// C#: BaseGame.cs:407
    pub fn after_use_item(&self, _item: &Rc<ItemInfo>) {}
    /// C#: BaseGame.cs:411 (internal)
    pub fn capnhattrangthai(&self, player: &Rc<dyn LivingObj>, loai1: &str, loai2: &str) {
        let mut pkg = Packet::with_client(91, player.phys().id());
        pkg.write_byte(41);
        pkg.write_string(loai1);
        pkg.write_string(loai2);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:420
    pub fn clear_all_child(&self) {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for living in self.livings.borrow().iter() {
            if living.phys().is_living() && living.as_simple_npc().is_some() {
                list.push(living.clone());
            }
        }
        for living2 in list {
            remove_first(&mut self.livings.borrow_mut(), &living2);
            living2.dispose();
            self.remove_living(living2.phys().id());
        }
    }
    /// `foreach (SimpleNpc mLiving in m_livings)`: the cast of every element, in order; a living that is
    /// not a SimpleNpc throws InvalidCastException at that point.
    fn cast_livings_to_simple_npc(&self) -> Vec<Rc<SimpleNpc>> {
        let livings = self.livings.borrow().clone();
        livings
            .iter()
            .map(|l| l.as_simple_npc().unwrap_or_else(|| panic!("InvalidCastException: m_livings element is not a SimpleNpc")))
            .collect()
    }
    /// Remove, dispose and RemoveLiving each living (tail of ClearAllChildByID(s)).
    fn remove_dispose_livings(&self, livings: Vec<Rc<dyn LivingObj>>) {
        for living in livings {
            remove_first(&mut self.livings.borrow_mut(), &living);
            living.dispose();
            self.remove_living(living.phys().id());
        }
    }
    /// C#: BaseGame.cs:438. `foreach (SimpleNpc mLiving in m_livings)` casts every element:
    /// InvalidCastException on the first living that is not a SimpleNpc.
    pub fn clear_all_child_by_id(&self, id: i32) {
        let mut livings: Vec<Rc<dyn LivingObj>> = Vec::new();
        for m_living in self.cast_livings_to_simple_npc() {
            if m_living.is_living() && m_living.npc_info().id == id {
                livings.push(m_living.me_living());
            }
        }
        self.remove_dispose_livings(livings);
    }
    /// C#: BaseGame.cs:456. Same cast as `clear_all_child_by_id`, once per id.
    pub fn clear_all_child_by_i_ds(&self, id: &[i32]) {
        let mut livings: Vec<Rc<dyn LivingObj>> = Vec::new();
        for i in 0..id.len() {
            for m_living in self.cast_livings_to_simple_npc() {
                if m_living.is_living() && m_living.npc_info().id == id[i] {
                    livings.push(m_living.me_living());
                }
            }
        }
        self.remove_dispose_livings(livings);
    }
    /// C#: BaseGame.cs:476
    pub fn find_turned_living_gem(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        let mut turned_living: Option<Rc<dyn TurnedLivingObj>> = None;
        let queue = self.turn_queue.borrow().clone();
        for living in queue {
            if living.as_player().is_some() && living.living().is_add_quip_turn() {
                let tn = &living.living().turn_num;
                tn.set(tn.get() + 1);
                turned_living = Some(living);
                break;
            }
        }
        turned_living
    }
    /// C#: BaseGame.cs:491
    pub fn find_next_turned_living(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        let list = self.find_all_turn_living();
        if list.is_empty() {
            return None;
        }
        let index = rnd::next_max(list.len() as i32);
        let mut turned_living = list[index as usize].clone();
        let mut delay = turned_living.tl().delay();
        for i in 0..list.len() {
            if list[i].tl().delay() < delay && list[i].phys().is_living() {
                delay = list[i].tl().delay();
                turned_living = list[i].clone();
            }
        }
        let tn = &turned_living.living().turn_num;
        tn.set(tn.get() + 1);
        Some(turned_living)
    }
    /// C#: BaseGame.cs:515
    pub fn clear_all_npc(&self) {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for living in self.livings.borrow().iter() {
            if living.as_simple_npc().is_some() {
                list.push(living.clone());
            }
        }
        for living2 in list {
            remove_first(&mut self.livings.borrow_mut(), &living2);
            living2.dispose();
            self.send_remove_living(living2.phys().id());
        }
        let map = self.map();
        for physics in map.get_all_physical_safe() {
            if physics.as_simple_npc().is_some() {
                map.remove_physical(&physics);
            }
        }
    }
    /// C#: BaseGame.cs:540 (`m_tempBall` is only filled by PVEGame: empty in PVP)
    pub fn clear_ball(&self) {
        let list: Vec<Rc<Ball>> = self.temp_ball.borrow().iter().cloned().collect();
        for ball2 in list {
            remove_first(&mut self.temp_ball.borrow_mut(), &ball2);
            let phy: Rc<dyn PhysicalObject> = ball2.clone();
            self.remove_physical_obj(&phy, true);
        }
    }
    /// C#: BaseGame.cs:554
    pub fn clear_died_physicals(&self) {
        let list: Vec<Rc<dyn LivingObj>> = self.livings.borrow().iter().filter(|l| !l.phys().is_living()).cloned().collect();
        for item2 in list {
            remove_first(&mut self.livings.borrow_mut(), &item2);
            item2.dispose();
        }
        let list2: Vec<Rc<dyn TurnedLivingObj>> = self.turn_queue.borrow().iter().filter(|t| !t.phys().is_living()).cloned().collect();
        for item4 in list2 {
            remove_first(&mut self.turn_queue.borrow_mut(), &item4);
        }
        let map = self.map();
        for item5 in map.get_all_physical_safe() {
            if !item5.phys().is_living() && item5.as_player().is_none() {
                map.remove_physical(&item5);
            }
        }
    }
    /// C#: BaseGame.cs:590 (`m_loadingFiles` is only filled by PVEGame: empty in PVP)
    pub fn clear_loading_files(&self) {
        self.loading_files.borrow_mut().clear();
    }
    /// C#: BaseGame.cs:599
    pub fn add_ball(&self, ball: &Rc<Ball>, send_to_client: bool) -> Rc<Ball> {
        self.temp_ball.borrow_mut().push(ball.clone());
        let phy: Rc<dyn PhysicalObject> = ball.clone();
        self.add_physical_obj(&phy, send_to_client);
        ball.clone()
    }
    /// C#: BaseGame.cs:595
    pub fn clear_wait_timer(&self) {
        self.wait_timer.set(0);
    }
    /// C#: BaseGame.cs:605
    pub fn add_box(&self, item: &Rc<ItemInfo>, pos: Point, send_to_client: bool) -> Option<Rc<GameBox>> {
        let box_ = GameBox::new(self.next_physical_id(), "1", Some(item.clone()), 1);
        box_.set_xy_point(pos);
        let phy: Rc<dyn PhysicalObject> = box_.clone();
        // C# quirk: the box is added to the map (and sent) twice: here and again in AddBox(box, ..).
        self.add_physical_obj(&phy, send_to_client);
        self.add_box_obj(&box_, send_to_client)
    }
    /// C#: BaseGame.cs:613
    pub fn add_box_obj(&self, box_: &Rc<GameBox>, send_to_client: bool) -> Option<Rc<GameBox>> {
        self.temp_box.borrow_mut().push(box_.clone());
        let phy: Rc<dyn PhysicalObject> = box_.clone();
        self.add_physical_obj(&phy, send_to_client);
        Some(box_.clone())
    }
    /// C#: BaseGame.cs:620
    pub fn add_temp_ghost_point(&self, x: i32, y: i32) {
        self.temp_ghost_points.borrow_mut().push(Point::new(x, y));
    }
    /// C#: BaseGame.cs:625
    pub fn add_ghost_box(&self, pos: Point, type_: i32) -> Option<Rc<GameBox>> {
        let box_ = GameBox::new(self.next_physical_id(), "1", None, type_);
        box_.set_xy_point(pos);
        self.add_ghost_box_obj1(&box_)
    }
    /// C#: BaseGame.cs:632
    pub fn add_ghost_box_obj1(&self, box_: &Rc<GameBox>) -> Option<Rc<GameBox>> {
        self.temp_box.borrow_mut().push(box_.clone());
        let phy: Rc<dyn PhysicalObject> = box_.clone();
        self.add_ghost_box_obj(&phy);
        Some(box_.clone())
    }
    /// C#: BaseGame.cs:639
    pub fn check_ghost_box(&self) -> i32 {
        let mut source: Vec<Rc<GameBox>> = Vec::new();
        for simple_box in self.temp_box.borrow().iter() {
            if simple_box.type_() > 1 {
                source.push(simple_box.clone());
            }
        }
        source.len() as i32
    }
    /// C#: BaseGame.cs:652
    pub fn check_box(&self) {
        let temp: Vec<Rc<GameBox>> = self.temp_box.borrow().iter().filter(|b| !b.is_living()).cloned().collect();
        for b in temp {
            remove_first(&mut self.temp_box.borrow_mut(), &b);
            let phy: Rc<dyn PhysicalObject> = b.clone();
            self.remove_physical_obj(&phy, true);
        }
    }
    /// C#: BaseGame.cs:669
    pub fn draw_circle_points(&self, points: i32, dis: i32, radius: f64, center: Point) -> Vec<Point> {
        let mut point_list = Vec::new();
        let num1 = std::f64::consts::PI * 2.0 / points as f64;
        let mut num2 = radius;
        while num2 > dis as f64 {
            for index in 0..points {
                let num3 = num1 * index as f64;
                let point = Point::new(cast::to_i32(center.x as f64 + num2 * num3.cos()), cast::to_i32(center.y as f64 + num2 * num3.sin()));
                point_list.push(point);
            }
            num2 -= dis as f64;
        }
        point_list
    }
    /// C#: BaseGame.cs:685
    pub fn create_ghost_points(&self) {
        let info = self.map().info();
        let backround_height = info.backround_height;
        let center = Point::new(info.backround_widht / 2, backround_height / 2);
        let pts = self.draw_circle_points(backround_height, 30, (backround_height - 180) as f64, center);
        *self.temp_ghost_points.borrow_mut() = pts;
    }
    /// C#: BaseGame.cs:692
    pub fn create_box(&self) -> Vec<Rc<GameBox>> {
        let num1 = self.players.borrow().len() as i32 + 2;
        let mut num2 = 0;
        // C# `List<ItemInfo> info = null`: `info_set` stands for `info != null`. BoxDrop assigns `info` only
        // when it returns true (its list may then be null if no item could be created; that corner case
        // is taken as non-null here).
        let mut info: Vec<Rc<ItemInfo>> = Vec::new();
        let mut info_set = false;
        if self.current_turn_total_damage.get() > 0 {
            num2 = rnd::next_range(1, 3);
            let temp_count = self.temp_box.borrow().len() as i32;
            if temp_count + num2 > num1 {
                num2 = num1 - temp_count;
            }
            if num2 > 0 {
                info_set = DropInventory::box_drop(self.room_type.get(), &mut info);
            }
        }
        let died_player_count = self.get_died_player_count();
        let mut num3 = 0;
        let mut simple_box_list: Vec<Rc<GameBox>> = Vec::new();
        if died_player_count > 0 {
            num3 = rnd::next_max(died_player_count);
            if (self.temp_ghost_points.borrow().len() as i32) < num1 {
                self.create_ghost_points();
            }
            let count = self.temp_ghost_points.borrow().len();
            for index4 in 0..count {
                let index6 = rnd::next_max(self.temp_ghost_points.borrow().len() as i32) as usize;
                let mut g = self.temp_ghost_points.borrow_mut();
                let point2 = g[index6];
                g[index6] = g[index4];
                g[index4] = point2;
            }
            let num5 = died_player_count + num1 - self.check_ghost_box();
            if self.temp_ghost_points.borrow().len() as i32 > num5 {
                let num_array = [2, 3];
                for _index3 in 0..num5 {
                    let index7 = rnd::next_max(num_array.len() as i32) as usize;
                    let index8 = rnd::next_max(self.temp_ghost_points.borrow().len() as i32) as usize;
                    let pt = self.temp_ghost_points.borrow()[index8];
                    if let Some(b) = self.add_ghost_box(pt, num_array[index7]) {
                        simple_box_list.push(b);
                    }
                }
            }
        }
        if self.temp_box.borrow().len() as i32 + num2 + num3 > num1 {
            let _ = self.temp_box.borrow().len();
        }
        if info_set {
            let count = self.temp_points.borrow().len();
            for index2 in 0..count {
                let index5 = rnd::next_max(self.temp_points.borrow().len() as i32) as usize;
                let mut t = self.temp_points.borrow_mut();
                let point = t[index5];
                t[index5] = t[index2];
                t[index2] = point;
            }
            let num4 = std::cmp::min(info.len(), self.temp_points.borrow().len());
            for index in 0..num4 {
                let pt = self.temp_points.borrow()[index];
                if let Some(b) = self.add_box(&info[index], pt, false) {
                    simple_box_list.push(b);
                }
            }
        }
        self.temp_points.borrow_mut().clear();
        self.temp_ghost_points.borrow_mut().clear();
        simple_box_list
    }
    /// C#: BaseGame.cs:766 (virtual)
    pub fn base_check_state(&self, delay: i32) {
        let a: Rc<dyn IAction> = CheckPVPGameStateAction::new(delay);
        self.add_action(&a);
    }
    /// C#: BaseGame.cs:887 (internal)
    pub fn send_chat(&self, player: &Rc<dyn GamePlayer>, msg: &str) {
        if msg != "" {
            let pc = player.player_character();
            let mut pkg = Packet::with_client(19, pc.id.get());
            pkg.write_int(player.zone_id());
            pkg.write_byte(9);
            pkg.write_bool(false);
            pkg.write_string(&pc.nick_name.borrow().clone());
            pkg.write_string(msg);
            self.send_to_all(&mut pkg);
        }
    }
    /// C#: BaseGame.cs:901
    pub fn find_all_turn_boss_living(&self) -> Vec<Rc<dyn LivingObj>> {
        let mut list: Vec<Rc<dyn LivingObj>> = Vec::new();
        for living in self.turn_queue() {
            if living.as_simple_boss().is_some() && living.phys().is_living() {
                list.push(living.me_living());
            }
        }
        list
    }
    /// C#: BaseGame.cs:914
    pub fn find_far_player(&self, x: i32, y: i32) -> Option<Rc<Player>> {
        let mut min_value = f64::MIN;
        let mut player: Option<Rc<Player>> = None;
        for player2 in self.player_values() {
            if player2.is_living() && !player2.player_detail().is_viewer() {
                let num2 = player2.distance(x, y);
                if num2 > min_value {
                    min_value = num2;
                    player = Some(player2);
                }
            }
        }
        player
    }
    /// C#: BaseGame.cs:936
    pub fn gain_couple_gp(&self, player: &Rc<Player>, gp: i32) -> i32 {
        let array = self.get_same_team_player(player);
        for p in array.iter() {
            if p.player_detail().player_character().spouse_id.get() == player.player_detail().player_character().spouse_id.get() {
                return cast::to_i32(gp as f64 * 1.5);
            }
        }
        gp
    }
    /// C#: BaseGame.cs:949
    pub fn findlivingby_dir(&self, npc: &Rc<dyn LivingObj>) -> i32 {
        let mut num = 0;
        let mut num2 = 0;
        for player in self.player_values() {
            if player.is_living() && !player.player_detail().is_viewer() {
                if player.x() > npc.x() {
                    num2 += 1;
                } else {
                    num += 1;
                }
            }
        }
        if num2 > num {
            return 1;
        }
        if num2 < num {
            return -1;
        }
        -npc.direction()
    }
    /// C#: BaseGame.cs:991
    pub fn find_nearest_helper(&self, x: i32, y: i32) -> Option<Rc<dyn LivingObj>> {
        let mut max_value = f64::MAX;
        let mut living: Option<Rc<dyn LivingObj>> = None;
        for living2 in self.turn_queue() {
            if living2.phys().is_living() && (living2.as_player().is_some() || living2.living().config().is_helper.get()) {
                let num2 = living2.phys().distance(x, y);
                if num2 < max_value {
                    max_value = num2;
                    living = Some(living2.me_living());
                }
            }
        }
        living
    }
    /// C#: BaseGame.cs:1010
    pub fn find_nearest_player(&self, x: i32, y: i32) -> Option<Rc<Player>> {
        let mut max_value = f64::MAX;
        let mut player: Option<Rc<Player>> = None;
        for player2 in self.player_values() {
            if player2.is_living() && !player2.player_detail().is_viewer() {
                let num2 = player2.distance(x, y);
                if num2 < max_value {
                    max_value = num2;
                    player = Some(player2);
                }
            }
        }
        player
    }
    /// C#: BaseGame.cs:1060
    pub fn find_all_turn_living(&self) -> Vec<Rc<dyn TurnedLivingObj>> {
        let mut list = Vec::new();
        for item in self.turn_queue() {
            let is_player_turn = match item.as_player() {
                Some(p) => item.phys().is_living() && p.is_active(),
                None => false,
            };
            let is_boss_turn = item.as_simple_boss().is_some() && item.living().config().is_turn.get() && item.phys().is_living();
            if is_player_turn || is_boss_turn {
                list.push(item);
            }
        }
        list
    }
    /// C#: BaseGame.cs:1073
    pub fn find_player(&self, id: i32) -> Option<Rc<Player>> {
        let players = self.players.borrow();
        if players.contains_key(&id) {
            return players.get(&id).cloned();
        }
        None
    }
    /// C#: BaseGame.cs:1085
    pub fn find_physical_obj_by_name(&self, name: &str) -> Vec<Rc<dyn PhysicalObject>> {
        let mut list = Vec::new();
        for obj2 in self.map().get_all_physical_obj_safe() {
            if obj2.pobj().name() == name {
                list.push(obj2);
            }
        }
        list
    }
    /// C#: BaseGame.cs:1098
    pub fn find_random_living(&self) -> Option<Rc<dyn LivingObj>> {
        let list: Vec<Rc<dyn LivingObj>> = self.livings.borrow().iter().filter(|l| l.phys().is_living()).cloned().collect();
        let mut living = None;
        let num = rnd::next_range(0, list.len() as i32);
        if !list.is_empty() {
            living = Some(list[num as usize].clone());
        }
        living
    }
    /// C#: BaseGame.cs:1117
    pub fn find_random_player(&self) -> Option<Rc<Player>> {
        if self.players.borrow().len() > 0 {
            let mut list = Vec::new();
            for value in self.player_values() {
                if value.is_living() && value.is_active() && !value.player_detail().is_viewer() {
                    list.push(value);
                }
            }
            let index = rnd::next_range(0, list.len() as i32);
            return Some(list[index as usize].clone());
        }
        None
    }
    /// C#: BaseGame.cs:1138
    pub fn find_random_player_max(&self, max: i32) -> Vec<Rc<Player>> {
        let mut listrt = Vec::new();
        if self.players.borrow().len() > 0 {
            let mut list = Vec::new();
            for player in self.player_values() {
                if player.is_living() && !player.player_detail().is_viewer() {
                    list.push(player);
                }
            }
            for _i in 0..max {
                let next = rnd::next_range(0, list.len() as i32) as usize;
                listrt.push(list[next].clone());
                list.remove(next);
                if list.is_empty() {
                    break;
                }
            }
        }
        listrt
    }
    /// C#: BaseGame.cs:1165
    pub fn find_random_player_not_lock(&self) -> Option<Rc<Player>> {
        let mut source = Vec::new();
        for player in self.player_values() {
            if player.is_living() && player.state() != 9 {
                source.push(player);
            }
        }
        if !source.is_empty() {
            let index = rnd::next_range(0, source.len() as i32);
            return Some(source[index as usize].clone());
        }
        None
    }
    /// C#: BaseGame.cs:1183
    pub fn get_all_enemy_players(&self, living: &Rc<dyn LivingObj>) -> Vec<Rc<Player>> {
        let team = living.living().team();
        self.player_values().into_iter().filter(|p| p.team() != team).collect()
    }
    /// C#: BaseGame.cs:1199
    pub fn get_all_fight_players(&self) -> Vec<Rc<Player>> {
        self.player_values()
    }
    /// C#: BaseGame.cs:1209
    pub fn get_all_fighting_players(&self) -> Vec<Rc<Player>> {
        let mut list = Vec::new();
        for p in self.player_values() {
            if p.player_detail().is_viewer() {
                continue;
            }
            list.push(p);
        }
        list
    }
    /// C#: BaseGame.cs:1225
    pub fn get_all_living_players(&self) -> Vec<Rc<Player>> {
        self.player_values().into_iter().filter(|p| p.is_living()).collect()
    }
    /// C#: BaseGame.cs:1241 (C# quirk: `prop` is ignored, the test is `Properties1 == 2`)
    pub fn get_all_living_players_by_properties(&self, _prop: i32) -> Vec<Rc<Player>> {
        self.player_values().into_iter().filter(|p| p.is_living() && p.properties1() == 2).collect()
    }
    /// C#: BaseGame.cs:1257
    pub fn get_all_players(&self) -> Vec<Rc<Player>> {
        self.get_all_fight_players()
    }
    /// C#: BaseGame.cs:1262
    pub fn get_all_team_players(&self, living: &Rc<dyn LivingObj>) -> Vec<Rc<Player>> {
        let team = living.living().team();
        self.player_values().into_iter().filter(|p| p.team() == team).collect()
    }
    /// C#: BaseGame.cs:1278
    pub fn get_boss_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        self.livings.borrow().iter().filter(|l| l.phys().is_living() && l.as_simple_boss().is_some()).cloned().collect()
    }
    /// C#: BaseGame.cs:1291
    pub fn find_appoint_de_gree_npc(&self, degree: i32) -> Vec<Rc<dyn LivingObj>> {
        let mut npc: Vec<Rc<dyn LivingObj>> = Vec::new();
        for p3 in self.livings.borrow().iter() {
            if p3.phys().is_living() && p3.living().degree() == degree {
                npc.push(p3.clone());
            }
        }
        for p2 in self.decklivings.borrow().iter() {
            if p2.phys().is_living() && p2.living().degree() == degree {
                npc.push(p2.clone());
            }
        }
        for p in self.turn_queue.borrow().iter() {
            if p.phys().is_living() && p.living().degree() == degree {
                npc.push(p.me_living());
            }
        }
        npc
    }
    /// C#: BaseGame.cs:1318
    pub fn get_died_boss_count(&self) -> i32 {
        self.find_all_boss().iter().filter(|b| !b.is_living()).count() as i32
    }
    /// C#: BaseGame.cs:1332
    pub fn get_died_count(&self) -> i32 {
        self.get_died_npc_count() + self.get_died_boss_count()
    }
    /// C#: BaseGame.cs:1337
    pub fn get_died_npc_count(&self) -> i32 {
        self.find_all_npc().iter().filter(|n| !n.is_living()).count() as i32
    }
    /// C#: BaseGame.cs:1351
    pub fn get_died_player_count(&self) -> i32 {
        let mut num = 0;
        for player in self.player_values() {
            if player.is_active() && !player.is_living() {
                num += 1;
            }
        }
        num
    }
    /// C#: BaseGame.cs:1364
    pub fn get_fight_football_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        self.livings.borrow().iter().filter(|l| l.as_simple_npc().is_some()).cloned().collect()
    }
    /// C#: BaseGame.cs:1377
    pub fn get_frost_player_radom(&self) -> Option<Rc<Player>> {
        let all_fight_players = self.get_all_fight_players();
        let mut source = Vec::new();
        for player in all_fight_players {
            if player.is_frost() {
                source.push(player);
            }
        }
        if !source.is_empty() {
            let index = rnd::next_range(0, source.len() as i32);
            return Some(source[index as usize].clone());
        }
        None
    }
    /// C#: BaseGame.cs:1396
    pub fn get_high_delay_turn(&self) -> i32 {
        let mut delay = i32::MIN;
        for living in self.turn_queue.borrow().iter() {
            if living.tl().delay() > delay {
                delay = living.tl().delay();
            }
        }
        delay
    }
    /// C#: BaseGame.cs:1410
    pub fn get_lived_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        self.livings.borrow().iter().filter(|l| l.phys().is_living()).cloned().collect()
    }
    /// C#: BaseGame.cs:1423
    pub fn get_lived_livings_had_turn(&self) -> Vec<Rc<dyn LivingObj>> {
        self.livings
            .borrow()
            .iter()
            .filter(|l| l.phys().is_living() && l.as_simple_npc().is_some() && l.living().config().is_turn.get())
            .cloned()
            .collect()
    }
    /// C#: BaseGame.cs:1436
    pub fn get_lived_npcs(&self, npc_id: i32) -> Vec<Rc<dyn LivingObj>> {
        self.livings
            .borrow()
            .iter()
            .filter(|l| l.phys().is_living() && l.as_simple_npc().map_or(false, |n| n.npc_info().id == npc_id))
            .cloned()
            .collect()
    }
    /// C#: BaseGame.cs:1449
    pub fn get_low_delay_turn(&self) -> i32 {
        let mut num = i32::MAX;
        for item in self.turn_queue.borrow().iter() {
            if item.tl().delay() < num {
                num = item.tl().delay();
            }
        }
        num
    }
    /// C#: BaseGame.cs:1463
    pub fn get_next_wind(&self) -> f32 {
        if self.frozen_wind.get() {
            return 0.0;
        }
        let num = cast::f32_to_i32(self.wind() * 10.0);
        let num2;
        if num > self.next_wind.get() {
            num2 = num - rnd::next_max(11);
            if num <= self.next_wind.get() {
                self.next_wind.set(rnd::next_range(-40, 40));
            }
        } else {
            num2 = num + rnd::next_max(11);
            if num >= self.next_wind.get() {
                self.next_wind.set(rnd::next_range(-40, 40));
            }
        }
        num2 as f32 / 10.0
    }
    /// C#: BaseGame.cs:1490
    pub fn get_no_hole_player_random(&self) -> Option<Rc<Player>> {
        let all_fight_players = self.get_all_fight_players();
        let mut source = Vec::new();
        for player in all_fight_players {
            if player.is_no_hole() {
                source.push(player);
            }
        }
        if !source.is_empty() {
            let index = rnd::next_range(0, source.len() as i32);
            return Some(source[index as usize].clone());
        }
        None
    }
    /// C#: BaseGame.cs:1509
    pub fn get_player(&self, gp: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        for player2 in self.player_values() {
            if rc_eq(&player2.player_detail(), gp) {
                return Some(player2);
            }
        }
        None
    }
    /// C#: BaseGame.cs:1525
    pub fn get_player_by_index(&self, index: i32) -> Option<Rc<Player>> {
        if index < 0 {
            panic!("ArgumentOutOfRangeException: index");
        }
        let p = self.players.borrow().values().nth(index as usize).cloned();
        Some(p.expect("ArgumentOutOfRangeException: index"))
    }
    /// C#: BaseGame.cs:1530
    pub fn get_player_count(&self) -> i32 {
        self.get_all_fight_players().len() as i32
    }
    /// C#: BaseGame.cs:1535
    pub fn get_player_point(&self, team: i32) -> Point {
        let mut map_pos: MapPoint = MapMgr::get_pve_map_random_pos(self.map().info().id).expect("null: MapPoint").clone();
        self.get_player_point_map(&mut map_pos, team)
    }
    /// C#: BaseGame.cs:1541 (protected). `map_pos` is the caller's own copy (MapMgr returns a new MapPoint), and
    /// the chosen point is removed from it, so it is `&mut`.
    pub fn get_player_point_map(&self, map_pos: &mut MapPoint, team: i32) -> Point {
        let list = if team == 1 { &mut map_pos.pos_x } else { &mut map_pos.pos_x1 };
        let num = rnd::next_max(list.len() as i32);
        let item = list[num as usize];
        // List.Remove(item): the first equal point
        if let Some(i) = list.iter().position(|p| *p == item) {
            list.remove(i);
        }
        item
    }
    /// C#: BaseGame.cs:1550
    pub fn get_same_team(&self) -> bool {
        let mut flag = false;
        let all_players = self.get_all_players();
        for p in all_players.iter() {
            if p.team() != all_players[0].team() {
                return false;
            }
            flag = true;
        }
        flag
    }
    /// C#: BaseGame.cs:1566
    pub fn get_turn_time(&self) -> i32 {
        match self.time_type.get() {
            1 => 8,
            2 => 10,
            3 => 12,
            4 => 16,
            5 => 21,
            6 => 31,
            _ => 10,
        }
    }
    /// C#: BaseGame.cs:1580
    pub fn get_turn_wait_time_next(&self, _is_next_turn: bool) -> i32 {
        match self.time_type.get() {
            1 => 5,
            2 => 7,
            3 => 10,
            4 => 15,
            5 => 20,
            6 => 30,
            _ => 7,
        }
    }
    /// C#: BaseGame.cs:1594
    pub fn get_turn_wait_time(&self) -> i32 {
        self.time_type.get()
    }
    /// C#: BaseGame.cs:1599
    pub fn get_vane(&self, wind: i32, param: i32) -> u8 {
        let wind = wind.wrapping_abs();
        if wind < 0 {
            // Math.Abs(int.MinValue) throws OverflowException
            panic!("OverflowException: Negating the minimum value of a twos complement number is invalid.");
        }
        match param {
            1 => WindMgr::get_wind_id(wind, 1),
            3 => WindMgr::get_wind_id(wind, 3),
            _ => 0,
        }
    }
    /// C#: BaseGame.cs:1610
    pub fn get_wait_timer(&self) -> i64 {
        self.wait_timer.get()
    }
    /// C#: BaseGame.cs:1615
    pub fn get_wait_timer_left(&self) -> i32 {
        let long_1 = self.long_1.get();
        if long_1 <= 0 {
            return 0;
        }
        let num = if clock::ticks() > long_1 { clock::ticks() - long_1 } else { long_1 - clock::ticks() };
        if num > 10000 {
            return 1000;
        }
        num as i32
    }
    /// C#: BaseGame.cs:1629
    pub fn is_all_complete(&self) -> bool {
        for p in self.get_all_fight_players() {
            if p.loading_process() < 100 {
                return false;
            }
        }
        true
    }
    /// C#: BaseGame.cs:1641 (internal)
    pub fn is_trainer(&self) -> bool {
        self.room_type() == ERoomType::Freshman
    }
    /// C#: BaseGame.cs:1646 (internal)
    pub fn method_10(&self, int_3: i32, int_4: i32, int_5: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(62);
        pkg.write_int(int_5);
        pkg.write_int(int_3);
        pkg.write_int(int_4);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1656 (internal)
    pub fn method_18(&self, living_0: &Rc<dyn LivingObj>, int_4: i32, int_5: i32, int_6: i32, int_7: i32, string_0: &str, string_1: &str, int_8: i32) {
        let id = living_0.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(55);
        pkg.write_int(int_4);
        pkg.write_int(int_5);
        pkg.write_int(int_6);
        pkg.write_int(int_7);
        pkg.write_int(int_8);
        pkg.write_string(or_empty(string_0));
        pkg.write_string(or_empty(string_1));
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1673 (internal)
    pub fn method_24(&self, living_0: &Rc<dyn LivingObj>) {
        let id = living_0.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(72);
        pkg.write_int(living_0.x());
        pkg.write_int(living_0.y());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1685 (internal)
    pub fn send_living_action_mapping(&self, id: i32, source: &str, value: &str) {
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(223);
        pkg.write_int(id);
        pkg.write_string(source);
        pkg.write_string(value);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1696 (internal)
    pub fn method_30(&self, living_0: &Rc<dyn LivingObj>) {
        let id = living_0.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(33);
        pkg.write_bool(living_0.is_frost());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1707 (internal)
    pub fn method_39(&self, player_0: &Rc<Player>, int_4: i32, int_5: i32, int_6: i32) {
        let id = player_0.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(32);
        pkg.write_byte(int_4 as u8);
        pkg.write_int(int_5);
        pkg.write_int(int_6);
        pkg.write_int(id);
        pkg.write_bool(false);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1722 (internal)
    pub fn send_lock_focus(&self, is_lock: bool) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(69);
        pkg.write_bool(is_lock);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1730 (internal)
    pub fn method_47(&self, living_0: &Rc<dyn LivingObj>, int_4: i32, bool_0: bool) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living_0.phys().id();
        pkg.write_byte(128);
        pkg.write_int(int_4);
        pkg.write_bool(bool_0);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1742 (internal)
    pub fn method_59(&self, living_0: &Rc<dyn LivingObj>, int_3: i32, bool_1: bool) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living_0.phys().id();
        pkg.write_byte(128);
        pkg.write_int(int_3);
        pkg.write_bool(bool_1);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1752 (internal; C# default `count = 1`)
    pub fn update_player_buff(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool, count: i32) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living.phys().id();
        pkg.write_byte(128);
        pkg.write_int(type_);
        pkg.write_bool(state);
        pkg.write_int(count);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1763 (internal)
    pub fn send_living_bolt_move(&self, living: &Rc<dyn LivingObj>) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(72);
        pkg.write_int(living.x());
        pkg.write_int(living.y());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1773 (virtual). A PVEGame runs its override (PVEGame.cs:1310).
    pub fn minus_delays(&self, lowest_delay: i32) {
        if self.is_pve {
            return self.pve_minus_delays(lowest_delay);
        }
        self.base_minus_delays(lowest_delay);
    }
    /// C#: BaseGame.cs:1773 (virtual) -- BaseGame body
    pub fn base_minus_delays(&self, lowest_delay: i32) {
        for item in self.turn_queue() {
            let tl = item.tl();
            tl.set_delay(tl.delay() - lowest_delay);
        }
    }
    /// C#: BaseGame.cs:1781 (protected)
    pub fn on_begin_new_turn(&self) {
        if self.begin_new_turn.is_set() {
            self.begin_new_turn.raise(&self.me());
        }
    }
    /// C#: BaseGame.cs:1789
    pub fn on_game_npc_die(&self, id: i32) {
        if self.game_npc_die.is_set() {
            self.game_npc_die.raise(&id);
        }
    }
    /// C#: BaseGame.cs:1797 (C# quirk: the `BossWar` argument is ignored, `BossWarField` is raised instead)
    pub fn on_game_over_log(&self, _room_id: i32, _room_type: ERoomType, _fight_type: EGameType, _change_team: i32, _play_begin: NaiveDateTime, _play_end: NaiveDateTime, _user_count: i32, _map_id: i32, _team_a: &str, _team_b: &str, _play_result: &str, _win_team: i32, _boss_war: &str) {
        if self.game_over_log.is_set() {
            let args = GameOverLogArgs {
                room_id: _room_id,
                room_type: _room_type,
                fight_type: _fight_type,
                change_team: _change_team,
                play_begin: _play_begin,
                play_end: _play_end,
                user_count: _user_count,
                map_id: _map_id,
                team_a: _team_a.to_string(),
                team_b: _team_b.to_string(),
                play_result: _play_result.to_string(),
                win_team: _win_team,
                boss_war: self.boss_war_field.borrow().clone(),
            };
            self.game_over_log.raise(&args);
        }
    }
    /// C#: BaseGame.cs:1805 (protected)
    pub fn on_game_overred(&self) {
        if self.game_overred.is_set() {
            self.game_overred.raise(&self.me());
        }
    }
    /// C#: BaseGame.cs:1813 (override)
    pub fn pause(&self, time: i32) {
        self.pass_tick.set(std::cmp::max(self.pass_tick.get(), clock::ticks() + time as i64));
    }
    /// C#: BaseGame.cs:1818 (internal)
    pub fn ped_suik_aov(&self, living_0: &Rc<dyn LivingObj>, int_4: i32) {
        let id = living_0.phys().id();
        let mut pkg = Packet::new(91);
        pkg.param1 = id;
        pkg.write_byte(80);
        pkg.write_int(id);
        pkg.write_int(int_4);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1830 (override)
    pub fn process_data(&self, packet: &mut Packet) {
        let player = self.players.borrow().get(&packet.param1).cloned();
        if let Some(player) = player {
            let a: Rc<dyn IAction> = ProcessPacketAction::new(&player, packet);
            self.add_action(&a);
        }
    }
    /// C#: BaseGame.cs:1839
    pub fn find_player_with_user_id(&self, userid: i32) -> Option<Rc<Player>> {
        if self.players.borrow().len() > 0 {
            for player in self.player_values() {
                if player.player_detail().player_character().id.get() == userid {
                    return Some(player);
                }
            }
        }
        None
    }
    /// C#: BaseGame.cs:1857
    pub fn remove_livings(&self, id: i32) {
        self.send_remove_living(id);
    }
    /// C#: BaseGame.cs:1862
    pub fn remove_living(&self, id: i32) {
        self.send_remove_living(id);
    }
    /// C#: BaseGame.cs:1867
    pub fn remove_living_obj(&self, living: &Rc<dyn LivingObj>, send_to_client: bool) {
        let phy: Rc<dyn PhysObj> = living.clone();
        self.map().remove_physical(&phy);
        if send_to_client {
            self.send_remove_living(living.phys().id());
        }
    }
    /// C#: BaseGame.cs:1876 (override)
    pub fn base_remove_player(&self, gp: &Rc<dyn GamePlayer>, _is_kick: bool) -> Option<Rc<Player>> {
        let mut player: Option<Rc<Player>> = None;
        for p in self.player_values() {
            if rc_eq(&p.player_detail(), gp) {
                self.players.borrow_mut().remove(&p.id());
                player = Some(p);
                break;
            }
        }
        if let Some(p) = &player {
            remove_first(&mut self.turn_queue.borrow_mut(), p);
        }
        if let Some(p) = &player {
            let a: Rc<dyn IAction> = RemovePlayerAction::new(p);
            self.add_action(&a);
        }
        player
    }
    /// C#: BaseGame.cs:1905
    pub fn remove_physical_obj(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        let p: Rc<dyn PhysObj> = phy.clone();
        self.map().remove_physical(&p);
        // phy.SetGame(null)
        *phy.pobj().game.borrow_mut() = None;
        if send_to_client {
            self.send_remove_physical_obj(phy);
        }
    }
    /// C#: BaseGame.cs:1915 (override)
    pub fn resume(&self) {
        self.pass_tick.set(0);
    }
    /// C#: BaseGame.cs:1920
    pub fn select_object(&self, _id: i32, _zone_id: i32) {}
    /// C#: BaseGame.cs:1927 (internal)
    pub fn send_show_blood_item(&self, living_id: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(73);
        pkg.write_int(living_id);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1935 (internal)
    pub fn send_add_living(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        let config = l.config();
        let mut pkg = Packet::new(91);
        pkg.param1 = l.id();
        pkg.write_byte(64);
        pkg.write_byte(l.type_().0 as u8);
        pkg.write_int(l.id());
        pkg.write_string(&l.name());
        pkg.write_string(&l.model_id());
        pkg.write_string(&l.action_str());
        pkg.write_int(living.x());
        pkg.write_int(living.y());
        pkg.write_int(l.blood());
        pkg.write_int(l.max_blood());
        pkg.write_int(l.team());
        pkg.write_byte(living.direction() as u8);
        pkg.write_byte(config.is_botom.get());
        pkg.write_bool(config.is_show_blood.get());
        pkg.write_bool(config.is_show_small_map_point.get());
        pkg.write_int(0);
        pkg.write_int(0);
        pkg.write_bool(living.is_frost());
        pkg.write_bool(living.is_hide());
        pkg.write_bool(living.is_no_hole());
        pkg.write_bool(false);
        pkg.write_int(0);
        if self.room_type.get() == ERoomType::ActivityDungeon {
            if let Some(boss) = living.as_simple_boss() {
                pkg.write_int(boss.npc_info().id);
            }
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1968 (internal)
    pub fn send_add_physical_obj(&self, obj: &Rc<dyn PhysicalObject>) {
        let o = obj.pobj();
        let mut pkg = Packet::new(91);
        pkg.write_byte(48);
        pkg.write_int(o.id());
        pkg.write_int(obj.type_()); // virtual (Box/Layer/Ball/... override it)
        pkg.write_int(obj.x());
        pkg.write_int(obj.y());
        pkg.write_string(&o.model());
        pkg.write_string(&o.current_action());
        pkg.write_int(o.scale());
        pkg.write_int(o.scale());
        pkg.write_int(o.rotation());
        pkg.write_int(obj.phy_bring_to_front());
        pkg.write_int(o.type_effect());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:1986 (internal)
    pub fn send_add_physical_tip(&self, obj: &Rc<dyn PhysicalObject>) {
        let o = obj.pobj();
        let mut pkg = Packet::new(91);
        pkg.write_byte(68);
        pkg.write_int(o.id());
        pkg.write_int(obj.type_()); // virtual
        pkg.write_int(obj.x());
        pkg.write_int(obj.y());
        pkg.write_string(&o.model());
        pkg.write_string(&o.current_action());
        pkg.write_int(o.scale());
        pkg.write_int(o.rotation());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2001 (internal)
    pub fn send_attack_effect(&self, player: &Rc<dyn LivingObj>, type_: i32) {
        let mut pkg = Packet::new(91);
        pkg.param1 = player.phys().id();
        pkg.write_byte(129);
        pkg.write_bool(true);
        pkg.write_int(type_);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2037 (internal)
    pub fn send_create_game(&self) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        if self.room_type.get() == ERoomType::Match {
            // GSPacketIn clonePkg = pkg.Clone(); clonePkg.ClearOffset();  (unused copy)
            let _clone_pkg = pkg.clone();
        }
        pkg.write_byte(ETankCmdType::GAME_CREATE.0 as u8);
        pkg.write_int(self.room_type.get().0 as u8 as i32);
        pkg.write_int(self.game_type.get().0 as u8 as i32);
        pkg.write_int(self.time_type.get());
        let all_fight_players = self.get_all_fight_players();
        pkg.write_int(all_fight_players.len() as i32);
        for player in all_fight_players.iter() {
            let player_detail = player.player_detail();
            let pc = player_detail.player_character();
            pkg.write_int(player_detail.zone_id());
            pkg.write_string(&player_detail.zone_name());
            pkg.write_int(pc.id.get());
            pkg.write_string(&pc.nick_name.borrow().clone());
            // pkg.WriteBoolean(playerDetail.IsViewer);
            pkg.write_bool(false);
            pkg.write_byte(pc.type_vip.get());
            pkg.write_int(pc.vip_level.get());
            pkg.write_bool(pc.sex.get());
            pkg.write_int(pc.hide.get());
            pkg.write_string(&pc.style.borrow().clone());
            pkg.write_string(&pc.colors.borrow().clone());
            pkg.write_string(&pc.skin.borrow().clone());
            pkg.write_int(pc.grade.get());
            pkg.write_int(pc.repute.get());
            match player_detail.main_weapon() {
                None => pkg.write_int(0),
                Some(w) => {
                    pkg.write_int(w.template_id());
                    pkg.write_int(w.refinery_level());
                    pkg.write_string(&w.template.get().expect("null: Template").name);
                    // DateTime.MinValue
                    let min = chrono::NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
                    pkg.write_datetime(&min);
                }
            }
            match player_detail.second_weapon() {
                None => pkg.write_int(0),
                Some(w) => pkg.write_int(w.template_id()),
            }
            pkg.write_int(pc.nimbus.get());
            pkg.write_bool(pc.is_show_consortia.get());
            pkg.write_int(pc.consortia_id.get());
            pkg.write_string(&pc.consortia_name.borrow().clone());
            pkg.write_int(pc.badge_id.get());
            pkg.write_int(pc.consortia_level.get());
            pkg.write_int(pc.consortia_repute.get());
            pkg.write_int(pc.win.get());
            pkg.write_int(pc.total.get());
            pkg.write_int(pc.fight_power.get());
            pkg.write_int(pc.apprenticeship_state.get());
            pkg.write_int(pc.master_id.get());
            pkg.write_string(&pc.master_or_apprentices.borrow().clone());
            pkg.write_int(pc.achievement_point.get());
            pkg.write_string(&pc.honor.borrow().clone());
            pkg.write_int(pc.offer.get());
            let mi = player.player_detail().match_info().expect("null: MatchInfo");
            pkg.write_bool(mi.daily_league_first.get());
            pkg.write_int(mi.daily_league_last_score.get());
            pkg.write_bool(pc.is_married.get());
            if pc.is_married.get() {
                pkg.write_int(pc.spouse_id.get());
                pkg.write_string(&pc.spouse_name.borrow().clone());
            }
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(0);
            pkg.write_int(player.team());
            pkg.write_int(player.id());
            pkg.write_int(player.max_blood());
            let pet = match player.pet() {
                None => {
                    pkg.write_int(0);
                    continue;
                }
                Some(pet) => pet,
            };
            pkg.write_int(1);
            pkg.write_int(pet.place.get());
            pkg.write_int(pet.template_id.get());
            pkg.write_int(pet.id.get());
            pkg.write_string(&pet.name.borrow().clone());
            pkg.write_int(pet.user_id.get());
            pkg.write_int(pet.level.get());
            let skill_equip = pet.skill_equip.borrow().clone();
            let skill_equips: Vec<&str> = skill_equip.split('|').collect();
            pkg.write_int(skill_equips.len() as i32);
            for skill in skill_equips.iter() {
                let parts: Vec<&str> = skill.split(',').collect();
                pkg.write_int(parse_int(parts.get(1).copied().expect("IndexOutOfRangeException")));
                pkg.write_int(parse_int(parts[0]));
            }
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2146 (internal)
    pub fn send_equip_effect(&self, _player: &Rc<dyn LivingObj>, buffer: &str) {
        let mut pkg = Packet::new(3);
        pkg.write_int(3);
        pkg.write_string(buffer);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2154 (internal)
    pub fn send_fight_achievement(&self, living: &Rc<dyn LivingObj>, achiev_id: i32, dis: i32, delay: i32) {
        let g = living.living().game();
        if g.room_type() == ERoomType::Match || g.room_type() == ERoomType::Freedom {
            let mut pkg = Packet::new(91);
            pkg.write_byte(238);
            pkg.write_int(achiev_id);
            pkg.write_int(dis);
            pkg.write_int(delay);
            self.send_to_all(&mut pkg);
        }
    }
    /// C#: BaseGame.cs:2178 (internal)
    pub fn send_game_big_box(&self, player: &Rc<dyn LivingObj>, list_template: &[i32]) {
        let mut pkg = Packet::with_client(91, player.phys().id());
        pkg.write_byte(136);
        pkg.write_int(list_template.len() as i32);
        for num in list_template.iter() {
            pkg.write_int(*num);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2190 (internal)
    pub fn send_game_next_turn(&self, living: &Rc<dyn LivingObj>, game: &Rc<BaseGame>, new_boxes: &[Rc<GameBox>]) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(6);
        let wind = cast::to_i32(game.wind() as f64 * 10.0);
        pkg.write_bool(wind > 0);
        pkg.write_byte(self.get_vane(wind, 1));
        pkg.write_byte(self.get_vane(wind, 2));
        pkg.write_byte(self.get_vane(wind, 3));
        pkg.write_bool(living.is_hide());
        pkg.write_int(self.get_turn_time());
        pkg.write_int(new_boxes.len() as i32);
        for simple_box in new_boxes.iter() {
            pkg.write_int(simple_box.id());
            pkg.write_int(simple_box.x());
            pkg.write_int(simple_box.y());
            pkg.write_int(simple_box.type_());
        }
        let all_fight_players = game.get_all_fight_players();
        pkg.write_int(all_fight_players.len() as i32);
        for player in all_fight_players.iter() {
            pkg.write_int(player.id());
            pkg.write_bool(player.is_living());
            pkg.write_int(player.x());
            pkg.write_int(player.y());
            pkg.write_int(player.blood());
            pkg.write_bool(player.is_no_hole());
            pkg.write_int(player.energy());
            pkg.write_int(player.psychic());
            pkg.write_int(player.dander());
            if player.pet().is_none() {
                pkg.write_int(0);
                pkg.write_int(0);
            } else {
                pkg.write_int(player.pet_max_mp());
                pkg.write_int(player.pet_mp());
            }
            pkg.write_int(Player::shoot_count(player));
            pkg.write_int(player.fly_count());
        }
        pkg.write_int(game.turn_index());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2240 (internal)
    pub fn method_50(&self, player_0: &Rc<Player>, int_4: i32) {
        let cus = player_0.pet_effects().current_use_skill.get();
        self.method_51(player_0, cus, player_0.pet_effects().current_use_skill.get() != 0, int_4);
    }
    /// C#: BaseGame.cs:2245 (internal)
    pub fn method_51(&self, player_0: &Rc<Player>, int_4: i32, bool_1: bool, int_5: i32) {
        let id = player_0.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(144);
        pkg.write_int(int_4);
        pkg.write_bool(bool_1);
        pkg.write_int(int_5);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2256 (internal)
    pub fn send_round_one_end(&self, living_0: &Rc<dyn LivingObj>) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(4);
        living_0.as_player().expect("null: living_0 as Player").player_detail().send_tcp(&mut pkg);
    }
    /// C#: BaseGame.cs:2263 (internal)
    pub fn send_game_change_target(&self, id: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(ETankCmdType::CHANGE_TARGET.0 as u8);
        pkg.write_int(id);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2271 (internal)
    pub fn send_game_pick_box(&self, player: &Rc<dyn LivingObj>, index: i32, ark_type: i32, goods: &str) {
        let mut pkg = Packet::with_client(91, player.phys().id());
        pkg.write_byte(49);
        pkg.write_byte(index as u8);
        pkg.write_byte(ark_type as u8);
        pkg.write_string(goods);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2281 (internal)
    pub fn send_game_player_property(&self, living: &Rc<dyn LivingObj>, type_: &str, state: &str) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(41);
        pkg.write_string(type_);
        pkg.write_string(state);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2293 (internal)
    pub fn send_game_player_take_card(&self, player: &Rc<Player>, is_auto: bool, index: i32, template_id: i32, count: i32) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(98);
        pkg.write_bool(is_auto);
        pkg.write_byte(index as u8);
        pkg.write_int(template_id);
        pkg.write_int(count);
        pkg.write_bool(false);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2306 (internal)
    pub fn send_game_update_ball(&self, player: &Rc<Player>, special: bool) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(20);
        pkg.write_bool(special);
        pkg.write_int(player.current_ball().expect("null: CurrentBall").id);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2318 (internal)
    pub fn send_game_update_dander(&self, player: &Rc<dyn TurnedLivingObj>) {
        let id = player.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(14);
        pkg.write_int(player.tl().dander());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2329 (internal)
    pub fn send_game_update_frozen_state(&self, player: &Rc<dyn LivingObj>) {
        let id = player.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(33);
        pkg.write_bool(player.is_frost());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2340 (internal)
    pub fn send_game_update_health(&self, living: &Rc<dyn LivingObj>, type_: i32, value: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(11);
        pkg.write_byte(type_ as u8);
        pkg.write_int(living.living().blood());
        pkg.write_int(value);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2353 (internal)
    pub fn send_game_update_hide_state(&self, player: &Rc<dyn LivingObj>) {
        let id = player.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(35);
        pkg.write_bool(player.is_hide());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2364 (internal)
    pub fn send_game_update_no_hole_state(&self, player: &Rc<dyn LivingObj>) {
        let id = player.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(82);
        pkg.write_bool(player.is_no_hole());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2375 (internal)
    pub fn send_game_update_seal_state(&self, player: &Rc<dyn LivingObj>, type_: i32) {
        let mut pkg = Packet::new(91);
        pkg.param1 = player.phys().id();
        pkg.write_byte(41);
        pkg.write_byte(type_ as u8);
        pkg.write_bool(player.get_seal_state());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2385 (internal)
    pub fn send_game_update_shoot_count(&self, player: &Rc<Player>) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(46);
        pkg.write_byte(Player::shoot_count(player) as u8);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2396 (internal)
    pub fn send_game_update_wind(&self, wind: f32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(38);
        let val = cast::f32_to_i32(wind * 10.0);
        pkg.write_int(val);
        pkg.write_bool(val > 0);
        pkg.write_byte(self.get_vane(val, 1));
        pkg.write_byte(self.get_vane(val, 2));
        pkg.write_byte(self.get_vane(val, 3));
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2409 (internal)
    pub fn send_game_wind_pic(&self, wind_id: u8, windpic: &[u8]) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(241);
        pkg.write_byte(wind_id);
        pkg.write(windpic);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2418 (internal)
    pub fn send_is_last_mission(&self, is_last: bool) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(160);
        pkg.write_bool(is_last);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2426 (internal)
    pub fn send_living_beat(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, total_demage_amount: i32, action: &str, living_count: i32, attack_effect: i32) {
        let mut dander = 0;
        if let Some(p) = target.as_player() {
            dander = p.dander();
        }
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(58);
        pkg.write_string(or_empty(action));
        pkg.write_int(living_count);
        let mut i = 1;
        while i <= living_count {
            pkg.write_int(target.phys().id());
            pkg.write_int(total_demage_amount);
            pkg.write_int(target.living().blood());
            pkg.write_int(dander);
            pkg.write_int(attack_effect);
            i += 1;
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2450 (internal)
    pub fn send_living_fall(&self, living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, type_: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(56);
        pkg.write_int(to_x);
        pkg.write_int(to_y);
        pkg.write_int(speed);
        pkg.write_string(or_empty(action));
        pkg.write_int(type_);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2463 (internal)
    pub fn send_living_jump(&self, living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, type_: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(57);
        pkg.write_int(to_x);
        pkg.write_int(to_y);
        pkg.write_int(speed);
        pkg.write_string(or_empty(action));
        pkg.write_int(type_);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2478 (internal)
    pub fn method_26(&self, living_0: &Rc<dyn LivingObj>, int_3: i32, int_4: i32, int_5: i32, int_6: i32, string_0: &str, string_1: &str, int_7: i32) {
        let id = living_0.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(55);
        pkg.write_int(int_3);
        pkg.write_int(int_4);
        pkg.write_int(int_5);
        pkg.write_int(int_6);
        pkg.write_int(int_7);
        pkg.write_string(or_empty(string_0));
        pkg.write_string(or_empty(string_1));
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2493 (internal)
    pub fn send_living_move_to(&self, living: &Rc<dyn LivingObj>, from_x: i32, from_y: i32, to_x: i32, to_y: i32, action: &str, speed: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(55);
        pkg.write_int(from_x);
        pkg.write_int(from_y);
        pkg.write_int(to_x);
        pkg.write_int(to_y);
        pkg.write_int(speed);
        pkg.write_string(or_empty(action));
        pkg.write_string("");
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2510 (internal)
    pub fn send_living_move_to_s(&self, living: &Rc<dyn LivingObj>, from_x: i32, from_y: i32, to_x: i32, to_y: i32, action: &str, speed: i32, s_action: &str) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(55);
        pkg.write_int(from_x);
        pkg.write_int(from_y);
        pkg.write_int(to_x);
        pkg.write_int(to_y);
        pkg.write_int(speed);
        pkg.write_string(or_empty(action));
        pkg.write_string(or_empty(s_action));
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2527 (internal)
    pub fn send_living_play_movie(&self, living: &Rc<dyn LivingObj>, action: &str) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(60);
        pkg.write_string(action);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2538 (internal)
    pub fn send_living_say(&self, living: &Rc<dyn LivingObj>, msg: &str, type_: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(59);
        pkg.write_string(msg);
        pkg.write_int(type_);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2550 (internal)
    pub fn send_living_show_blood(&self, living: &Rc<dyn LivingObj>, is_show: i32) {
        let id = living.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.write_byte(80);
        pkg.write_int(id);
        pkg.write_int(is_show);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2559 (internal)
    pub fn send_living_show_blood_player(&self, player: &Rc<Player>, blood: i64, x: i32, y: i32) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.write_byte(39);
        pkg.write_int(id);
        pkg.write_long(blood);
        pkg.write_int(x);
        pkg.write_int(y);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2570 (internal)
    pub fn send_living_turn_rotation(&self, player: &Rc<Player>, rotation: i32, speed: i32, end_play: &str) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(85);
        pkg.write_int(rotation);
        pkg.write_int(speed);
        pkg.write_string(end_play);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2583
    pub fn living_change_angle(&self, living: &Rc<dyn LivingObj>, speed: i32, angle: i32, end_play: &str) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living.phys().id();
        pkg.write_byte(85);
        pkg.write_int(angle);
        pkg.write_int(speed);
        pkg.write_string(end_play);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2596 (internal)
    pub fn send_living_update_angry_state(&self, living: &Rc<dyn LivingObj>) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living.phys().id();
        pkg.write_byte(118);
        pkg.write_int(living.state());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2607 (internal)
    pub fn send_living_update_direction(&self, living: &Rc<dyn LivingObj>) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living.phys().id();
        pkg.write_byte(7);
        pkg.write_int(living.direction());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2618 (internal). `msg`/`msg1` may be null in C# (PVPGame passes null).
    pub fn send_message(&self, player: &Rc<dyn GamePlayer>, msg: Option<&str>, msg1: Option<&str>, type_: i32) {
        if let Some(msg) = msg {
            let mut pkg = Packet::new(3);
            pkg.write_int(type_);
            pkg.write_string(msg);
            player.send_tcp(&mut pkg);
        }
        if let Some(msg1) = msg1 {
            let mut in2 = Packet::new(3);
            in2.write_int(type_);
            in2.write_string(msg1);
            self.send_to_all_except(&mut in2, Some(player));
        }
    }
    /// C#: BaseGame.cs:2636 (internal)
    pub fn send_open_select_leader_window(&self, max_time: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(102);
        pkg.write_int(max_time);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2684 (internal)
    pub fn send_pet_skill_cd(&self, player: &Rc<dyn LivingObj>, skill_info_id: i32, cold_down: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(147);
        pkg.write_int(skill_info_id);
        pkg.write_int(cold_down);
        player.as_player().expect("null: player as Player").player_detail().send_tcp(&mut pkg);
    }
    /// C#: BaseGame.cs:2693 (internal)
    pub fn send_pet_use_kill(&self, player: &Rc<Player>, achiev_id: i32) {
        let cus = player.pet_effects().current_use_skill.get();
        self.send_pet_use_kill_type(player, cus, player.pet_effects().current_use_skill.get() != 0, achiev_id);
    }
    /// C#: BaseGame.cs:2698 (internal)
    pub fn send_pet_use_kill_type(&self, player: &Rc<Player>, skill_id: i32, is_use: bool, type_: i32) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(144);
        pkg.write_int(skill_id);
        pkg.write_bool(is_use);
        pkg.write_int(type_);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2709 (internal)
    pub fn send_self_turn(&self, living: &Rc<dyn LivingObj>) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(4);
        living.as_player().expect("null: living as Player").player_detail().send_tcp(&mut pkg);
    }
    /// Writes the `m_tempBox` positions (the `type == 2` block of the move packets).
    fn write_temp_box_positions(&self, pkg: &mut Packet) {
        let boxes = self.temp_box.borrow().clone();
        pkg.write_int(boxes.len() as i32);
        for b in boxes.iter() {
            pkg.write_int(b.x());
            pkg.write_int(b.y());
        }
    }
    /// C#: BaseGame.cs:2716 (internal)
    pub fn send_player_move_except(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool, send_except: bool) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(9);
        pkg.write_bool(false);
        pkg.write_byte(type_ as u8);
        pkg.write_int(x);
        pkg.write_int(y);
        pkg.write_byte(dir);
        pkg.write_bool(is_living);
        if type_ == 2 {
            self.write_temp_box_positions(&mut pkg);
        }
        if send_except {
            let gp = player.player_detail();
            self.send_to_all_except(&mut pkg, Some(&gp));
        } else {
            self.send_to_all(&mut pkg);
        }
    }
    /// C#: BaseGame.cs:2748 (internal)
    pub fn send_player_move6(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(9);
        pkg.write_bool(false);
        pkg.write_byte(type_ as u8);
        pkg.write_int(x);
        pkg.write_int(y);
        pkg.write_byte(dir);
        pkg.write_bool(is_living);
        if type_ == 2 {
            self.write_temp_box_positions(&mut pkg);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2771 (internal)
    pub fn send_player_move_action(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool, action: &str) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(9);
        pkg.write_byte(type_ as u8);
        pkg.write_int(x);
        pkg.write_int(y);
        pkg.write_byte(dir);
        pkg.write_bool(is_living);
        pkg.write_string(if !action.is_empty() { action } else { "move" });
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2787 (internal)
    pub fn send_player_move2(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(9);
        pkg.write_byte(type_ as u8);
        pkg.write_int(x);
        pkg.write_int(y);
        pkg.write_byte(dir);
        pkg.write_bool(is_living);
        if type_ == 2 {
            self.write_temp_box_positions(&mut pkg);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2811 (internal)
    pub fn send_player_move(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8) {
        let gp = player.player_detail();
        let mut pkg = Packet::with_client(91, gp.player_character().id.get());
        pkg.param1 = player.id();
        pkg.write_byte(9);
        pkg.write_bool(true);
        pkg.write_byte(type_ as u8);
        pkg.write_int(x);
        pkg.write_int(y);
        pkg.write_byte(dir);
        pkg.write_bool(player.is_living());
        if type_ == 2 {
            self.write_temp_box_positions(&mut pkg);
        }
        self.send_to_all_except(&mut pkg, Some(&gp));
    }
    /// C#: BaseGame.cs:2834 (internal)
    pub fn send_player_picture(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool) {
        let mut pkg = Packet::new(91);
        pkg.param1 = living.phys().id();
        pkg.write_byte(128);
        pkg.write_int(type_);
        pkg.write_bool(state);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2846 (internal)
    pub fn send_player_remove(&self, player: &Rc<Player>) {
        let gp = player.player_detail();
        let mut pkg = Packet::with_client(94, gp.player_character().id.get());
        pkg.write_byte(5);
        pkg.write_int(gp.zone_id());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2854 (internal)
    pub fn send_player_use_prop(&self, player: &Rc<Player>, type_: i32, place: i32, template_id: i32) {
        let l: Rc<dyn LivingObj> = player.clone();
        self.send_player_use_prop_p(&l, type_, place, template_id, player);
    }
    /// C#: BaseGame.cs:2859 (internal)
    pub fn send_player_use_prop_p(&self, player: &Rc<dyn LivingObj>, type_: i32, place: i32, template_id: i32, p: &Rc<Player>) {
        let id = player.phys().id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(32);
        pkg.write_byte(type_ as u8);
        pkg.write_int(place);
        pkg.write_int(template_id);
        pkg.write_int(p.id());
        pkg.write_bool(template_id == 10017);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2874 (internal)
    pub fn send_physical_obj_focus(&self, physics: &Rc<dyn PhysObj>, type_: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(62);
        pkg.write_int(type_);
        pkg.write_int(physics.x());
        pkg.write_int(physics.y());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2884 (internal)
    pub fn send_physical_obj_play_action(&self, obj: &Rc<dyn PhysicalObject>) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(66);
        pkg.write_int(obj.pobj().id());
        pkg.write_string(&obj.pobj().current_action());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2893 (internal)
    pub fn send_remove_living(&self, id: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(53);
        pkg.write_int(id);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2901 (internal)
    pub fn send_remove_physical_obj(&self, obj: &Rc<dyn PhysicalObject>) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(53);
        pkg.write_int(obj.pobj().id());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2909 (internal)
    pub fn send_skip_next(&self, player: &Rc<Player>) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(12);
        player.player_detail().send_tcp(&mut pkg);
    }
    /// C#: BaseGame.cs:2916 (internal)
    pub fn send_start_loading(&self, max_time: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(103);
        pkg.write_int(max_time);
        pkg.write_int(self.map().info().id);
        let files = self.loading_files.borrow().clone();
        pkg.write_int(files.len() as i32);
        for info2 in files.iter() {
            pkg.write_int(info2.type_);
            pkg.write_string(&info2.path);
            pkg.write_string(&info2.class_name);
        }
        if self.is_special_pve() {
            pkg.write_int(0);
        } else {
            let list = PetMgr::get_game_need_pet_skill();
            pkg.write_int(list.len() as i32);
            for info in list.iter() {
                pkg.write_string(&info.pic.to_string());
                pkg.write_string(&info.effect_pic);
            }
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2947 (internal)
    pub fn method_53(&self, _living_0: &Rc<dyn LivingObj>, string_0: &str) {
        let mut pkg = Packet::new(3);
        pkg.write_int(0);
        pkg.write_string(string_0);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2955
    pub fn send_sync_life_time(&self) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(131);
        pkg.write_int(self.life_time.get());
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2963 (internal)
    pub fn method_34(&self, living_0: &Rc<dyn LivingObj>, bh_v2sg_mkj_bp_un_k7_wc_h: &[i32]) {
        let mut pkg = Packet::with_client(91, living_0.phys().id());
        pkg.write_byte(136);
        pkg.write_int(bh_v2sg_mkj_bp_un_k7_wc_h.len() as i32);
        for val in bh_v2sg_mkj_bp_un_k7_wc_h.iter() {
            pkg.write_int(*val);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:2975 (virtual; calls the virtual `SendToAll(pkg, null)`)
    pub fn send_to_all(&self, pkg: &mut Packet) {
        self.send_to_all_except(pkg, None);
    }
    /// C#: BaseGame.cs:2980 (virtual)
    pub fn base_send_to_all_except(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        if pkg.param2 == 0 {
            pkg.param2 = self.life_time();
        }
        for pp in self.get_all_fight_players() {
            if pp.is_active() && gp_ne(&pp.player_detail(), except) {
                pp.player_detail().send_tcp(pkg);
            }
        }
    }
    /// C#: BaseGame.cs:2995 (virtual; calls the virtual `SendToTeam(pkg, team, null)`)
    pub fn send_to_team(&self, pkg: &mut Packet, team: i32) {
        self.send_to_team_except(pkg, team, None);
    }
    /// C#: BaseGame.cs:3000 (virtual)
    pub fn base_send_to_team_except(&self, pkg: &mut Packet, team: i32, except: Option<&Rc<dyn GamePlayer>>) {
        for player in self.get_all_fight_players() {
            if player.is_active() && gp_ne(&player.player_detail(), except) && player.team() == team {
                player.player_detail().send_tcp(pkg);
            }
        }
    }
    /// C#: BaseGame.cs:3011
    pub fn send_chat_to_team(&self, pkg: &mut Packet, p: &Rc<Player>) {
        if pkg.param2 == 0 {
            pkg.param2 = self.life_time();
        }
        let l: Rc<dyn LivingObj> = p.clone();
        for current in self.get_all_team_players(&l) {
            // C# quirk: `current.PlayerDetail != p` compares an IGamePlayer with a Player: always true.
            if current.is_active() {
                current.player_detail().send_tcp(pkg);
            }
        }
    }
    /// C#: BaseGame.cs:3026 (internal)
    pub fn send_use_deputy_weapon(&self, player: &Rc<Player>, res_count: i32) {
        let id = player.id();
        let mut pkg = Packet::with_client(91, id);
        pkg.param1 = id;
        pkg.write_byte(84);
        pkg.write_int(res_count);
        player.player_detail().send_tcp(&mut pkg);
    }
    /// C#: BaseGame.cs:3037
    pub fn set_map(&self, map_id: i32) -> bool {
        if self.game_state() != EGameState::Playing {
            if let Some(map) = MapMgr::clone_map(map_id) {
                *self.map.borrow_mut() = map;
                return true;
            }
        }
        false
    }
    /// C#: BaseGame.cs:3051
    pub fn set_wind(&self, wind: i32) {
        self.map().set_wind(wind as f32);
    }
    /// C#: BaseGame.cs:3067 (virtual)
    pub fn base_take_card(&self, _player: &Rc<Player>) -> bool {
        false
    }
    /// C#: BaseGame.cs:3072 (virtual)
    pub fn base_take_card_index(&self, _player: &Rc<Player>, _index: i32, _is_auto: bool) -> bool {
        false
    }
    /// C#: BaseGame.cs:3077
    pub fn find_bomb_player_x(&self, blow_area: i32) -> i32 {
        let mut temp_find: NetDict<i32, i32> = NetDict::new();
        let mut temp_find_tow: NetDict<i32, i32> = NetDict::new();
        let mut end_blow_x: Vec<i32> = Vec::new();
        let list_player = self.get_all_fight_players();
        let mut temp_check = 0;
        for player2 in list_player.iter() {
            if !player2.is_living() {
                continue;
            }
            for _i in 0..10 {
                let mut x;
                loop {
                    x = rnd::next_range(player2.x() - blow_area, player2.x() + blow_area);
                    if !temp_find.contains_key(&x) {
                        break;
                    }
                }
                temp_find.insert(x, 0);
            }
        }
        let keys: Vec<i32> = temp_find.keys().cloned().collect();
        for blow_x3 in keys {
            for player in list_player.iter() {
                if player.x() > blow_x3 - blow_area && player.x() < blow_x3 + blow_area {
                    if temp_find_tow.contains_key(&blow_x3) {
                        let v = temp_find_tow.get_mut(&blow_x3).unwrap();
                        *v += 1;
                    } else {
                        temp_find_tow.insert(blow_x3, 1);
                    }
                }
            }
        }
        for blow_x2 in temp_find_tow.values() {
            if *blow_x2 > temp_check {
                temp_check = *blow_x2;
            }
        }
        for (blow_x, v) in temp_find_tow.iter() {
            if *v == temp_check {
                end_blow_x.push(*blow_x);
            }
        }
        let ret = rnd::next_range(0, end_blow_x.len() as i32);
        end_blow_x[ret as usize]
    }
    /// C#: BaseGame.cs:3136
    pub fn timnguoichoigannhat(&self) -> Option<Rc<Player>> {
        let mut list = Vec::new();
        let mut list2: Vec<i32> = Vec::new();
        for player in self.player_values() {
            if player.is_living() {
                list2.push(player.x());
                list.push(player);
            }
        }
        let num = *list2.iter().max().expect("InvalidOperationException: Sequence contains no elements");
        for player2 in list {
            if player2.x() == num {
                return Some(player2);
            }
        }
        None
    }
    /// C#: BaseGame.cs:3159 (override)
    pub fn to_string_cs(&self) -> String {
        let current = match self.current_living() {
            None => String::new(),
            // object.ToString(): Player does not override it
            Some(c) => if c.as_player().is_some() { "Game.Logic.Phy.Object.Player".to_string() } else { "Game.Logic.Phy.Object.TurnedLiving".to_string() },
        };
        format!(
            "Id:{},player:{},state:{},current:{},turnIndex:{},actions:{}",
            self.id(),
            self.player_count(),
            game_state_name(self.game_state()),
            current,
            self.m_turn_index(),
            self.actions.borrow().len()
        )
    }
    /// C#: BaseGame.cs:3164
    pub fn is_special_pve(&self) -> bool {
        let room_type = self.room_type();
        if room_type != ERoomType::FightLab && room_type != ERoomType::Freshman && room_type != ERoomType::Match && room_type != ERoomType::Freedom {
            return false;
        }
        true
    }
    /// C#: BaseGame.cs:3174
    pub fn update(&self, tick: i64) {
        if self.pass_tick.get() >= tick {
            return;
        }
        self.life_time.set(self.life_time.get() + 1);
        if self.game_state() == EGameState::Stopped {
            return;
        }
        let temp: Vec<Rc<dyn IAction>> = std::mem::take(&mut *self.actions.borrow_mut());
        self.current_action_count.set(temp.len() as i32);
        if !temp.is_empty() {
            let me = self.me();
            let mut left: Vec<Rc<dyn IAction>> = Vec::new();
            for action in temp.iter() {
                // try { ... } catch (Exception ex) { log.Error("Map update error:", ex); }
                let _ = try_catch(|| {
                    action.execute(&me, tick);
                    if !action.is_finished(tick) {
                        left.push(action.clone());
                    }
                });
            }
            self.add_action_list(&left);
        } else if self.wait_timer.get() < tick {
            self.check_state(0);
        }
    }
    /// C#: BaseGame.cs:3218
    pub fn update_wind(&self, wind: f32, send_to_client: bool) {
        let map = self.map();
        if !self.confine_wind.get() && map.wind() != wind {
            map.set_wind(wind);
            if send_to_client {
                self.send_game_update_wind(wind);
            }
        }
    }
    /// C#: BaseGame.cs:3230
    pub fn vane_loading(&self) {
        let list_winds = WindMgr::get_wind();
        for info in list_winds.iter() {
            self.send_game_wind_pic(info.wind_id as u8, &info.wind_pic);
        }
    }
    /// C#: BaseGame.cs:3239
    pub fn wait_time(&self, delay: i32) {
        self.wait_timer.set(std::cmp::max(self.wait_timer.get(), clock::ticks() + delay as i64));
        self.long_1.set(self.wait_timer.get());
    }
    /// C#: BaseGame.cs:3245 (internal)
    pub fn send_living_walk_to(&self, _m_living: &Rc<dyn LivingObj>, _p1: i32, _p2: i32, _p3: i32, _p4: i32, _m_action: &str, _m_speed: i32) {
        panic!("NotImplementedException: The method or operation is not implemented.");
    }
    /// C#: BaseGame.cs:3275
    pub fn find_range_players(&self, min_x: i32, max_x: i32) -> Vec<Rc<Player>> {
        self.player_values().into_iter().filter(|p| p.is_living() && p.x() >= min_x && p.x() <= max_x).collect()
    }
    /// C#: BaseGame.cs:3291
    pub fn list_players_name(&self) -> String {
        let mut name_arr: Vec<String> = Vec::new();
        for player in self.get_all_living_players() {
            name_arr.push(player.player_detail().player_character().nick_name.borrow().clone());
        }
        name_arr.join(",")
    }
    /// C#: BaseGame.cs:3302
    pub fn find_player_with_id(&self, id: i32) -> Option<Rc<Player>> {
        if self.players.borrow().len() > 0 {
            for player in self.player_values() {
                if player.is_living() && player.id() == id {
                    return Some(player);
                }
            }
        }
        None
    }
    /// C#: BaseGame.cs:3320
    pub fn send_open_popup_question_frame(&self, id: i32, has_answ: i32, need_answ: i32, total_question: i32, time_limit: i32, title: &str, question: &str, aw1: &str, aw2: &str, aw3: &str) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(24);
        pkg.write_bool(true);
        pkg.write_int(id);
        pkg.write_int(has_answ);
        pkg.write_int(need_answ);
        pkg.write_int(total_question);
        pkg.write_int(time_limit);
        pkg.write_string(title);
        pkg.write_string(question);
        pkg.write_string(aw1);
        pkg.write_string(aw2);
        pkg.write_string(aw3);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:3338
    pub fn send_close_popup_question_frame(&self) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(24);
        pkg.write_bool(false);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:3346
    pub fn get_all_living_player_on_range(&self, min_x: i32, max_x: i32) -> Vec<Rc<Player>> {
        let mut list = Vec::new();
        for p in self.get_all_living_players() {
            if p.x() >= min_x && p.x() <= max_x {
                list.push(p);
            }
        }
        list
    }
    /// C#: BaseGame.cs:3359
    pub fn show_blood_item(&self, id: i32) {
        let mut pkg = Packet::new(91);
        pkg.write_byte(73);
        pkg.write_int(id);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:3409 (internal)
    pub fn send_mark_me_hide_info(&self, player: &Rc<Player>, target_id: i32, is_mark: bool) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.param1 = player.id();
        pkg.write_byte(153); // (byte)eTankCmdType.MARK_ME_HIDE_INFO
        pkg.write_int(target_id);
        pkg.write_bool(is_mark);
        if player.id() == target_id {
            self.send_to_all(&mut pkg);
        } else {
            player.player_detail().send_tcp(&mut pkg);
        }
    }
    /// C#: BaseGame.cs:3426
    pub fn find_random_enemy(&self, living: &Rc<dyn LivingObj>) -> Option<Rc<Player>> {
        let team = living.living().team();
        let list: Vec<Rc<Player>> = self.player_values().into_iter().filter(|p| p.is_living() && p.team() != team).collect();
        let mut player = None;
        let next = rnd::next_range(0, list.len() as i32);
        if !list.is_empty() {
            player = Some(list[next as usize].clone());
        }
        player
    }
    /// C#: BaseGame.cs:3446
    pub fn get_delay_distance(&self, x1: i32, x2: i32, speed: i32) -> i32 {
        let dis = (x1 - x2).wrapping_abs();
        if dis < 0 {
            panic!("OverflowException: Negating the minimum value of a twos complement number is invalid.");
        }
        ((1000 / speed) * dis) / 22
    }
}

/// `int.Parse(s)` (throws on bad input: a panic here).
fn parse_int(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or_else(|_| panic!("FormatException: '{}' is not a valid int", s))
}

// PVE helpers (C#: BaseGame.cs). SendPetBuff (C#: BaseGame.cs:2644/2649/2654) is pet scope.
impl BaseGame {
    /// C#: BaseGame.cs:771
    pub fn find_all_boss(&self) -> Vec<Rc<SimpleBoss>> {
        self.livings.borrow().iter().filter_map(|l| l.as_simple_boss()).collect()
    }
    /// C#: BaseGame.cs:783
    pub fn find_all_boss_by_id(&self, id: i32) -> Vec<Rc<SimpleBoss>> {
        self.livings.borrow().iter().filter_map(|l| l.as_simple_boss()).filter(|b| b.npc_info().id == id).collect()
    }
    /// C#: BaseGame.cs:796
    pub fn find_all_boss_turned(&self) -> Vec<Rc<SimpleBoss>> {
        self.turn_queue().iter().filter_map(|l| l.as_simple_boss()).collect()
    }
    /// C#: BaseGame.cs:809
    pub fn find_all_boss_turned_living(&self) -> Vec<Rc<SimpleBoss>> {
        self.turn_queue().iter().filter(|l| l.phys().is_living()).filter_map(|l| l.as_simple_boss()).collect()
    }
    /// C#: BaseGame.cs:822. C# bug: reads `living.NpcInfo`, the base Living field that a SimpleNpc
    /// never sets (always null): NullReferenceException as soon as m_livings holds a SimpleNpc.
    pub fn find_all_npc_with_id(&self, id: i32) -> Vec<Rc<SimpleNpc>> {
        let mut list = Vec::new();
        let livings = self.livings.borrow().clone();
        for living in livings {
            if let Some(n) = living.as_simple_npc() {
                let info = living.living().npc_info().unwrap_or_else(|| panic!("NullReferenceException: Living.NpcInfo"));
                if info.id == id {
                    list.push(n);
                }
            }
        }
        list
    }
    /// C#: BaseGame.cs:835
    pub fn find_all_npc(&self) -> Vec<Rc<SimpleNpc>> {
        self.livings.borrow().iter().filter_map(|l| l.as_simple_npc()).collect()
    }
    /// C#: BaseGame.cs:848
    pub fn find_all_npc_living(&self) -> Vec<Rc<SimpleNpc>> {
        self.livings.borrow().iter().filter(|l| l.phys().is_living()).filter_map(|l| l.as_simple_npc()).collect()
    }
    /// C#: BaseGame.cs:860. None = C# null (nothing matched); otherwise the first match only.
    pub fn find_all_npc_with_xand_y(&self, x: i32, y: i32) -> Option<Vec<Rc<SimpleNpc>>> {
        for npc in self.livings.borrow().iter() {
            if let Some(n) = npc.as_simple_npc() {
                if npc.phys().is_living() && npc.x() == x && npc.y() == y {
                    return Some(vec![n]);
                }
            }
        }
        None
    }
    /// C#: BaseGame.cs:874
    pub fn find_all_turn_boss(&self) -> Vec<Rc<SimpleBoss>> {
        self.find_all_boss()
    }
    /// C#: BaseGame.cs:978
    pub fn find_living_turn_boss_with_id(&self, id: i32) -> Vec<Rc<SimpleBoss>> {
        self.turn_queue()
            .iter()
            .filter(|l| l.phys().is_living())
            .filter_map(|l| l.as_simple_boss())
            .filter(|b| b.npc_info().id == id)
            .collect()
    }
    /// C#: BaseGame.cs:1029. `foreach (SimpleNpc p in m_livings / m_decklivings)` casts every
    /// element: InvalidCastException on the first living that is not a SimpleNpc.
    pub fn find_nearest_adverse_npc(&self, x: i32, y: i32, camp: i32) -> Option<Rc<SimpleNpc>> {
        let mut min = f64::MAX;
        let mut npc: Option<Rc<SimpleNpc>> = None;
        let livings = self.livings.borrow().clone();
        let decklivings = self.decklivings.borrow().clone();
        for list in [livings, decklivings] {
            for l in list {
                let p = l.as_simple_npc().unwrap_or_else(|| panic!("InvalidCastException: element is not a SimpleNpc"));
                if p.is_living() && p.npc_info().camp != camp {
                    let dis = p.distance(x, y);
                    if dis < min {
                        min = dis;
                        npc = Some(p);
                    }
                }
            }
        }
        npc
    }
    /// C#: BaseGame.cs:2013 (internal) `method_10(Living, PetSkillElementInfo, bool)`
    pub fn method_10_pet(&self, living_0: &Rc<dyn LivingObj>, pet_skill_element_info_0: &PetSkillElementInfo, bool_1: bool) {
        self.method_12_pet(living_0, pet_skill_element_info_0, bool_1, 3, None);
    }
    /// C#: BaseGame.cs:2018 (internal)
    pub fn method_11_pet(&self, living_0: &Rc<dyn LivingObj>, pet_skill_element_info_0: &PetSkillElementInfo, bool_1: bool, int_4: i32) {
        self.method_12_pet(living_0, pet_skill_element_info_0, bool_1, int_4, None);
    }
    /// C#: BaseGame.cs:2023 (internal). The decompiled body builds the packet and never sends it.
    pub fn method_12_pet(
        &self,
        living_0: &Rc<dyn LivingObj>,
        pet_skill_element_info_0: &PetSkillElementInfo,
        _bool_1: bool,
        _int_4: i32,
        _igame_player_0: Option<&Rc<dyn GamePlayer>>,
    ) {
        let mut pkg = Packet::with_client(91, living_0.phys().id());
        pkg.param1 = living_0.phys().id();
        pkg.write_byte(145);
        pkg.write_int(pet_skill_element_info_0.id);
        pkg.write_string(&pet_skill_element_info_0.name);
        pkg.write_string(&pet_skill_element_info_0.description);
        pkg.write_string(&pet_skill_element_info_0.pic.to_string());
        pkg.write_string(&pet_skill_element_info_0.effect_pic);
    }
    /// C#: BaseGame.cs:2167 (internal). `ActionMapping[currentAction]` throws KeyNotFoundException.
    pub fn send_game_action_mapping(&self, player: &Rc<dyn LivingObj>, ball: &Rc<Ball>) {
        let current_action = ball.current_action();
        let mut pkg = Packet::with_client(91, player.phys().id());
        pkg.write_byte(223);
        pkg.write_int(ball.id());
        pkg.write_string(&current_action);
        let mapped = ball
            .action_mapping
            .borrow()
            .get(&current_action)
            .cloned()
            .unwrap_or_else(|| panic!("KeyNotFoundException: ActionMapping[{}]", current_action));
        pkg.write_string(&mapped);
        self.send_to_all(&mut pkg);
    }
    /// C#: BaseGame.cs:3056 (never called)
    pub fn shuffer<T>(&self, array: &mut [T]) {
        let mut i = array.len() as i32;
        while i > 1 {
            let index = rnd::next_max(i) as usize;
            array.swap(index, (i - 1) as usize);
            i -= 1;
        }
    }
    /// C#: BaseGame.cs:3250 (PVEGame hides it with `new`: see `pve_get_npc_living_with_id`)
    pub fn get_npc_living_with_id(&self, id: i32) -> Vec<Rc<SimpleNpc>> {
        let mut list = Vec::new();
        for living in self.livings.borrow().iter() {
            if let Some(n) = living.as_simple_npc() {
                if living.phys().is_living() && n.npc_info().id == id {
                    list.push(n);
                }
            }
        }
        list
    }
    /// C#: BaseGame.cs:3263
    pub fn find_single_simple_boss_id(&self, id: i32) -> Option<Rc<SimpleBoss>> {
        self.turn_queue().iter().filter_map(|l| l.as_simple_boss()).find(|b| b.npc_info().id == id)
    }
    /// C#: BaseGame.cs:3367. The last match wins.
    pub fn find_boss_with_id(&self, id: i32) -> Option<Rc<SimpleBoss>> {
        let mut simple_bosses = None;
        for list0 in self.turn_queue() {
            if let Some(b) = list0.as_simple_boss() {
                if list0.phys().is_living() && b.npc_info().id == id {
                    simple_bosses = Some(b);
                }
            }
        }
        simple_bosses
    }
    /// C#: BaseGame.cs:3380. `foreach (SimpleNpc mLiving in m_livings)`: InvalidCastException on the
    /// first living that is not a SimpleNpc. The last match wins.
    pub fn find_healthy_helper(&self) -> Option<Rc<SimpleNpc>> {
        let mut simple_npc = None;
        for m_living in self.cast_livings_to_simple_npc() {
            let config = m_living.living().config();
            if config.is_helper.get() && !config.can_heal.get() {
                simple_npc = Some(m_living);
            }
        }
        simple_npc
    }
    /// C#: BaseGame.cs:3393 (internal)
    pub fn send_show_pic_skil(&self, living_0: &Rc<dyn LivingObj>, pet_skill_element_info_0: &PetSkillElementInfo, bool_0: bool) {
        let mut pkg = Packet::with_client(91, living_0.phys().id());
        pkg.param1 = living_0.phys().id();
        pkg.write_byte(145);
        pkg.write_int(pet_skill_element_info_0.id);
        pkg.write_string("");
        pkg.write_string("");
        pkg.write_string(&pet_skill_element_info_0.pic.to_string());
        pkg.write_string(&pet_skill_element_info_0.effect_pic);
        pkg.write_bool(bool_0);
        self.send_to_all(&mut pkg);
    }
}
