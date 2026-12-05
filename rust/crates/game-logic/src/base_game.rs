//! C#: Game.Logic/BaseGame.cs (class BaseGame : AbstractGame) -- skeleton (phase 2); see DESIGN.md.

use crate::prelude::*;

/// C#: BaseGame.cs:16 + AbstractGame.cs:7 + PVPGame.cs:18 (+ Fighting.Server BattleGame). The one game
/// object of a battle, shared as `Rc<BaseGame>`. Fighting only builds `BattleGame : PVPGame`, so the PVPGame
/// fields are always present (`pvp`), and `battle` holds BattleGame's two ProxyRooms when built by
/// [`crate::battle_game::new_battle_game`]. `game is PVPGame` is always true, `game is PVEGame` always false.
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
    // C#: BaseGame.cs:56 m_loadingFiles: PVE only (LoadingFileInfo), not ported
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
    // C#: BaseGame.cs:74 m_tempBall: PVE only (Ball), not ported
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
    // ---- BattleGame (Fighting.Server/Games/BattleGame.cs)
    pub battle: RefCell<Option<BattleRooms>>,
}

impl BaseGame {
    /// `this` (strong).
    pub fn me(&self) -> Rc<BaseGame> {
        self.me.upgrade().expect("BaseGame dropped")
    }

    /// C# `game is PVPGame`: always true in Fighting.
    pub fn is_pvp_game(&self) -> bool {
        true
    }

    /// C# `game is PVEGame`: always false in Fighting (PVE only).
    pub fn is_pve_game(&self) -> bool {
        false
    }

    /// C#: AbstractGame.cs:55 + BaseGame.cs:232 constructors (fields only; `m_random` is the shared
    /// stream, so nothing is drawn). The PVPGame constructor body then runs in [`BaseGame::new_pvp`].
    pub fn new_base(id: i32, room_id: i32, map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Rc<BaseGame> {
        todo!("C#: AbstractGame.cs:55 then BaseGame.cs:232 (field initialisation)")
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
        todo!("C#: BaseGame.cs:149")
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
        todo!("C#: BaseGame.cs:179")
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
        todo!("C#: BaseGame.cs:208")
    }
    /// C#: BaseGame.cs:208 property `TurnIndex` (set)
    pub fn set_turn_index(&self, value: i32) {
        todo!("C#: BaseGame.cs:208")
    }
    /// C#: BaseGame.cs:220 property `TurnQueue`
    pub fn turn_queue(&self) -> Vec<Rc<dyn TurnedLivingObj>> { self.turn_queue.borrow().clone() }
    /// C#: BaseGame.cs:222 property `Wind` (get)
    pub fn wind(&self) -> f32 {
        todo!("C#: BaseGame.cs:222")
    }
    /// C#: BaseGame.cs:284
    pub fn get_same_team_player(&self, player: &Rc<Player>) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:284")
    }
    /// C#: BaseGame.cs:297
    pub fn couple_fight(&self, player: &Rc<Player>) -> bool {
        todo!("C#: BaseGame.cs:297")
    }
    /// C#: BaseGame.cs:310
    pub fn add_action(&self, action: &Rc<dyn IAction>) {
        todo!("C#: BaseGame.cs:310")
    }
    /// C#: BaseGame.cs:318
    pub fn add_action_list(&self, actions: &[Rc<dyn Any>]) {
        todo!("C#: BaseGame.cs:318")
    }
    /// C#: BaseGame.cs:326 (virtual)
    pub fn add_living(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:326")
    }
    /// C#: BaseGame.cs:346 (virtual)
    pub fn add_ghost_box_obj(&self, phy: &Rc<dyn PhysicalObject>) {
        todo!("C#: BaseGame.cs:346")
    }
    /// C#: BaseGame.cs:352
    pub fn add_loading_file(&self, type_: i32, file: &str, class_name: &str) {
        todo!("C#: BaseGame.cs:352")
    }
    /// C#: BaseGame.cs:360 (virtual)
    pub fn add_normal_boss(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:360")
    }
    /// C#: BaseGame.cs:370 (protected)
    pub fn add_player_fp(&self, gp: &Rc<dyn GamePlayer>, fp: &Rc<Player>) {
        todo!("C#: BaseGame.cs:370")
    }
    /// C#: BaseGame.cs:382 (virtual)
    pub fn add_physical_obj(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        todo!("C#: BaseGame.cs:382")
    }
    /// C#: BaseGame.cs:392 (virtual)
    pub fn add_physical_tip(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        todo!("C#: BaseGame.cs:392")
    }
    /// C#: BaseGame.cs:402
    pub fn add_temp_point(&self, x: i32, y: i32) {
        todo!("C#: BaseGame.cs:402")
    }
    /// C#: BaseGame.cs:407
    pub fn after_use_item(&self, item: &Rc<ItemInfo>) {
        todo!("C#: BaseGame.cs:407")
    }
    /// C#: BaseGame.cs:411 (internal)
    pub fn capnhattrangthai(&self, player: &Rc<dyn LivingObj>, loai1: &str, loai2: &str) {
        todo!("C#: BaseGame.cs:411")
    }
    /// C#: BaseGame.cs:420
    pub fn clear_all_child(&self) {
        todo!("C#: BaseGame.cs:420")
    }
    /// C#: BaseGame.cs:438
    pub fn clear_all_child_by_id(&self, id: i32) {
        todo!("C#: BaseGame.cs:438")
    }
    /// C#: BaseGame.cs:456
    pub fn clear_all_child_by_i_ds(&self, id: &[i32]) {
        todo!("C#: BaseGame.cs:456")
    }
    /// C#: BaseGame.cs:476
    pub fn find_turned_living_gem(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        todo!("C#: BaseGame.cs:476")
    }
    /// C#: BaseGame.cs:491
    pub fn find_next_turned_living(&self) -> Option<Rc<dyn TurnedLivingObj>> {
        todo!("C#: BaseGame.cs:491")
    }
    /// C#: BaseGame.cs:515
    pub fn clear_all_npc(&self) {
        todo!("C#: BaseGame.cs:515")
    }
    /// C#: BaseGame.cs:540
    pub fn clear_ball(&self) {
        todo!("C#: BaseGame.cs:540")
    }
    /// C#: BaseGame.cs:554
    pub fn clear_died_physicals(&self) {
        todo!("C#: BaseGame.cs:554")
    }
    /// C#: BaseGame.cs:590
    pub fn clear_loading_files(&self) {
        todo!("C#: BaseGame.cs:590")
    }
    /// C#: BaseGame.cs:595
    pub fn clear_wait_timer(&self) {
        todo!("C#: BaseGame.cs:595")
    }
    /// C#: BaseGame.cs:605
    pub fn add_box(&self, item: &Rc<ItemInfo>, pos: Point, send_to_client: bool) -> Option<Rc<GameBox>> {
        todo!("C#: BaseGame.cs:605")
    }
    /// C#: BaseGame.cs:613
    pub fn add_box_obj(&self, box_: &Rc<GameBox>, send_to_client: bool) -> Option<Rc<GameBox>> {
        todo!("C#: BaseGame.cs:613")
    }
    /// C#: BaseGame.cs:620
    pub fn add_temp_ghost_point(&self, x: i32, y: i32) {
        todo!("C#: BaseGame.cs:620")
    }
    /// C#: BaseGame.cs:625
    pub fn add_ghost_box(&self, pos: Point, type_: i32) -> Option<Rc<GameBox>> {
        todo!("C#: BaseGame.cs:625")
    }
    /// C#: BaseGame.cs:632
    pub fn add_ghost_box_obj1(&self, box_: &Rc<GameBox>) -> Option<Rc<GameBox>> {
        todo!("C#: BaseGame.cs:632")
    }
    /// C#: BaseGame.cs:639
    pub fn check_ghost_box(&self) -> i32 {
        todo!("C#: BaseGame.cs:639")
    }
    /// C#: BaseGame.cs:652
    pub fn check_box(&self) {
        todo!("C#: BaseGame.cs:652")
    }
    /// C#: BaseGame.cs:669
    pub fn draw_circle_points(&self, points: i32, dis: i32, radius: f64, center: Point) -> Vec<Point> {
        todo!("C#: BaseGame.cs:669")
    }
    /// C#: BaseGame.cs:685
    pub fn create_ghost_points(&self) {
        todo!("C#: BaseGame.cs:685")
    }
    /// C#: BaseGame.cs:692
    pub fn create_box(&self) -> Vec<Rc<GameBox>> {
        todo!("C#: BaseGame.cs:692")
    }
    /// C#: BaseGame.cs:766 (virtual)
    pub fn base_check_state(&self, delay: i32) {
        todo!("C#: BaseGame.cs:766")
    }
    /// C#: BaseGame.cs:887 (internal)
    pub fn send_chat(&self, player: &Rc<dyn GamePlayer>, msg: &str) {
        todo!("C#: BaseGame.cs:887")
    }
    /// C#: BaseGame.cs:901
    pub fn find_all_turn_boss_living(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:901")
    }
    /// C#: BaseGame.cs:914
    pub fn find_far_player(&self, x: i32, y: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:914")
    }
    /// C#: BaseGame.cs:936
    pub fn gain_couple_gp(&self, player: &Rc<Player>, gp: i32) -> i32 {
        todo!("C#: BaseGame.cs:936")
    }
    /// C#: BaseGame.cs:949
    pub fn findlivingby_dir(&self, npc: &Rc<dyn LivingObj>) -> i32 {
        todo!("C#: BaseGame.cs:949")
    }
    /// C#: BaseGame.cs:991
    pub fn find_nearest_helper(&self, x: i32, y: i32) -> Option<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:991")
    }
    /// C#: BaseGame.cs:1010
    pub fn find_nearest_player(&self, x: i32, y: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1010")
    }
    /// C#: BaseGame.cs:1060
    pub fn find_all_turn_living(&self) -> Vec<Rc<dyn TurnedLivingObj>> {
        todo!("C#: BaseGame.cs:1060")
    }
    /// C#: BaseGame.cs:1073
    pub fn find_player(&self, id: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1073")
    }
    /// C#: BaseGame.cs:1085
    pub fn find_physical_obj_by_name(&self, name: &str) -> Vec<Rc<dyn PhysicalObject>> {
        todo!("C#: BaseGame.cs:1085")
    }
    /// C#: BaseGame.cs:1098
    pub fn find_random_living(&self) -> Option<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1098")
    }
    /// C#: BaseGame.cs:1117
    pub fn find_random_player(&self) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1117")
    }
    /// C#: BaseGame.cs:1138
    pub fn find_random_player_max(&self, max: i32) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1138")
    }
    /// C#: BaseGame.cs:1165
    pub fn find_random_player_not_lock(&self) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1165")
    }
    /// C#: BaseGame.cs:1183
    pub fn get_all_enemy_players(&self, living: &Rc<dyn LivingObj>) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1183")
    }
    /// C#: BaseGame.cs:1199
    pub fn get_all_fight_players(&self) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1199")
    }
    /// C#: BaseGame.cs:1209
    pub fn get_all_fighting_players(&self) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1209")
    }
    /// C#: BaseGame.cs:1225
    pub fn get_all_living_players(&self) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1225")
    }
    /// C#: BaseGame.cs:1241
    pub fn get_all_living_players_by_properties(&self, prop: i32) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1241")
    }
    /// C#: BaseGame.cs:1257
    pub fn get_all_players(&self) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1257")
    }
    /// C#: BaseGame.cs:1262
    pub fn get_all_team_players(&self, living: &Rc<dyn LivingObj>) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:1262")
    }
    /// C#: BaseGame.cs:1278
    pub fn get_boss_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1278")
    }
    /// C#: BaseGame.cs:1291
    pub fn find_appoint_de_gree_npc(&self, degree: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1291")
    }
    /// C#: BaseGame.cs:1318
    pub fn get_died_boss_count(&self) -> i32 {
        todo!("C#: BaseGame.cs:1318")
    }
    /// C#: BaseGame.cs:1332
    pub fn get_died_count(&self) -> i32 {
        todo!("C#: BaseGame.cs:1332")
    }
    /// C#: BaseGame.cs:1337
    pub fn get_died_npc_count(&self) -> i32 {
        todo!("C#: BaseGame.cs:1337")
    }
    /// C#: BaseGame.cs:1351
    pub fn get_died_player_count(&self) -> i32 {
        todo!("C#: BaseGame.cs:1351")
    }
    /// C#: BaseGame.cs:1364
    pub fn get_fight_football_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1364")
    }
    /// C#: BaseGame.cs:1377
    pub fn get_frost_player_radom(&self) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1377")
    }
    /// C#: BaseGame.cs:1396
    pub fn get_high_delay_turn(&self) -> i32 {
        todo!("C#: BaseGame.cs:1396")
    }
    /// C#: BaseGame.cs:1410
    pub fn get_lived_livings(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1410")
    }
    /// C#: BaseGame.cs:1423
    pub fn get_lived_livings_had_turn(&self) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1423")
    }
    /// C#: BaseGame.cs:1436
    pub fn get_lived_npcs(&self, npc_id: i32) -> Vec<Rc<dyn LivingObj>> {
        todo!("C#: BaseGame.cs:1436")
    }
    /// C#: BaseGame.cs:1449
    pub fn get_low_delay_turn(&self) -> i32 {
        todo!("C#: BaseGame.cs:1449")
    }
    /// C#: BaseGame.cs:1463
    pub fn get_next_wind(&self) -> f32 {
        todo!("C#: BaseGame.cs:1463")
    }
    /// C#: BaseGame.cs:1490
    pub fn get_no_hole_player_random(&self) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1490")
    }
    /// C#: BaseGame.cs:1509
    pub fn get_player(&self, gp: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1509")
    }
    /// C#: BaseGame.cs:1525
    pub fn get_player_by_index(&self, index: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1525")
    }
    /// C#: BaseGame.cs:1530
    pub fn get_player_count(&self) -> i32 {
        todo!("C#: BaseGame.cs:1530")
    }
    /// C#: BaseGame.cs:1535
    pub fn get_player_point(&self, team: i32) -> Point {
        todo!("C#: BaseGame.cs:1535")
    }
    /// C#: BaseGame.cs:1541 (protected)
    pub fn get_player_point_map(&self, map_pos: &MapPoint, team: i32) -> Point {
        todo!("C#: BaseGame.cs:1541")
    }
    /// C#: BaseGame.cs:1550
    pub fn get_same_team(&self) -> bool {
        todo!("C#: BaseGame.cs:1550")
    }
    /// C#: BaseGame.cs:1566
    pub fn get_turn_time(&self) -> i32 {
        todo!("C#: BaseGame.cs:1566")
    }
    /// C#: BaseGame.cs:1580
    pub fn get_turn_wait_time_next(&self, is_next_turn: bool) -> i32 {
        todo!("C#: BaseGame.cs:1580")
    }
    /// C#: BaseGame.cs:1594
    pub fn get_turn_wait_time(&self) -> i32 {
        todo!("C#: BaseGame.cs:1594")
    }
    /// C#: BaseGame.cs:1599
    pub fn get_vane(&self, wind: i32, param: i32) -> u8 {
        todo!("C#: BaseGame.cs:1599")
    }
    /// C#: BaseGame.cs:1610
    pub fn get_wait_timer(&self) -> i64 {
        todo!("C#: BaseGame.cs:1610")
    }
    /// C#: BaseGame.cs:1615
    pub fn get_wait_timer_left(&self) -> i32 {
        todo!("C#: BaseGame.cs:1615")
    }
    /// C#: BaseGame.cs:1629
    pub fn is_all_complete(&self) -> bool {
        todo!("C#: BaseGame.cs:1629")
    }
    /// C#: BaseGame.cs:1641 (internal)
    pub fn is_trainer(&self) -> bool {
        todo!("C#: BaseGame.cs:1641")
    }
    /// C#: BaseGame.cs:1646 (internal)
    pub fn method_10(&self, int_3: i32, int_4: i32, int_5: i32) {
        todo!("C#: BaseGame.cs:1646")
    }
    /// C#: BaseGame.cs:1656 (internal)
    pub fn method_18(&self, living_0: &Rc<dyn LivingObj>, int_4: i32, int_5: i32, int_6: i32, int_7: i32, string_0: &str, string_1: &str, int_8: i32) {
        todo!("C#: BaseGame.cs:1656")
    }
    /// C#: BaseGame.cs:1673 (internal)
    pub fn method_24(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:1673")
    }
    /// C#: BaseGame.cs:1685 (internal)
    pub fn send_living_action_mapping(&self, id: i32, source: &str, value: &str) {
        todo!("C#: BaseGame.cs:1685")
    }
    /// C#: BaseGame.cs:1696 (internal)
    pub fn method_30(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:1696")
    }
    /// C#: BaseGame.cs:1707 (internal)
    pub fn method_39(&self, player_0: &Rc<Player>, int_4: i32, int_5: i32, int_6: i32) {
        todo!("C#: BaseGame.cs:1707")
    }
    /// C#: BaseGame.cs:1722 (internal)
    pub fn send_lock_focus(&self, is_lock: bool) {
        todo!("C#: BaseGame.cs:1722")
    }
    /// C#: BaseGame.cs:1730 (internal)
    pub fn method_47(&self, living_0: &Rc<dyn LivingObj>, int_4: i32, bool_0: bool) {
        todo!("C#: BaseGame.cs:1730")
    }
    /// C#: BaseGame.cs:1742 (internal)
    pub fn method_59(&self, living_0: &Rc<dyn LivingObj>, int_3: i32, bool_1: bool) {
        todo!("C#: BaseGame.cs:1742")
    }
    /// C#: BaseGame.cs:1752 (internal)
    pub fn update_player_buff(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool, count: i32) {
        todo!("C#: BaseGame.cs:1752")
    }
    /// C#: BaseGame.cs:1763 (internal)
    pub fn send_living_bolt_move(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:1763")
    }
    /// C#: BaseGame.cs:1773 (virtual)
    pub fn minus_delays(&self, lowest_delay: i32) {
        todo!("C#: BaseGame.cs:1773")
    }
    /// C#: BaseGame.cs:1781 (protected)
    pub fn on_begin_new_turn(&self) {
        todo!("C#: BaseGame.cs:1781")
    }
    /// C#: BaseGame.cs:1789
    pub fn on_game_npc_die(&self, id: i32) {
        todo!("C#: BaseGame.cs:1789")
    }
    /// C#: BaseGame.cs:1797
    pub fn on_game_over_log(&self, _room_id: i32, _room_type: ERoomType, _fight_type: EGameType, _change_team: i32, _play_begin: NaiveDateTime, _play_end: NaiveDateTime, _user_count: i32, _map_id: i32, _team_a: &str, _team_b: &str, _play_result: &str, _win_team: i32, boss_war: &str) {
        todo!("C#: BaseGame.cs:1797")
    }
    /// C#: BaseGame.cs:1805 (protected)
    pub fn on_game_overred(&self) {
        todo!("C#: BaseGame.cs:1805")
    }
    /// C#: BaseGame.cs:1813 (override)
    pub fn pause(&self, time: i32) {
        todo!("C#: BaseGame.cs:1813")
    }
    /// C#: BaseGame.cs:1818 (internal)
    pub fn ped_suik_aov(&self, living_0: &Rc<dyn LivingObj>, int_4: i32) {
        todo!("C#: BaseGame.cs:1818")
    }
    /// C#: BaseGame.cs:1830 (override)
    pub fn process_data(&self, packet: &mut Packet) {
        todo!("C#: BaseGame.cs:1830")
    }
    /// C#: BaseGame.cs:1839
    pub fn find_player_with_user_id(&self, userid: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1839")
    }
    /// C#: BaseGame.cs:1857
    pub fn remove_livings(&self, id: i32) {
        todo!("C#: BaseGame.cs:1857")
    }
    /// C#: BaseGame.cs:1862
    pub fn remove_living(&self, id: i32) {
        todo!("C#: BaseGame.cs:1862")
    }
    /// C#: BaseGame.cs:1867
    pub fn remove_living_obj(&self, living: &Rc<dyn LivingObj>, send_to_client: bool) {
        todo!("C#: BaseGame.cs:1867")
    }
    /// C#: BaseGame.cs:1876 (override)
    pub fn base_remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:1876")
    }
    /// C#: BaseGame.cs:1905
    pub fn remove_physical_obj(&self, phy: &Rc<dyn PhysicalObject>, send_to_client: bool) {
        todo!("C#: BaseGame.cs:1905")
    }
    /// C#: BaseGame.cs:1915 (override)
    pub fn resume(&self) {
        todo!("C#: BaseGame.cs:1915")
    }
    /// C#: BaseGame.cs:1920
    pub fn select_object(&self, id: i32, zone_id: i32) {
        todo!("C#: BaseGame.cs:1920")
    }
    /// C#: BaseGame.cs:1927 (internal)
    pub fn send_show_blood_item(&self, living_id: i32) {
        todo!("C#: BaseGame.cs:1927")
    }
    /// C#: BaseGame.cs:1935 (internal)
    pub fn send_add_living(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:1935")
    }
    /// C#: BaseGame.cs:1968 (internal)
    pub fn send_add_physical_obj(&self, obj: &Rc<dyn PhysicalObject>) {
        todo!("C#: BaseGame.cs:1968")
    }
    /// C#: BaseGame.cs:1986 (internal)
    pub fn send_add_physical_tip(&self, obj: &Rc<dyn PhysicalObject>) {
        todo!("C#: BaseGame.cs:1986")
    }
    /// C#: BaseGame.cs:2001 (internal)
    pub fn send_attack_effect(&self, player: &Rc<dyn LivingObj>, type_: i32) {
        todo!("C#: BaseGame.cs:2001")
    }
    /// C#: BaseGame.cs:2037 (internal)
    pub fn send_create_game(&self) {
        todo!("C#: BaseGame.cs:2037")
    }
    /// C#: BaseGame.cs:2146 (internal)
    pub fn send_equip_effect(&self, player: &Rc<dyn LivingObj>, buffer: &str) {
        todo!("C#: BaseGame.cs:2146")
    }
    /// C#: BaseGame.cs:2154 (internal)
    pub fn send_fight_achievement(&self, living: &Rc<dyn LivingObj>, achiev_id: i32, dis: i32, delay: i32) {
        todo!("C#: BaseGame.cs:2154")
    }
    /// C#: BaseGame.cs:2178 (internal)
    pub fn send_game_big_box(&self, player: &Rc<dyn LivingObj>, list_template: &[i32]) {
        todo!("C#: BaseGame.cs:2178")
    }
    /// C#: BaseGame.cs:2190 (internal)
    pub fn send_game_next_turn(&self, living: &Rc<dyn LivingObj>, game: &Rc<BaseGame>, new_boxes: &[Rc<GameBox>]) {
        todo!("C#: BaseGame.cs:2190")
    }
    /// C#: BaseGame.cs:2240 (internal)
    pub fn method_50(&self, player_0: &Rc<Player>, int_4: i32) {
        todo!("C#: BaseGame.cs:2240")
    }
    /// C#: BaseGame.cs:2245 (internal)
    pub fn method_51(&self, player_0: &Rc<Player>, int_4: i32, bool_1: bool, int_5: i32) {
        todo!("C#: BaseGame.cs:2245")
    }
    /// C#: BaseGame.cs:2256 (internal)
    pub fn send_round_one_end(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2256")
    }
    /// C#: BaseGame.cs:2263 (internal)
    pub fn send_game_change_target(&self, id: i32) {
        todo!("C#: BaseGame.cs:2263")
    }
    /// C#: BaseGame.cs:2271 (internal)
    pub fn send_game_pick_box(&self, player: &Rc<dyn LivingObj>, index: i32, ark_type: i32, goods: &str) {
        todo!("C#: BaseGame.cs:2271")
    }
    /// C#: BaseGame.cs:2281 (internal)
    pub fn send_game_player_property(&self, living: &Rc<dyn LivingObj>, type_: &str, state: &str) {
        todo!("C#: BaseGame.cs:2281")
    }
    /// C#: BaseGame.cs:2293 (internal)
    pub fn send_game_player_take_card(&self, player: &Rc<Player>, is_auto: bool, index: i32, template_id: i32, count: i32) {
        todo!("C#: BaseGame.cs:2293")
    }
    /// C#: BaseGame.cs:2306 (internal)
    pub fn send_game_update_ball(&self, player: &Rc<Player>, special: bool) {
        todo!("C#: BaseGame.cs:2306")
    }
    /// C#: BaseGame.cs:2318 (internal)
    pub fn send_game_update_dander(&self, player: &Rc<dyn TurnedLivingObj>) {
        todo!("C#: BaseGame.cs:2318")
    }
    /// C#: BaseGame.cs:2329 (internal)
    pub fn send_game_update_frozen_state(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2329")
    }
    /// C#: BaseGame.cs:2340 (internal)
    pub fn send_game_update_health(&self, living: &Rc<dyn LivingObj>, type_: i32, value: i32) {
        todo!("C#: BaseGame.cs:2340")
    }
    /// C#: BaseGame.cs:2353 (internal)
    pub fn send_game_update_hide_state(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2353")
    }
    /// C#: BaseGame.cs:2364 (internal)
    pub fn send_game_update_no_hole_state(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2364")
    }
    /// C#: BaseGame.cs:2375 (internal)
    pub fn send_game_update_seal_state(&self, player: &Rc<dyn LivingObj>, type_: i32) {
        todo!("C#: BaseGame.cs:2375")
    }
    /// C#: BaseGame.cs:2385 (internal)
    pub fn send_game_update_shoot_count(&self, player: &Rc<Player>) {
        todo!("C#: BaseGame.cs:2385")
    }
    /// C#: BaseGame.cs:2396 (internal)
    pub fn send_game_update_wind(&self, wind: f32) {
        todo!("C#: BaseGame.cs:2396")
    }
    /// C#: BaseGame.cs:2409 (internal)
    pub fn send_game_wind_pic(&self, wind_id: u8, windpic: &[u8]) {
        todo!("C#: BaseGame.cs:2409")
    }
    /// C#: BaseGame.cs:2418 (internal)
    pub fn send_is_last_mission(&self, is_last: bool) {
        todo!("C#: BaseGame.cs:2418")
    }
    /// C#: BaseGame.cs:2426 (internal)
    pub fn send_living_beat(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, total_demage_amount: i32, action: &str, living_count: i32, attack_effect: i32) {
        todo!("C#: BaseGame.cs:2426")
    }
    /// C#: BaseGame.cs:2450 (internal)
    pub fn send_living_fall(&self, living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, type_: i32) {
        todo!("C#: BaseGame.cs:2450")
    }
    /// C#: BaseGame.cs:2463 (internal)
    pub fn send_living_jump(&self, living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, type_: i32) {
        todo!("C#: BaseGame.cs:2463")
    }
    /// C#: BaseGame.cs:2478 (internal)
    pub fn method_26(&self, living_0: &Rc<dyn LivingObj>, int_3: i32, int_4: i32, int_5: i32, int_6: i32, string_0: &str, string_1: &str, int_7: i32) {
        todo!("C#: BaseGame.cs:2478")
    }
    /// C#: BaseGame.cs:2493 (internal)
    pub fn send_living_move_to(&self, living: &Rc<dyn LivingObj>, from_x: i32, from_y: i32, to_x: i32, to_y: i32, action: &str, speed: i32) {
        todo!("C#: BaseGame.cs:2493")
    }
    /// C#: BaseGame.cs:2510 (internal)
    pub fn send_living_move_to_s(&self, living: &Rc<dyn LivingObj>, from_x: i32, from_y: i32, to_x: i32, to_y: i32, action: &str, speed: i32, s_action: &str) {
        todo!("C#: BaseGame.cs:2510")
    }
    /// C#: BaseGame.cs:2527 (internal)
    pub fn send_living_play_movie(&self, living: &Rc<dyn LivingObj>, action: &str) {
        todo!("C#: BaseGame.cs:2527")
    }
    /// C#: BaseGame.cs:2538 (internal)
    pub fn send_living_say(&self, living: &Rc<dyn LivingObj>, msg: &str, type_: i32) {
        todo!("C#: BaseGame.cs:2538")
    }
    /// C#: BaseGame.cs:2550 (internal)
    pub fn send_living_show_blood(&self, living: &Rc<dyn LivingObj>, is_show: i32) {
        todo!("C#: BaseGame.cs:2550")
    }
    /// C#: BaseGame.cs:2559 (internal)
    pub fn send_living_show_blood_player(&self, player: &Rc<Player>, blood: i64, x: i32, y: i32) {
        todo!("C#: BaseGame.cs:2559")
    }
    /// C#: BaseGame.cs:2570 (internal)
    pub fn send_living_turn_rotation(&self, player: &Rc<Player>, rotation: i32, speed: i32, end_play: &str) {
        todo!("C#: BaseGame.cs:2570")
    }
    /// C#: BaseGame.cs:2583
    pub fn living_change_angle(&self, living: &Rc<dyn LivingObj>, speed: i32, angle: i32, end_play: &str) {
        todo!("C#: BaseGame.cs:2583")
    }
    /// C#: BaseGame.cs:2596 (internal)
    pub fn send_living_update_angry_state(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2596")
    }
    /// C#: BaseGame.cs:2607 (internal)
    pub fn send_living_update_direction(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2607")
    }
    /// C#: BaseGame.cs:2618 (internal)
    pub fn send_message(&self, player: &Rc<dyn GamePlayer>, msg: &str, msg1: &str, type_: i32) {
        todo!("C#: BaseGame.cs:2618")
    }
    /// C#: BaseGame.cs:2636 (internal)
    pub fn send_open_select_leader_window(&self, max_time: i32) {
        todo!("C#: BaseGame.cs:2636")
    }
    /// C#: BaseGame.cs:2684 (internal)
    pub fn send_pet_skill_cd(&self, player: &Rc<dyn LivingObj>, skill_info_id: i32, cold_down: i32) {
        todo!("C#: BaseGame.cs:2684")
    }
    /// C#: BaseGame.cs:2693 (internal)
    pub fn send_pet_use_kill(&self, player: &Rc<Player>, achiev_id: i32) {
        todo!("C#: BaseGame.cs:2693")
    }
    /// C#: BaseGame.cs:2698 (internal)
    pub fn send_pet_use_kill_type(&self, player: &Rc<Player>, skill_id: i32, is_use: bool, type_: i32) {
        todo!("C#: BaseGame.cs:2698")
    }
    /// C#: BaseGame.cs:2709 (internal)
    pub fn send_self_turn(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: BaseGame.cs:2709")
    }
    /// C#: BaseGame.cs:2716 (internal)
    pub fn send_player_move_except(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool, send_except: bool) {
        todo!("C#: BaseGame.cs:2716")
    }
    /// C#: BaseGame.cs:2748 (internal)
    pub fn send_player_move6(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool) {
        todo!("C#: BaseGame.cs:2748")
    }
    /// C#: BaseGame.cs:2771 (internal)
    pub fn send_player_move_action(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool, action: &str) {
        todo!("C#: BaseGame.cs:2771")
    }
    /// C#: BaseGame.cs:2787 (internal)
    pub fn send_player_move2(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8, is_living: bool) {
        todo!("C#: BaseGame.cs:2787")
    }
    /// C#: BaseGame.cs:2811 (internal)
    pub fn send_player_move(&self, player: &Rc<Player>, type_: i32, x: i32, y: i32, dir: u8) {
        todo!("C#: BaseGame.cs:2811")
    }
    /// C#: BaseGame.cs:2834 (internal)
    pub fn send_player_picture(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool) {
        todo!("C#: BaseGame.cs:2834")
    }
    /// C#: BaseGame.cs:2846 (internal)
    pub fn send_player_remove(&self, player: &Rc<Player>) {
        todo!("C#: BaseGame.cs:2846")
    }
    /// C#: BaseGame.cs:2854 (internal)
    pub fn send_player_use_prop(&self, player: &Rc<Player>, type_: i32, place: i32, template_id: i32) {
        todo!("C#: BaseGame.cs:2854")
    }
    /// C#: BaseGame.cs:2859 (internal)
    pub fn send_player_use_prop_p(&self, player: &Rc<dyn LivingObj>, type_: i32, place: i32, template_id: i32, p: &Rc<Player>) {
        todo!("C#: BaseGame.cs:2859")
    }
    /// C#: BaseGame.cs:2874 (internal)
    pub fn send_physical_obj_focus(&self, physics: &Rc<dyn PhysObj>, type_: i32) {
        todo!("C#: BaseGame.cs:2874")
    }
    /// C#: BaseGame.cs:2884 (internal)
    pub fn send_physical_obj_play_action(&self, obj: &Rc<dyn PhysicalObject>) {
        todo!("C#: BaseGame.cs:2884")
    }
    /// C#: BaseGame.cs:2893 (internal)
    pub fn send_remove_living(&self, id: i32) {
        todo!("C#: BaseGame.cs:2893")
    }
    /// C#: BaseGame.cs:2901 (internal)
    pub fn send_remove_physical_obj(&self, obj: &Rc<dyn PhysicalObject>) {
        todo!("C#: BaseGame.cs:2901")
    }
    /// C#: BaseGame.cs:2909 (internal)
    pub fn send_skip_next(&self, player: &Rc<Player>) {
        todo!("C#: BaseGame.cs:2909")
    }
    /// C#: BaseGame.cs:2916 (internal)
    pub fn send_start_loading(&self, max_time: i32) {
        todo!("C#: BaseGame.cs:2916")
    }
    /// C#: BaseGame.cs:2947 (internal)
    pub fn method_53(&self, living_0: &Rc<dyn LivingObj>, string_0: &str) {
        todo!("C#: BaseGame.cs:2947")
    }
    /// C#: BaseGame.cs:2955
    pub fn send_sync_life_time(&self) {
        todo!("C#: BaseGame.cs:2955")
    }
    /// C#: BaseGame.cs:2963 (internal)
    pub fn method_34(&self, living_0: &Rc<dyn LivingObj>, bh_v2sg_mkj_bp_un_k7_wc_h: &[i32]) {
        todo!("C#: BaseGame.cs:2963")
    }
    /// C#: BaseGame.cs:2975 (virtual)
    pub fn send_to_all(&self, pkg: &mut Packet) {
        todo!("C#: BaseGame.cs:2975")
    }
    /// C#: BaseGame.cs:2980 (virtual)
    pub fn base_send_to_all_except(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        todo!("C#: BaseGame.cs:2980")
    }
    /// C#: BaseGame.cs:2995 (virtual)
    pub fn send_to_team(&self, pkg: &mut Packet, team: i32) {
        todo!("C#: BaseGame.cs:2995")
    }
    /// C#: BaseGame.cs:3000 (virtual)
    pub fn base_send_to_team_except(&self, pkg: &mut Packet, team: i32, except: Option<&Rc<dyn GamePlayer>>) {
        todo!("C#: BaseGame.cs:3000")
    }
    /// C#: BaseGame.cs:3011
    pub fn send_chat_to_team(&self, pkg: &mut Packet, p: &Rc<Player>) {
        todo!("C#: BaseGame.cs:3011")
    }
    /// C#: BaseGame.cs:3026 (internal)
    pub fn send_use_deputy_weapon(&self, player: &Rc<Player>, res_count: i32) {
        todo!("C#: BaseGame.cs:3026")
    }
    /// C#: BaseGame.cs:3037
    pub fn set_map(&self, map_id: i32) -> bool {
        todo!("C#: BaseGame.cs:3037")
    }
    /// C#: BaseGame.cs:3051
    pub fn set_wind(&self, wind: i32) {
        todo!("C#: BaseGame.cs:3051")
    }
    /// C#: BaseGame.cs:3067 (virtual)
    pub fn base_take_card(&self, player: &Rc<Player>) -> bool {
        todo!("C#: BaseGame.cs:3067")
    }
    /// C#: BaseGame.cs:3072 (virtual)
    pub fn base_take_card_index(&self, player: &Rc<Player>, index: i32, is_auto: bool) -> bool {
        todo!("C#: BaseGame.cs:3072")
    }
    /// C#: BaseGame.cs:3077
    pub fn find_bomb_player_x(&self, blow_area: i32) -> i32 {
        todo!("C#: BaseGame.cs:3077")
    }
    /// C#: BaseGame.cs:3136
    pub fn timnguoichoigannhat(&self) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:3136")
    }
    /// C#: BaseGame.cs:3159 (override)
    pub fn to_string_cs(&self) -> String {
        todo!("C#: BaseGame.cs:3159")
    }
    /// C#: BaseGame.cs:3164
    pub fn is_special_pve(&self) -> bool {
        todo!("C#: BaseGame.cs:3164")
    }
    /// C#: BaseGame.cs:3174
    pub fn update(&self, tick: i64) {
        todo!("C#: BaseGame.cs:3174")
    }
    /// C#: BaseGame.cs:3218
    pub fn update_wind(&self, wind: f32, send_to_client: bool) {
        todo!("C#: BaseGame.cs:3218")
    }
    /// C#: BaseGame.cs:3230
    pub fn vane_loading(&self) {
        todo!("C#: BaseGame.cs:3230")
    }
    /// C#: BaseGame.cs:3239
    pub fn wait_time(&self, delay: i32) {
        todo!("C#: BaseGame.cs:3239")
    }
    /// C#: BaseGame.cs:3245 (internal)
    pub fn send_living_walk_to(&self, m_living: &Rc<dyn LivingObj>, p1: i32, p2: i32, p3: i32, p4: i32, m_action: &str, m_speed: i32) {
        todo!("C#: BaseGame.cs:3245")
    }
    /// C#: BaseGame.cs:3275
    pub fn find_range_players(&self, min_x: i32, max_x: i32) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:3275")
    }
    /// C#: BaseGame.cs:3291
    pub fn list_players_name(&self) -> String {
        todo!("C#: BaseGame.cs:3291")
    }
    /// C#: BaseGame.cs:3302
    pub fn find_player_with_id(&self, id: i32) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:3302")
    }
    /// C#: BaseGame.cs:3320
    pub fn send_open_popup_question_frame(&self, id: i32, has_answ: i32, need_answ: i32, total_question: i32, time_limit: i32, title: &str, question: &str, aw1: &str, aw2: &str, aw3: &str) {
        todo!("C#: BaseGame.cs:3320")
    }
    /// C#: BaseGame.cs:3338
    pub fn send_close_popup_question_frame(&self) {
        todo!("C#: BaseGame.cs:3338")
    }
    /// C#: BaseGame.cs:3346
    pub fn get_all_living_player_on_range(&self, min_x: i32, max_x: i32) -> Vec<Rc<Player>> {
        todo!("C#: BaseGame.cs:3346")
    }
    /// C#: BaseGame.cs:3359
    pub fn show_blood_item(&self, id: i32) {
        todo!("C#: BaseGame.cs:3359")
    }
    /// C#: BaseGame.cs:3409 (internal)
    pub fn send_mark_me_hide_info(&self, player: &Rc<Player>, target_id: i32, is_mark: bool) {
        todo!("C#: BaseGame.cs:3409")
    }
    /// C#: BaseGame.cs:3426
    pub fn find_random_enemy(&self, living: &Rc<dyn LivingObj>) -> Option<Rc<Player>> {
        todo!("C#: BaseGame.cs:3426")
    }
    /// C#: BaseGame.cs:3446
    pub fn get_delay_distance(&self, x1: i32, x2: i32, speed: i32) -> i32 {
        todo!("C#: BaseGame.cs:3446")
    }
}

// Not ported (PVE / pet only):
//   AddBall (C#: BaseGame.cs:599)
//   FindAllBoss (C#: BaseGame.cs:771)
//   FindAllBossByID (C#: BaseGame.cs:783)
//   FindAllBossTurned (C#: BaseGame.cs:796)
//   FindAllBossTurnedLiving (C#: BaseGame.cs:809)
//   FindAllNpcWithID (C#: BaseGame.cs:822)
//   FindAllNpc (C#: BaseGame.cs:835)
//   FindAllNpcLiving (C#: BaseGame.cs:848)
//   FindAllNpcWithXandY (C#: BaseGame.cs:860)
//   FindAllTurnBoss (C#: BaseGame.cs:874)
//   FindLivingTurnBossWithID (C#: BaseGame.cs:978)
//   FindNearestAdverseNpc (C#: BaseGame.cs:1029)
//   method_10 (C#: BaseGame.cs:2013)
//   method_11 (C#: BaseGame.cs:2018)
//   method_12 (C#: BaseGame.cs:2023)
//   SendGameActionMapping (C#: BaseGame.cs:2167)
//   SendPetBuff (C#: BaseGame.cs:2644)
//   SendPetBuff (C#: BaseGame.cs:2649)
//   SendPetBuff (C#: BaseGame.cs:2654)
//   GetNPCLivingWithID (C#: BaseGame.cs:3250)
//   FindSingleSimpleBossID (C#: BaseGame.cs:3263)
//   FindBossWithID (C#: BaseGame.cs:3367)
//   FindHealthyHelper (C#: BaseGame.cs:3380)
//   sendShowPicSkil (C#: BaseGame.cs:3393)
