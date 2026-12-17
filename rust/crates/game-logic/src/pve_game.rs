//! C#: Game.Logic/PVEGame.cs (class PVEGame : BaseGame).
//!
//! A PVEGame is a [`BaseGame`] built by [`BaseGame::new_pve`]: `is_pve == true` and PVEGame's
//! instance fields in `game.pve` ([`PveGameData`]). Phase 6b-2 ported the fields, properties, the
//! constructor and the object factories (CreateNpc/CreateBoss/Createlayer/...); phase 6b-3 ported
//! every other PVEGame method (complete).
//!
//! Naming: PVEGame methods whose name already exists on BaseGame (because PVPGame has a method of
//! the same name, or because it is a virtual that PVEGame overrides) get a `pve_` prefix
//! (`pve_next_turn`, `pve_stop`, `pve_add_living`, ...). The public BaseGame names (`stop`,
//! `check_state`, `prepare`, `start_game`, `next_turn`, `can_game_over`, `game_over`, `take_card`,
//! `add_player`, `remove_player`, `can_add_player`, `mission_start`, `stop_time_out`,
//! `minus_delays`, `dispose_disposing`, ...) dispatch to these overrides when `is_pve_game()`.

use crate::ai::{script_mgr, AMissionControl, APVEGameControl, SimpleMissionControl, SimplePVEGameControl};
use crate::prelude::*;

/// C#: PVEGame.cs:22-230 instance fields (embedded in BaseGame as `pve`; defaults until
/// [`BaseGame::new_pve`] runs the constructor body).
#[derive(Default)]
pub struct PveGameData {
    /// C#: PVEGame.cs:24 AllWorldDameBoss
    pub all_world_dame_boss: Cell<i64>,
    /// C#: PVEGame.cs:26 BeginPlayersCount
    pub begin_players_count: Cell<i32>,
    /// C#: PVEGame.cs:28 beginTime
    pub begin_time: Cell<NaiveDateTime>,
    /// C#: PVEGame.cs:29 BossCards (int[]; null until BossCardCount is set > 0)
    pub boss_cards: RefCell<Option<Vec<i32>>>,
    /// C#: PVEGame.cs:31 CanEnterGate
    pub can_enter_gate: Cell<bool>,
    /// C#: PVEGame.cs:33 CanShowBigBox
    pub can_show_big_box: Cell<bool>,
    /// C#: PVEGame.cs:35 IsKillWorldBoss
    pub is_kill_world_boss: Cell<bool>,
    /// C#: PVEGame.cs:37 IsWin
    pub is_win: Cell<bool>,
    /// C#: PVEGame.cs:39 CanEndGame
    pub can_end_game: Cell<bool>,
    /// C#: PVEGame.cs:41 m_bossCardCount
    pub boss_card_count: Cell<i32>,
    /// C#: PVEGame.cs:43 m_gameAI (the game script; owned by the game)
    pub game_ai: RefCell<Option<Rc<dyn APVEGameControl>>>,
    /// C#: PVEGame.cs:45 m_gameOverResources
    pub game_over_resources: RefCell<Vec<String>>,
    /// C#: PVEGame.cs:47 m_hardLevel
    pub hard_level: Cell<EHardLevel>,
    /// C#: PVEGame.cs:49 m_info (None = C# null)
    pub info: Cell<Option<&'static PveInfo>>,
    /// C#: PVEGame.cs:51 m_IsBossType (null until the ctor sets "")
    pub is_boss_type: RefCell<String>,
    /// C#: PVEGame.cs:53 m_mapHistoryIds
    pub map_history_ids: RefCell<Vec<i32>>,
    /// C#: PVEGame.cs:55 m_missionAI (the mission script; owned by the game)
    pub mission_ai: RefCell<Option<Rc<dyn AMissionControl>>>,
    /// C#: PVEGame.cs:57 m_missionInfo
    pub mission_info: Cell<Option<&'static MissionInfo>>,
    /// C#: PVEGame.cs:59 m_pveGameDelay
    pub pve_game_delay: Cell<i32>,
    /// C#: PVEGame.cs:61 mapPos
    pub map_pos: RefCell<Option<MapPoint>>,
    /// C#: PVEGame.cs:63 Misssions (a value can be null: SetupMissions adds GetMissionInfo's result)
    pub misssions: RefCell<NetDict<i32, Option<&'static MissionInfo>>>,
    /// C#: PVEGame.cs:65 Param1
    pub param1: Cell<i32>,
    /// C#: PVEGame.cs:67 Param2
    pub param2: Cell<i32>,
    /// C#: PVEGame.cs:69 Param3
    pub param3: Cell<i32>,
    /// C#: PVEGame.cs:71 Param4
    pub param4: Cell<i32>,
    /// C#: PVEGame.cs:73 ParamLiving
    pub param_living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: PVEGame.cs:75 Pic (null until PrepareNewSession)
    pub pic: RefCell<Option<String>>,
    /// C#: PVEGame.cs:77 SessionId
    pub session_id: Cell<i32>,
    /// C#: PVEGame.cs:79 TotalCount
    pub total_count: Cell<i32>,
    /// C#: PVEGame.cs:81 TotalKillCount
    pub total_kill_count: Cell<i32>,
    /// C#: PVEGame.cs:83 TotalMissionCount
    pub total_mission_count: Cell<i32>,
    /// C#: PVEGame.cs:85 TotalNpcExperience
    pub total_npc_experience: Cell<f64>,
    /// C#: PVEGame.cs:87 TotalNpcGrade
    pub total_npc_grade: Cell<f64>,
    /// C#: PVEGame.cs:89 TotalTurn
    pub total_turn: Cell<i32>,
    /// C#: PVEGame.cs:91 WantTryAgain
    pub want_try_again: Cell<i32>,
    /// C#: PVEGame.cs:93 WorldbossBood
    pub worldboss_bood: Cell<i64>,
    /// C#: PVEGame.cs:95 m_isPassDrama
    pub is_pass_drama: Cell<bool>,
    /// C#: PVEGame.cs:97 TakeCardId
    pub take_card_id: Cell<i32>,
    /// C#: PVEGame.cs:99 m_NpcTurnQueue (= new Dictionary<int, int>())
    pub npc_turn_queue: RefCell<NetDict<i32, i32>>,
    /// C#: PVEGame.cs:101 m_countAward
    pub count_award: Cell<i32>,
    /// C#: PVEGame.cs:206 m_continuousNick (null)
    pub continuous_nick: RefCell<Option<String>>,
}

impl BaseGame {
    /// C#: PVEGame.cs:220 constructor `PVEGame(int id, int roomId, PveInfo info, List<IGamePlayer> players, Map map,
    /// eRoomType roomType, eGameType gameType, int timeType, eHardLevel hardLevel, int currentFloor)`:
    /// `new_base` (as a PVEGame) then the ctor body. `info` None = C# null (GetScript then throws).
    pub fn new_pve(id: i32, room_id: i32, info: Option<&'static PveInfo>, players: &[Rc<dyn GamePlayer>], map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32, hard_level: EHardLevel, current_floor: i32) -> Rc<BaseGame> {
        let game = BaseGame::new_base_kind(id, room_id, map, room_type, game_type, time_type, true);
        let pve = &game.pve;
        for player in players.iter() {
            let config = Rc::new(PlayerConfig::new());
            let pid = game.next_physical_id();
            // `new Player(...) { Direction = ... }`: the initializer runs after the ctor
            let fp = Player::new(player, pid, &game, 1, player.player_character().hp.get());
            fp.set_direction(if rnd::next_range(0, 1) == 0 { 1 } else { -1 });
            game.add_player_fp(player, &fp);
            pve.worldboss_bood.set(player.worldboss_bood());
            pve.all_world_dame_boss.set(player.all_world_dame_boss());
            fp.set_config(Some(config));
        }
        pve.is_pass_drama.set(false);
        pve.info.set(info);
        pve.begin_players_count.set(players.len() as i32);
        pve.total_kill_count.set(0);
        pve.total_npc_grade.set(0.0);
        pve.total_npc_experience.set(0.0);
        game.total_hurt.set(0);
        *pve.param_living.borrow_mut() = None;
        *pve.is_boss_type.borrow_mut() = String::new();
        pve.want_try_again.set(0);
        if current_floor > 0 {
            pve.session_id.set(current_floor - 1);
        } else {
            pve.session_id.set(0);
        }
        *pve.game_over_resources.borrow_mut() = Vec::new();
        *pve.misssions.borrow_mut() = NetDict::new();
        *pve.map_history_ids.borrow_mut() = Vec::new();
        pve.hard_level.set(hard_level);
        let info = info.unwrap_or_else(|| panic!("NullReferenceException: pveInfo"));
        let script = BaseGame::get_script(info, hard_level);
        let mut game_ai = script_mgr::create_instance(script.as_deref()).and_then(|s| s.as_game_control());
        if game_ai.is_none() {
            tracing::error!("Can't create game ai :{}", script.as_deref().unwrap_or(""));
            game_ai = Some(SimplePVEGameControl::simple());
        }
        let game_ai = game_ai.unwrap();
        *pve.game_ai.borrow_mut() = Some(game_ai.clone());
        game_ai.control().set_game(Some(&game));
        game_ai.on_created();
        let mission_ai = SimpleMissionControl::simple();
        *pve.mission_ai.borrow_mut() = Some(mission_ai.clone());
        pve.begin_time.set(clock::now());
        pve.boss_card_count.set(0);
        pve.can_end_game.set(false);
        for value in game.player_values_pub() {
            let m = mission_ai.clone();
            // C#: `value.MissionEventHandle += m_missionAI.OnMissionEvent` (the event is never raised in C#)
            value.mission_event_handle.add(HandlerKey::of(&*mission_ai, "OnMissionEvent"), move |p: &Packet| {
                let mut p = p.clone();
                m.on_mission_event(&mut p);
            });
        }
        game
    }

    /// `m_players.Values` copied out of the borrow.
    pub(crate) fn player_values_pub(&self) -> Vec<Rc<Player>> {
        self.players.borrow().values().cloned().collect()
    }

    // ---------------------------------------------------------------- properties

    /// C#: PVEGame.cs:103 property `NpcTurnQueue`
    pub fn npc_turn_queue(&self) -> RefMut<'_, NetDict<i32, i32>> {
        self.pve.npc_turn_queue.borrow_mut()
    }
    /// C#: PVEGame.cs:105 property `IsPassDrama`
    pub fn is_pass_drama(&self) -> bool { self.pve.is_pass_drama.get() }
    pub fn set_is_pass_drama(&self, value: bool) { self.pve.is_pass_drama.set(value) }
    /// C#: PVEGame.cs:117 property `Info`
    pub fn info(&self) -> Option<&'static PveInfo> { self.pve.info.get() }
    /// C# `(game as PVEGame).Info.ID` after an `is PVEGame` test: a null Info throws.
    pub fn pve_info_id(&self) -> i32 {
        self.info().unwrap_or_else(|| panic!("NullReferenceException: PVEGame.Info")).id
    }
    /// C#: PVEGame.cs:119 property `BossCardCount` (get)
    pub fn boss_card_count(&self) -> i32 { self.pve.boss_card_count.get() }
    /// C#: PVEGame.cs:119 property `BossCardCount` (set)
    pub fn set_boss_card_count(&self, value: i32) {
        if value > 0 {
            *self.pve.boss_cards.borrow_mut() = Some(vec![0; 9]);
            self.pve.boss_card_count.set(value);
        }
    }
    // C#: PVEGame.cs:134 property `CurrentPlayer` (`m_currentLiving as Player`): same body as PVPGame's,
    // see `BaseGame::current_player`.
    /// C#: PVEGame.cs:136 property `CurrentTurnLiving`
    pub fn current_turn_living(&self) -> Option<Rc<dyn TurnedLivingObj>> { self.current_living() }
    /// C#: PVEGame.cs:138 property `GameOverResources`
    pub fn game_over_resources(&self) -> RefMut<'_, Vec<String>> { self.pve.game_over_resources.borrow_mut() }
    /// C#: PVEGame.cs:140 property `HandLevel`
    pub fn hand_level(&self) -> EHardLevel { self.pve.hard_level.get() }
    /// C#: PVEGame.cs:142 property `IsBossWar`
    pub fn is_boss_war(&self) -> String { self.pve.is_boss_type.borrow().clone() }
    pub fn set_is_boss_war(&self, value: &str) { *self.pve.is_boss_type.borrow_mut() = value.to_string() }
    /// C#: PVEGame.cs:155 property `MapHistoryIds`
    pub fn map_history_ids(&self) -> Vec<i32> { self.pve.map_history_ids.borrow().clone() }
    pub fn set_map_history_ids(&self, value: Vec<i32>) { *self.pve.map_history_ids.borrow_mut() = value }
    /// C#: PVEGame.cs:167 property `MapPos`
    pub fn map_pos(&self) -> Option<MapPoint> { self.pve.map_pos.borrow().clone() }
    /// C#: PVEGame.cs:169 property `MissionAI`
    pub fn mission_ai(&self) -> Option<Rc<dyn AMissionControl>> { self.pve.mission_ai.borrow().clone() }
    /// `m_gameAI`
    pub fn game_ai(&self) -> Option<Rc<dyn APVEGameControl>> { self.pve.game_ai.borrow().clone() }
    /// C#: PVEGame.cs:171 property `MissionInfo`
    pub fn mission_info(&self) -> Option<&'static MissionInfo> { self.pve.mission_info.get() }
    pub fn set_mission_info(&self, value: Option<&'static MissionInfo>) { self.pve.mission_info.set(value) }
    /// C#: PVEGame.cs:183 property `PveGameDelay`
    pub fn pve_game_delay(&self) -> i32 { self.pve.pve_game_delay.get() }
    pub fn set_pve_game_delay(&self, value: i32) { self.pve.pve_game_delay.set(value) }
    /// C#: PVEGame.cs:195 property `CountMosterPlace`
    pub fn count_moster_place(&self) -> i32 { self.pve.count_award.get() }
    pub fn set_count_moster_place(&self, value: i32) { self.pve.count_award.set(value) }
    // C#: PVEGame.cs:208 property `ContinuousRunningPlayer`: `BaseGame::continuous_running_player`
    // reads `pve.continuous_nick` for a PVEGame.

    // ---------------------------------------------------------------- ported (6b-2)

    /// C#: PVEGame.cs:276
    pub fn add_all_player_to_turn(&self) {
        for player in self.player_values_pub() {
            let t: Rc<dyn TurnedLivingObj> = player;
            self.turn_queue.borrow_mut().push(t);
        }
    }

    /// C#: PVEGame.cs:284 (override of BaseGame.AddLiving)
    pub fn pve_add_living(&self, living: &Rc<dyn LivingObj>) {
        self.base_add_living(living);
        // `living.Died += living_Died`. The closure keeps a Weak to the game (a strong one would be an
        // Rc cycle game -> living -> handler -> game); only the game's own livings raise it.
        let me = self.me.clone();
        living.living().died.add(HandlerKey::of(self, "living_Died"), move |l: &Rc<dyn LivingObj>| {
            if let Some(g) = me.upgrade() {
                g.living_died(l);
            }
        });
    }

    /// C#: PVEGame.cs:306
    pub fn base_living_config(&self) -> Rc<LivingConfig> {
        let c = LivingConfig::default();
        c.is_botom.set(1);
        c.is_turn.set(true);
        c.is_show_blood.set(true);
        c.is_show_small_map_point.set(true);
        c.reduce_blood_start.set(1);
        c.damage_forzen.set(false);
        c.can_take_damage.set(true);
        c.have_shield.set(false);
        c.cancel_guard.set(false);
        c.can_count_kill.set(true);
        c.can_collied.set(true);
        c.is_show_blood_bar.set(false);
        *c.friendly_boss.borrow_mut() = FriendlyLiving::new(0, false);
        Rc::new(c)
    }

    /// C#: PVEGame.cs:326 `CreateNpc(npcId, x, y, type)`
    pub fn create_npc(&self, npc_id: i32, x: i32, y: i32, type_: i32) -> Rc<SimpleNpc> {
        self.create_npc_full(npc_id, x, y, type_, -1, "", Some(self.base_living_config()))
    }
    /// C#: PVEGame.cs:331 `CreateNpc(npcId, x, y, type, direction)`
    pub fn create_npc_dir(&self, npc_id: i32, x: i32, y: i32, type_: i32, direction: i32) -> Rc<SimpleNpc> {
        self.create_npc_full(npc_id, x, y, type_, direction, "", Some(self.base_living_config()))
    }
    /// C#: PVEGame.cs:336 `CreateNpc(npcId, x, y, type, direction, action)`
    pub fn create_npc_dir_action(&self, npc_id: i32, x: i32, y: i32, type_: i32, direction: i32, action: &str) -> Rc<SimpleNpc> {
        self.create_npc_full(npc_id, x, y, type_, direction, action, Some(self.base_living_config()))
    }
    /// C#: PVEGame.cs:341 `CreateNpc(npcId, x, y, type, direction, config)`
    pub fn create_npc_dir_config(&self, npc_id: i32, x: i32, y: i32, type_: i32, direction: i32, config: Option<Rc<LivingConfig>>) -> Rc<SimpleNpc> {
        self.create_npc_full(npc_id, x, y, type_, direction, "", config)
    }
    /// C#: PVEGame.cs:346 `CreateNpc(npcId, x, y, type, direction, action, config)` (`config` None = null)
    pub fn create_npc_full(&self, npc_id: i32, x: i32, y: i32, type_: i32, direction: i32, action: &str, config: Option<Rc<LivingConfig>>) -> Rc<SimpleNpc> {
        let npc_info_by_id = NPCInfoMgr::get_npc_info_by_id(npc_id);
        let simple_npc = SimpleNpc::new(self.next_physical_id(), &self.me(), npc_info_by_id, type_, direction, action);
        match config {
            None => simple_npc.set_config(self.base_living_config()),
            Some(c) => simple_npc.set_config(c),
        }
        simple_npc.reset();
        let reduce_blood_start = simple_npc.config().reduce_blood_start.get();
        if reduce_blood_start > 1 {
            simple_npc.set_blood(simple_npc.npc_info().blood / reduce_blood_start);
        }
        simple_npc.set_xy(x, y);
        let l: Rc<dyn LivingObj> = simple_npc.clone();
        self.pve_add_living(&l);
        simple_npc.start_moving();
        simple_npc
    }

    /// C#: PVEGame.cs:458
    pub fn get_living_camp(&self, living: &Rc<dyn LivingObj>) -> i32 {
        let mut camp = 0;
        if living.as_player().is_some() {
            camp = 0;
        }
        if let Some(n) = living.as_simple_npc() {
            camp = n.npc_info().camp;
        }
        if let Some(b) = living.as_simple_boss() {
            camp = b.npc_info().camp;
        }
        if let Some(w) = living.as_simple_wing_boss() {
            camp = w.npc_info().camp;
        }
        camp
    }

    /// C#: PVEGame.cs:480
    pub fn can_add_blood(&self, add_blood_living: &Rc<dyn LivingObj>, byadd_living: &Rc<dyn LivingObj>) -> bool {
        let mut is_add_blood = false;
        let add_blood = self.get_living_camp(add_blood_living);
        let byadd_blood = self.get_living_camp(byadd_living);
        if add_blood == 0 || add_blood == 1 || add_blood == 3 {
            is_add_blood = byadd_blood != 2;
        }
        if add_blood == 2 {
            is_add_blood = byadd_blood == 2 || byadd_blood == 4;
        }
        is_add_blood
    }

    /// C#: PVEGame.cs:628
    pub fn create_layer_top(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<LayerTop> {
        let phy = LayerTop::new(self.next_physical_id(), name, model, default_action, scale, rotation);
        phy.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = phy.clone();
        self.add_physical_obj(&p, true);
        phy
    }

    /// C#: PVEGame.cs:636 `CreateBoss(npcId, x, y, direction, type)`
    pub fn create_boss(&self, npc_id: i32, x: i32, y: i32, direction: i32, type_: i32) -> Rc<SimpleBoss> {
        self.create_boss_full(npc_id, x, y, direction, type_, "", Some(self.base_living_config()))
    }
    /// C#: PVEGame.cs:641 `CreateBoss(npcId, x, y, direction, type, action)`
    pub fn create_boss_action(&self, npc_id: i32, x: i32, y: i32, direction: i32, type_: i32, action: &str) -> Rc<SimpleBoss> {
        self.create_boss_full(npc_id, x, y, direction, type_, action, Some(self.base_living_config()))
    }
    /// C#: PVEGame.cs:646 `CreateBoss(npcId, x, y, direction, type, action, config)` (`config` None = null)
    pub fn create_boss_full(&self, npc_id: i32, x: i32, y: i32, direction: i32, type_: i32, action: &str, config: Option<Rc<LivingConfig>>) -> Rc<SimpleBoss> {
        let npc_info_by_id = NPCInfoMgr::get_npc_info_by_id(npc_id);
        let simple_boss = SimpleBoss::new(self.next_physical_id(), &self.me(), npc_info_by_id, direction, type_, action);
        match config {
            Some(c) => simple_boss.set_config(c),
            None => simple_boss.set_config(self.base_living_config()),
        }
        simple_boss.reset();
        let cfg = simple_boss.config();
        if cfg.reduce_blood_start.get() > 1 {
            simple_boss.set_blood(simple_boss.npc_info().blood / cfg.reduce_blood_start.get());
        } else if cfg.is_consortia_boss.get() {
            // C# `(int)AllWorldDameBoss`: unchecked long -> int truncation
            simple_boss.set_blood(self.pve.all_world_dame_boss.get() as i32);
        }
        simple_boss.set_xy(x, y);
        let l: Rc<dyn LivingObj> = simple_boss.clone();
        self.pve_add_living(&l);
        simple_boss.start_moving();
        simple_boss
    }

    /// C#: PVEGame.cs:671 `CreateWingBoss(npcId, x, y, direction, type)`
    pub fn create_wing_boss(&self, npc_id: i32, x: i32, y: i32, direction: i32, type_: i32) -> Rc<SimpleWingBoss> {
        self.create_wing_boss_blood(npc_id, x, y, direction, type_, 100)
    }
    /// C#: PVEGame.cs:676 `CreateWingBoss(npcId, x, y, direction, type, bloodInver)`
    pub fn create_wing_boss_blood(&self, npc_id: i32, x: i32, y: i32, direction: i32, type_: i32, blood_inver: i32) -> Rc<SimpleWingBoss> {
        let npc_info = NPCInfoMgr::get_npc_info_by_id(npc_id);
        let boss = SimpleBoss::new_wing(self.next_physical_id(), &self.me(), npc_info, direction, type_);
        boss.reset();
        boss.set_blood(boss.blood() / 100 * blood_inver);
        boss.set_xy(x, y);
        let l: Rc<dyn LivingObj> = boss.clone();
        self.pve_add_living(&l);
        boss
    }

    /// C#: PVEGame.cs:687 `CreatePhysicalObj(x, y, name, model, defaultAction, scale, rotation)`
    pub fn create_physical_obj(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<PhysicalObj> {
        let phy = PhysicalObj::new(self.next_physical_id(), name, model, default_action, scale, rotation, 0);
        phy.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = phy.clone();
        self.add_physical_obj(&p, true);
        phy
    }
    /// C#: PVEGame.cs:695 `CreatePhysicalObj(..., typeEffect)`
    pub fn create_physical_obj_effect(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, type_effect: i32) -> Rc<PhysicalObj> {
        let phy = PhysicalObj::new(self.next_physical_id(), name, model, default_action, scale, rotation, type_effect);
        phy.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = phy.clone();
        self.add_physical_obj(&p, true);
        phy
    }

    /// C#: PVEGame.cs:703 `Createlayer(x, y, name, model, defaultAction, scale, rotation)`
    pub fn createlayer(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<Layer> {
        let phy = Layer::new(self.next_physical_id(), name, model, default_action, scale, rotation);
        phy.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = phy.clone();
        self.add_physical_obj(&p, true);
        phy
    }
    /// C#: PVEGame.cs:711 `Createlayer(..., bool CanPenetrate)`
    pub fn createlayer_penetrate(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32, can_penetrate: bool) -> Rc<Layer> {
        let phy = Layer::new_penetrate(self.next_physical_id(), name, model, default_action, scale, rotation, can_penetrate);
        phy.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = phy.clone();
        self.add_physical_obj(&p, true);
        phy
    }

    /// C#: PVEGame.cs:718 `CreateBall(x, y, action)` (the ball is added to the map twice, as in C#)
    pub fn create_ball(&self, x: i32, y: i32, action: &str) -> Rc<Ball> {
        let ball = Ball::new(self.next_physical_id(), action);
        ball.set_xy(x, y);
        let p: Rc<dyn PhysObj> = ball.clone();
        self.map().add_physical(&p);
        self.add_ball(&ball, true);
        ball
    }
    /// C#: PVEGame.cs:726 `CreateBall(x, y, name, defaultAction, scale, rotation)`
    pub fn create_ball_named(&self, x: i32, y: i32, name: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<Ball> {
        let ball = Ball::new_named(self.next_physical_id(), name, default_action, scale, rotation);
        ball.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = ball.clone();
        self.add_physical_obj(&p, true);
        self.send_living_action_mapping(ball.id(), "pick", name);
        ball
    }

    /// C#: PVEGame.cs:1168
    pub fn create_transmission_gate(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<TransmissionGate> {
        let transmission_gate = TransmissionGate::new(self.next_physical_id(), name, model, default_action, scale, rotation);
        transmission_gate.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = transmission_gate.clone();
        self.add_physical_obj(&p, true);
        transmission_gate
    }

    /// C#: PVEGame.cs:1176 (`new`: hides BaseGame.GetNPCLivingWithID)
    pub fn pve_get_npc_living_with_id(&self, id: i32) -> Vec<Rc<SimpleNpc>> {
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

    /// C#: PVEGame.cs:1189 (private) `GetScript(PveInfo, eHardLevel)` (None = C# null script name)
    pub fn get_script(pve_info: &PveInfo, hard_level: EHardLevel) -> Option<String> {
        match hard_level {
            EHardLevel::Easy => pve_info.simple_game_script.clone(),
            EHardLevel::Normal => pve_info.normal_game_script.clone(),
            EHardLevel::Hard => pve_info.hard_game_script.clone(),
            EHardLevel::Terror => pve_info.terror_game_script.clone(),
            EHardLevel::Epic => pve_info.epic_game_script.clone(),
            _ => pve_info.simple_game_script.clone(),
        }
    }

    /// C#: PVEGame.cs:1202 (private)
    pub fn get_next_hard_level(&self, hard_level: EHardLevel) -> EHardLevel {
        if hard_level == EHardLevel::Easy {
            return EHardLevel::Normal;
        }
        if hard_level == EHardLevel::Normal {
            return EHardLevel::Hard;
        }
        if hard_level == EHardLevel::Hard {
            return EHardLevel::Terror;
        }
        if hard_level == EHardLevel::Terror {
            return EHardLevel::Epic;
        }
        EHardLevel::Epic
    }

    /// C#: PVEGame.cs:1248 (private) `living_Died` (handler of every PVE living's `Died`)
    pub fn living_died(&self, living: &Rc<dyn LivingObj>) {
        let current = self.current_living();
        if let Some(current) = current {
            if current.as_player().is_some()
                && living.as_player().is_none()
                && !base_game::rc_eq(living, &current)
                && living.living().config().can_count_kill.get()
            {
                let pve = &self.pve;
                pve.total_kill_count.set(pve.total_kill_count.get() + 1);
                pve.total_npc_experience.set(pve.total_npc_experience.get() + living.living().experience.get() as f64);
                pve.total_npc_grade.set(pve.total_npc_grade.get() + living.living().grade.get() as f64);
            }
        }
    }

    /// C#: PVEGame.cs:1802
    pub fn createlayerboss(&self, x: i32, y: i32, name: &str, model: &str, default_action: &str, scale: i32, rotation: i32) -> Rc<Layer> {
        let layer = Layer::new(self.next_physical_id(), name, model, default_action, scale, rotation);
        layer.set_xy(x, y);
        let p: Rc<dyn PhysicalObject> = layer.clone();
        self.add_physical_obj(&p, true);
        layer
    }

    /// C#: PVEGame.cs:1827
    pub fn send_hide_blood(&self, living: &Rc<dyn LivingObj>, hide: i32) {
        self.send_living_show_blood(living, hide);
    }

    /// C#: PVEGame.cs:1832 `SendLivingActionMapping(Living liv, ...)` (`liv` None = null: nothing sent)
    pub fn send_living_action_mapping_living(&self, liv: Option<&Rc<dyn LivingObj>>, source: &str, value: &str) {
        if let Some(liv) = liv {
            self.send_living_action_mapping(liv.phys().id(), source, value);
        }
    }
    /// C#: PVEGame.cs:1839 `SendLivingActionMapping(PhysicalObj liv, ...)`
    pub fn send_living_action_mapping_obj(&self, liv: Option<&Rc<dyn PhysicalObject>>, source: &str, value: &str) {
        if let Some(liv) = liv {
            self.send_living_action_mapping(liv.phys().id(), source, value);
        }
    }

    // ---------------------------------------------------------------- 6b-3

    /// `m_missionAI` (never null once the constructor ran, except after PrepareNewSession met an unknown
    /// mission script with no player to subscribe, see there).
    fn mai(&self) -> Rc<dyn AMissionControl> {
        self.pve.mission_ai.borrow().clone().expect("NullReferenceException: m_missionAI")
    }
    /// `m_gameAI`
    fn gai(&self) -> Rc<dyn APVEGameControl> {
        self.pve.game_ai.borrow().clone().expect("NullReferenceException: m_gameAI")
    }
    /// `m_missionInfo` dereferenced (C# NullReferenceException when null).
    fn mission_info_ref(&self) -> &'static MissionInfo {
        self.pve.mission_info.get().expect("NullReferenceException: m_missionInfo")
    }
    /// `m_info` dereferenced (C# NullReferenceException when null).
    fn info_ref(&self) -> &'static PveInfo {
        self.pve.info.get().expect("NullReferenceException: m_info")
    }
    /// `Misssions.ContainsKey(key)`
    pub fn misssions_contains(&self, key: i32) -> bool {
        self.pve.misssions.borrow().contains_key(&key)
    }

    /// C#: PVEGame.cs:290 (override of AbstractGame.AddPlayer(IGamePlayer))
    pub fn pve_add_player(&self, gp: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        if self.can_add_player() {
            let pid = self.next_physical_id();
            let fp = Player::new(gp, pid, &self.me(), 1, gp.player_character().hp.get());
            fp.set_direction(if rnd::next_range(0, 1) == 0 { 1 } else { -1 });
            self.add_player_fp(gp, &fp);
            self.send_create_game_to_single(&self.me(), gp);
            self.send_player_info_in_game(&self.me(), gp, &fp);
            return Some(fp);
        }
        None
    }
    /// C#: PVEGame.cs:367 (private)
    pub fn pve_calculate_experience(&self, p: &Rc<Player>) -> i32 {
        let pve = &self.pve;
        if pve.total_kill_count.get() == 0 {
            return 1;
        }
        let num = (p.grade.get() as f64 - pve.total_npc_grade.get() / pve.total_kill_count.get() as f64).abs();
        if num >= 7.0 {
            return 1;
        }
        let mut num2 = 0.0;
        if pve.total_kill_count.get() > 0 {
            num2 += p.total_kill.get() as f64 / pve.total_kill_count.get() as f64 * 0.4;
        }
        if self.total_hurt.get() > 0 {
            num2 += p.total_hurt.get() as f64 / self.total_hurt.get() as f64 * 0.4;
        }
        if p.is_living() {
            num2 += 0.4;
        }
        let mut num3 = 1.0;
        if num >= 3.0 && num <= 4.0 {
            num3 = 0.7;
        } else if num >= 5.0 && num <= 6.0 {
            num3 = 0.4;
        }
        let num4 = (0.9 + (pve.begin_players_count.get() - 1) as f64 * 0.4) / self.player_count() as f64;
        let mut num5 = pve.total_npc_experience.get() * num2 * num3 * num4;
        num5 = if num5 == 0.0 { 1.0 } else { num5 };
        cast::to_i32(num5)
    }
    /// C#: PVEGame.cs:406 (private)
    pub fn calculate_hit_rate(&self, hit_target_count: i32, shoot_count: i32) -> i32 {
        let mut num = 0.0;
        if shoot_count > 0 {
            num = hit_target_count as f64 / shoot_count as f64;
        }
        cast::to_i32(num * 100.0)
    }
    /// C#: PVEGame.cs:416 (private)
    pub fn calculate_score(&self, p: &Rc<Player>) -> i32 {
        // `(int)((double)p.Blood / (double)p.MaxBlood) * 10`: the cast applies to the ratio
        let mut num = (200 - self.turn_index()) * 5 + p.total_kill.get() * 5 + cast::to_i32(p.blood() as f64 / p.max_blood.get() as f64) * 10;
        if !self.pve.is_win.get() {
            num -= 400;
        }
        num
    }
    /// C#: PVEGame.cs:426 (override of AbstractGame.CanAddPlayer)
    pub fn pve_can_add_player(&self) -> bool {
        (self.game_state() == EGameState::SessionPrepared || self.game_state() == EGameState::TryAgain) && self.players.borrow().len() < 4
    }
    /// C#: PVEGame.cs:434 (`CanGameOver`, hides nothing: PVPGame has its own)
    pub fn pve_can_game_over(&self) -> bool {
        if self.player_count() == 0 {
            return true;
        }
        // dungeon ally bots (IsAutoBot) do not keep the game going: it is lost when every real player died
        let people: Vec<Rc<Player>> = self.get_all_fight_players().into_iter().filter(|p| !p.is_auto_bot()).collect();
        if people.iter().filter(|p| p.is_active() && !p.is_living()).count() == people.len() {
            self.pve.is_win.set(false);
            return true;
        }
        let mai = self.mai();
        match try_catch(|| mai.can_game_over()) {
            Some(r) => r,
            // log.ErrorFormat("game ai script {0} error:{1}", GameState, ex)
            None => true,
        }
    }
    /// C#: PVEGame.cs:496
    pub fn can_start_new_session(&self) -> bool {
        if self.m_turn_index() != 0 {
            return self.is_all_ready();
        }
        true
    }
    /// C#: PVEGame.cs:505
    pub fn can_stop_game(&self) {
        if !self.pve.is_win.get() {
            if self.game_type() == EGameType::Dungeon {
                self.clear_wait_timer();
            }
        } else {
            let next_session_id = 1 + self.pve.session_id.get();
            let id = self.info_ref().id;
            if self.misssions_contains(next_session_id) && (id == 5 || id == 14) {
                self.pve.want_try_again.set(1);
            }
        }
        self.setup_style_id(0);
    }
    /// C#: PVEGame.cs:525
    pub fn is_show_large_cards(&self) -> bool {
        if !self.pve.is_win.get() {
            return false;
        }
        if self.misssions_contains(1 + self.pve.session_id.get()) {
            let id = self.info_ref().id;
            if id == 5 || id == 14 {
                return true;
            }
        }
        false
    }
    /// C#: PVEGame.cs:538 `SetupStyle()`
    pub fn setup_style(&self) {
        self.setup_style_id(match self.pve.info.get() {
            Some(info) => info.id,
            None => 0,
        });
    }
    /// C#: PVEGame.cs:543 (internal) `SetupStyle(int ID)`
    pub fn setup_style_id(&self, id: i32) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(134);
        let all_fight_players = self.get_all_fight_players();
        let mut place = 0;
        pkg.write_int(all_fight_players.len() as i32);
        for item in all_fight_players.iter() {
            let player_detail = item.player_detail();
            let pc = player_detail.player_character();
            let style = pc.style.borrow().clone();
            if id == 6 {
                pkg.write_string(&self.gulu_olympics(&style, place));
            } else {
                pkg.write_string(&style);
            }
            place += 1;
            pkg.write_int(pc.hide.get());
            pkg.write_bool(pc.sex.get());
            pkg.write_string(&pc.skin.borrow().clone());
            pkg.write_string(&pc.colors.borrow().clone());
            pkg.write_int(pc.id.get());
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:572
    pub fn gulu_olympics(&self, style: &str, place: i32) -> String {
        let str_array1: Vec<&str> = style.split(',').collect();
        let str_array2 = ["13300|suits100", "13301|suits101", "13302|suits102", "13303|suits103"];
        let at = |a: &[&str], i: usize| -> String {
            a.get(i).map(|s| s.to_string()).unwrap_or_else(|| panic!("IndexOutOfRangeException: strArray[{}]", i))
        };
        let mut str1 = at(&str_array1, 0);
        for index in 1..self.equip_place.len() {
            let str2 = str1 + ",";
            str1 = if self.equip_place[index] != 11 {
                str2 + &at(&str_array1, index)
            } else {
                let p2 = str_array2.get(place as usize).unwrap_or_else(|| panic!("IndexOutOfRangeException: strArray2[{}]", place));
                str2 + &at(&str_array1, index) + "," + p2
            };
        }
        str1
    }
    /// C#: PVEGame.cs:591
    pub fn clear_mission_data(&self) {
        let livings = self.livings.borrow().clone();
        for living4 in livings.iter() {
            living4.dispose();
        }
        self.livings.borrow_mut().clear();
        let mut list: Vec<Rc<dyn TurnedLivingObj>> = Vec::new();
        for living2 in self.turn_queue() {
            if living2.as_player().is_some() {
                if living2.phys().is_living() {
                    list.push(living2);
                }
            } else {
                living2.dispose();
            }
        }
        self.turn_queue.borrow_mut().clear();
        for living3 in list {
            self.turn_queue.borrow_mut().push(living3);
        }
        // `if (m_map == null) return;`: the map is never null in the port
        for item in self.map().get_all_physical_obj_safe() {
            item.dispose();
        }
    }
    /// C#: PVEGame.cs:735 (override of BaseGame.CheckState)
    pub fn pve_check_state(&self, delay: i32) {
        let a: Rc<dyn IAction> = crate::actions::check_pve_game_state_action::CheckPVEGameStateAction::new(delay);
        self.add_action(&a);
    }
    /// C#: PVEGame.cs:740 (protected override of AbstractGame.Dispose(bool))
    pub fn pve_dispose_disposing(&self, disposing: bool) {
        // base.Dispose(disposing): AbstractGame's body is empty
        let _ = disposing;
        let livings = self.livings.borrow().clone();
        for living in livings.iter() {
            living.dispose();
        }
        let mai = self.mai();
        // log.ErrorFormat("game ai script m_missionAI.Dispose() error:{1}", ...) on error
        let _ = try_catch(|| mai.dispose());
        let gai = self.gai();
        let _ = try_catch(|| gai.dispose());
    }
    /// C#: PVEGame.cs:765
    pub fn do_other(&self) {
        let mai = self.mai();
        let _ = try_catch(|| mai.do_other());
    }
    /// C#: PVEGame.cs:777 (`GameOver`; PVPGame has its own)
    pub fn pve_game_over(&self) {
        if self.game_state() != EGameState::Playing && self.game_state() != EGameState::PrepareGameOver {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::GameOver);
        self.send_update_ui_data();
        let mai = self.mai();
        let _ = try_catch(|| mai.on_game_over());
        let all_fight_players = self.get_all_fight_players();
        self.current_turn_total_damage.set(0);
        pve.boss_card_count.set(1);
        pve.take_card_id.set(self.mission_info_ref().id);
        let is_end_session = self.has_next_session();
        let is_win = pve.is_win.get();
        if !is_win || !is_end_session {
            pve.boss_card_count.set(0);
        }
        if is_win && !is_end_session && !self.is_trainer() {
            pve.boss_card_count.set(2);
        }
        if self.game_type() == EGameType::FightLab && is_win {
            for item in all_fight_players.iter() {
                item.player_detail().set_fight_lab_permission(self.info_ref().id, pve.hard_level.get(), self.mission_info_ref().id);
            }
        }
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::MISSION_OVE.0 as u8);
        pkg.write_int(self.boss_card_count());
        if !is_end_session && !self.is_show_large_cards() {
            pkg.write_bool(false);
            pkg.write_bool(false);
        } else {
            pkg.write_bool(true);
            pkg.write_string(&format!("show{}.jpg", 1 + pve.session_id.get()));
            pkg.write_bool(true);
        }
        pkg.write_int(self.player_count());
        for item2 in all_fight_players.iter() {
            let hard_level = pve.hard_level.get();
            let can_next_to_hard_level = hard_level != self.get_next_hard_level(hard_level);
            // C#: `if (canNextToHardLevel && IsWin && !isEndSession && false) SetPvePermission(...)`: dead code
            let _ = can_next_to_hard_level && pve.is_win.get() && !is_end_session && false;
            let detail = item2.player_detail();
            item2.on_player_clear_buff_skill_pet();
            item2.effect_list.stop_all_effect();
            if !pve.is_win.get() && self.is_labyrinth() {
                detail.out_labyrinth(pve.is_win.get());
            }
            let mut num = self.pve_calculate_experience(item2);
            let pct = item2.fight_buffers().consortion_add_percent_gold_or_gp.get();
            if pct > 0 {
                num += num * pct / 100;
            }
            let num2 = self.calculate_score(item2);
            mai.calculate_score_grade(item2.total_all_score.get());
            item2.can_take_out.set(self.boss_card_count());
            if item2.current_is_hit_target.get() {
                item2.total_hit_target_count.set(item2.total_hit_target_count.get() + 1);
            }
            self.calculate_hit_rate(item2.total_hit_target_count.get(), item2.total_shoot_count.get());
            item2.total_all_hurt.set(item2.total_all_hurt.get() + item2.total_hurt.get());
            item2.total_all_cure.set(item2.total_all_cure.get() + item2.total_cure.get());
            item2.total_all_hit_target_count.set(item2.total_all_hit_target_count.get() + item2.total_hit_target_count.get());
            item2.total_all_shoot_count.set(item2.total_all_shoot_count.get() + item2.total_shoot_count.get());
            item2.gain_gp.set(detail.add_gp(num));
            item2.total_all_experience.set(item2.total_all_experience.get() + item2.gain_gp.get());
            item2.total_all_score.set(item2.total_all_score.get() + num2);
            item2.boss_card_count.set(pve.boss_card_count.get());
            if item2.is_auto_bot() {
                // no boss cards for ally bots
                item2.can_take_out.set(0);
                item2.boss_card_count.set(0);
            }
            let pc = detail.player_character();
            pkg.write_int(pc.id.get());
            pkg.write_int(pc.grade.get());
            pkg.write_int(0);
            pkg.write_int(if item2.gain_gp.get() > 10000 { 10000 } else { item2.gain_gp.get() });
            pkg.write_bool(pve.is_win.get());
            pkg.write_int(self.boss_card_count());
            pkg.write_int(item2.boss_card_count.get());
            pkg.write_bool(false);
            pkg.write_bool(false);
        }
        if self.boss_card_count() > 0 {
            let res = pve.game_over_resources.borrow().clone();
            pkg.write_int(res.len() as i32);
            for game_over_resource in res.iter() {
                pkg.write_string(game_over_resource);
            }
        }
        self.send_to_all(&mut pkg);
        let mut string_builder = String::new();
        for item3 in all_fight_players.iter() {
            string_builder.push_str(&item3.player_detail().player_character().id.get().to_string());
            string_builder.push(',');
            item3.ready.set(false);
            item3.player_detail().on_mission_over(&item3.living().game(), pve.is_win.get(), self.mission_info_ref().id, item3.turn_num.get());
        }
        let win_team = if pve.is_win.get() { 1 } else { 2 };
        let team_a = string_builder;
        let team_b = "";
        let play_result = "";
        if !pve.is_win.get() && !self.mission_info_ref().try_again {
            self.on_game_stopped();
        }
        let mut string_builder2 = String::new();
        let boss_war = self.is_boss_war();
        if pve.is_win.get() && boss_war != "" {
            string_builder2.push_str(&boss_war);
            string_builder2.push(',');
            for item4 in all_fight_players.iter() {
                let d = item4.player_detail();
                let pc = d.player_character();
                string_builder2.push_str(&format!("PlayerCharacter ID: {},", pc.id.get()));
                string_builder2.push_str(&format!("Grade: {},", pc.grade.get()));
                string_builder2.push_str(&format!("TurnNum): {},", item4.turn_num.get()));
                string_builder2.push_str(&format!("Attack: {},", pc.attack.get()));
                string_builder2.push_str(&format!("Defence: {},", pc.defence.get()));
                string_builder2.push_str(&format!("Agility: {},", pc.agility.get()));
                string_builder2.push_str(&format!("Luck: {},", pc.luck.get()));
                string_builder2.push_str(&format!("BaseAttack: {},", net_double(d.get_base_attack())));
                string_builder2.push_str(&format!("MaxBlood: {},", item4.max_blood.get()));
                string_builder2.push_str(&format!("BaseDefence: {},", net_double(d.get_base_defence())));
                if let Some(sw) = d.second_weapon() {
                    string_builder2.push_str(&format!("SecondWeapon TemplateID: {},", sw.template_id()));
                    string_builder2.push_str(&format!("SecondWeapon StrengthenLevel: {}.", sw.strengthen_level.get()));
                }
            }
        }
        *self.boss_war_field.borrow_mut() = string_builder2;
        let boss_war_field = self.boss_war_field.borrow().clone();
        self.on_game_over_log(self.room_id(), self.room_type(), self.game_type(), 0, pve.begin_time.get(), clock::now(), pve.begin_players_count.get(), self.mission_info_ref().id, &team_a, team_b, play_result, win_team, &boss_war_field);
        self.on_game_overred();
    }
    /// C#: PVEGame.cs:931
    pub fn is_labyrinth(&self) -> bool {
        self.room_type() == ERoomType::Labyrinth
    }
    /// C#: PVEGame.cs:936
    pub fn prepare_fighting_livings(&self) {
        if self.game_state() == EGameState::GameStart {
            self.game_state.set(EGameState::Playing);
            self.send_sync_life_time();
            self.wait_time(self.player_count() * 1000);
            let mai = self.mai();
            let _ = try_catch(|| mai.on_prepare_new_game());
        }
    }
    /// C#: PVEGame.cs:954
    pub fn game_over_all_session(&self) {
        if self.game_state() != EGameState::GameOver {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::ALLSessionStopped);
        let gai = self.gai();
        let _ = try_catch(|| gai.on_game_over_all_session());
        let all_fight_players = self.get_all_fight_players();
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(115);
        let mut num = 1;
        if !pve.is_win.get() {
            num = 0;
        } else if self.room_type() == ERoomType::Dungeon {
            num = 2;
        }
        pkg.write_int(self.player_count());
        let me = self.me();
        for player in all_fight_players.iter() {
            player.can_take_out.set(if player.is_auto_bot() { 0 } else { num });
            let detail = player.player_detail();
            detail.on_game_over(&me, pve.is_win.get(), player.gain_gp.get(), false, self.couple_fight(player), player.blood(), self.player_count());
            pkg.write_int(detail.player_character().id.get());
            pkg.write_int(player.total_all_kill.get());
            pkg.write_int(player.total_all_hurt.get());
            pkg.write_int(player.total_all_score.get());
            pkg.write_int(player.total_all_cure.get());
            for _ in 0..8 {
                pkg.write_int(0); // gpForVIP, gpForSpouse, gpForServer, gpForApprenticeOnline, gpForApprenticeTeam, gpForDoubleCard, consortiaSkill, luckyExp
            }
            pkg.write_int(player.total_all_experience.get());
            pkg.write_bool(pve.is_win.get());
        }
        let res = pve.game_over_resources.borrow().clone();
        pkg.write_int(res.len() as i32);
        for str_ in res.iter() {
            pkg.write_string(str_);
        }
        self.send_to_all(&mut pkg);
        if self.is_show_large_cards() {
            self.wait_time(16000);
        } else {
            self.wait_time(23000);
        }
        self.can_stop_game();
    }
    /// C#: PVEGame.cs:1023 (private)
    pub fn labyrinth_award(&self, string_1: &str) -> bool {
        let mut flag = false;
        if !string_1.is_empty() {
            let sid = self.pve.session_id.get().to_string();
            for a in string_1.split('-') {
                if a == sid {
                    flag = true;
                    break;
                }
            }
        }
        flag
    }
    /// C#: PVEGame.cs:1045
    pub fn game_over_movie(&self) {
        if self.game_state() != EGameState::Playing {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::GameOver);
        self.clear_wait_timer();
        self.clear_died_physicals();
        let all_fight_players = self.get_all_fight_players();
        for player in all_fight_players.iter() {
            let detail = player.player_detail();
            if self.labyrinth_award(&detail.process_labyrinth_award()) {
                detail.update_labyrinth(pve.session_id.get(), self.mission_info_ref().id, false);
            }
        }
        let mai = self.mai();
        let _ = try_catch(|| mai.on_game_over_movie());
        let val = self.has_next_session();
        if !val {
            let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
            pkg.write_byte(ETankCmdType::MISSION_OVE.0 as u8);
            pkg.write_int(0);
            pkg.write_bool(val);
            pkg.write_bool(false);
            pkg.write_int(self.player_count());
            for player2 in all_fight_players.iter() {
                let detail = player2.player_detail();
                if self.is_labyrinth() {
                    detail.out_labyrinth(pve.is_win.get());
                }
                player2.on_player_clear_buff_skill_pet();
                let gp = self.pve_calculate_experience(player2);
                let num2 = self.calculate_score(player2);
                mai.calculate_score_grade(player2.total_all_score.get());
                if player2.current_is_hit_target.get() {
                    player2.total_hit_target_count.set(player2.total_hit_target_count.get() + 1);
                }
                self.calculate_hit_rate(player2.total_hit_target_count.get(), player2.total_shoot_count.get());
                player2.total_all_hurt.set(player2.total_all_hurt.get() + player2.total_hurt.get());
                player2.total_all_cure.set(player2.total_all_cure.get() + player2.total_cure.get());
                player2.total_all_hit_target_count.set(player2.total_all_hit_target_count.get() + player2.total_hit_target_count.get());
                player2.total_all_shoot_count.set(player2.total_all_shoot_count.get() + player2.total_shoot_count.get());
                player2.gain_gp.set(detail.add_gp(gp));
                player2.total_all_experience.set(player2.total_all_experience.get() + player2.gain_gp.get());
                player2.total_all_score.set(player2.total_all_score.get() + num2);
                player2.boss_card_count.set(self.boss_card_count());
                let pc = detail.player_character();
                pkg.write_int(pc.id.get());
                pkg.write_int(pc.grade.get());
                pkg.write_int(0);
                pkg.write_int(player2.gain_gp.get());
                pkg.write_bool(pve.is_win.get());
                pkg.write_int(self.boss_card_count());
                pkg.write_int(player2.boss_card_count.get());
                pkg.write_bool(false);
                pkg.write_bool(false);
            }
            if self.boss_card_count() > 0 {
                let res = pve.game_over_resources.borrow().clone();
                pkg.write_int(res.len() as i32);
                for str_ in res.iter() {
                    pkg.write_string(str_);
                }
            }
            self.send_to_all(&mut pkg);
            self.on_game_stopped();
            self.on_game_overred();
            return;
        }
        for item in self.map().get_all_physical_safe() {
            item.prepare_new_turn();
        }
        *self.current_living.borrow_mut() = self.find_next_turned_living();
        if let Some(current) = self.current_living() {
            if pve.can_enter_gate.get() {
                self.set_m_turn_index(self.m_turn_index() + 1);
                current.prepare_self_turn();
                let new_boxes: Vec<Rc<GameBox>> = Vec::new();
                let l: Rc<dyn LivingObj> = current.clone();
                self.send_game_next_turn(&l, &self.me(), &new_boxes);
                pve.can_enter_gate.set(false);
                pve.can_show_big_box.set(false);
                self.enter_next_floor();
            }
        }
        self.on_begin_new_turn();
        let _ = try_catch(|| mai.on_begin_new_turn());
    }
    /// C#: PVEGame.cs:1152
    pub fn enter_next_floor(&self) {
        let foreground_width = self.map().info().foreground_width;
        let player = self.find_random_player().expect("NullReferenceException: FindRandomPlayer()");
        let num = 150;
        let x1 = player.x();
        let y = player.y();
        let x2 = if x1 + 150 <= foreground_width { x1 + num } else { x1 - num };
        let mut point = self.map().find_y_line_not_empty_point_down(x2, y);
        if point.is_empty() {
            point = Point::new(x2, self.map().bound().height + 1);
        }
        self.create_transmission_gate(point.x, point.y - 60, "transmitted", "asset.game.transmitted", "out", 1, 1);
    }
    /// C#: PVEGame.cs:1223
    pub fn has_next_session(&self) -> bool {
        if self.player_count() == 0 || !self.pve.is_win.get() || self.is_show_large_cards() {
            return false;
        }
        if self.misssions_contains(1 + self.pve.session_id.get()) {
            return true;
        }
        false
    }
    /// C#: PVEGame.cs:1236
    pub fn is_all_ready(&self) -> bool {
        for value in self.player_values_pub() {
            if !value.ready.get() && !value.is_auto_bot() {
                return false;
            }
        }
        true
    }
    /// C#: PVEGame.cs:1258 (internal)
    pub fn method_67(&self) {
        let mai = self.mai();
        // log.ErrorFormat("game ai script m_gameAI.OnDied() error:{0}", ex) on error
        let _ = try_catch(|| mai.on_died());
    }
    /// C#: PVEGame.cs:1270 (`npcIds` None = C# null)
    pub fn load_npc_game_over_resources(&self, npc_ids: &[i32]) {
        if npc_ids.is_empty() {
            return;
        }
        for &id in npc_ids {
            match NPCInfoMgr::get_npc_info_by_id(id) {
                None => tracing::error!("LoadGameOverResources npcInfo resoure is not exits"),
                Some(npc_info_by_id) => self.pve.game_over_resources.borrow_mut().push(npc_info_by_id.model_id.clone()),
            }
        }
    }
    /// C#: PVEGame.cs:1290
    pub fn load_resources(&self, npc_ids: &[i32]) {
        if npc_ids.is_empty() {
            return;
        }
        for &id in npc_ids {
            match NPCInfoMgr::get_npc_info_by_id(id) {
                None => tracing::error!("LoadResources npcInfo resoure is not exits"),
                Some(npc_info_by_id) => self.add_loading_file(2, Some(&npc_info_by_id.resources_path), Some(&npc_info_by_id.model_id)),
            }
        }
    }
    /// C#: PVEGame.cs:1310 (override of BaseGame.MinusDelays)
    pub fn pve_minus_delays(&self, lowest_delay: i32) {
        let pve = &self.pve;
        pve.pve_game_delay.set(pve.pve_game_delay.get() - lowest_delay);
        if pve.pve_game_delay.get() < 0 {
            pve.pve_game_delay.set(0);
        }
        self.base_minus_delays(lowest_delay);
    }
    /// C#: PVEGame.cs:1320 (override of AbstractGame.MissionStart)
    pub fn pve_mission_start(&self, host: &Rc<dyn GamePlayer>) {
        let _ = host;
        if self.game_state() != EGameState::SessionPrepared && self.game_state() != EGameState::GameOver {
            return;
        }
        for value in self.player_values_pub() {
            value.ready.set(true);
        }
        self.check_state(0);
    }
    /// C#: PVEGame.cs:1333
    pub fn config_living_say_rule(&self) {
        let liv_count = self.livings.borrow().len() as i32;
        if liv_count == 0 {
            return;
        }
        let livings = self.livings.borrow().clone();
        for living in livings.iter() {
            living.living().is_say.set(false);
        }
        if self.turn_index() % 2 == 0 {
            return;
        }
        let say_count = if liv_count <= 5 {
            rnd::next_range(0, 2)
        } else if liv_count <= 5 || liv_count > 10 {
            rnd::next_range(1, 4)
        } else {
            rnd::next_range(1, 3)
        };
        if say_count <= 0 {
            return;
        }
        let mut i = 0;
        while i < say_count {
            let index = rnd::next_range(0, liv_count);
            let l = self.livings.borrow()[index as usize].clone();
            if !l.living().is_say.get() {
                l.living().is_say.set(true);
                i += 1;
            }
        }
    }
    /// C#: PVEGame.cs:1366
    pub fn find_turn_npc_rank(&self) -> i32 {
        let mut turn_npc = i32::MAX;
        let mut rank = 0;
        for (&i, &v) in self.pve.npc_turn_queue.borrow().iter() {
            if v < turn_npc {
                turn_npc = v;
                rank = i;
            }
        }
        rank
    }
    /// C#: PVEGame.cs:1381
    pub fn general_command(&self, packet: &mut Packet) {
        if self.game_state() == EGameState::Playing {
            self.game_state.set(EGameState::Playing);
            let mai = self.mai();
            let _ = try_catch(|| mai.on_general_command(packet));
        }
    }
    /// C#: PVEGame.cs:1397 (`NextTurn`; PVPGame has its own)
    pub fn pve_next_turn(&self) {
        if self.game_state() != EGameState::Playing {
            return;
        }
        let pve = &self.pve;
        self.set_is_pass_drama(false);
        self.clear_wait_timer();
        self.clear_died_physicals();
        self.check_box();
        self.config_living_say_rule();
        for item4 in self.map().get_all_physical_safe() {
            item4.prepare_new_turn();
            if let Some(living) = item4.as_living() {
                if living.living().config().is_show_blood.get() && living.living().blood() > 0 {
                    living.add_blood_type(0, 1);
                }
            }
        }
        let new_boxes = self.create_box();
        let mai = self.mai();
        let _ = try_catch(|| mai.on_new_turn_started());
        let prev = self.current_living.borrow().clone();
        *self.last_turn_living.borrow_mut() = prev;
        *self.current_living.borrow_mut() = self.find_next_turned_living();
        if let Some(current) = self.current_living() {
            self.set_m_turn_index(self.m_turn_index() + 1);
            self.send_update_ui_data();
            if current.as_simple_boss().is_some() && current.living().config().is_show_blood_bar.get() {
                self.change_target(current.phys().id());
            }
            let lived_livings_had_turn = self.get_lived_livings_had_turn();
            if !lived_livings_had_turn.is_empty() && current.tl().delay() >= pve.pve_game_delay.get() {
                self.minus_delays(pve.pve_game_delay.get());
                let livings = self.livings.borrow().clone();
                for living in livings.iter() {
                    living.prepare_self_turn();
                    if !living.is_frost() {
                        living.start_attacking();
                    }
                }
                self.send_game_next_turn(&lived_livings_had_turn[0], &self.me(), &new_boxes);
                let livings = self.livings.borrow().clone();
                for living2 in livings.iter() {
                    if living2.living().is_attacking() {
                        living2.stop_attacking();
                    }
                }
                pve.pve_game_delay.set(pve.pve_game_delay.get() + self.mission_info_ref().increment_delay);
                self.check_state(0);
            } else {
                if pve.can_show_big_box.get() {
                    self.show_big_box();
                    pve.can_enter_gate.set(true);
                }
                self.minus_delays(current.tl().delay());
                if let Some(p) = current.as_player() {
                    self.update_wind(self.get_next_wind(), false);
                    let nick = p.player_detail().player_character().nick_name.borrow().clone();
                    // C#: `NickName == ContinuousRunningPlayer` (null until a player had a turn)
                    if pve.continuous_nick.borrow().as_deref() == Some(nick.as_str()) && p.is_add_quip_turn() {
                        let crp = self.continuous_running_player();
                        for all_fight_player in self.get_all_fight_players() {
                            all_fight_player.player_detail().send_message(&format!("Người chơi {} nhận được thêm 1 lần tấn công", crp));
                        }
                    }
                }
                self.current_turn_total_damage.set(0);
                current.prepare_self_turn();
                if !current.is_frost() && !current.living().block_turn() && current.phys().is_living() {
                    current.start_attacking();
                    self.send_sync_life_time();
                    let l: Rc<dyn LivingObj> = current.clone();
                    self.send_game_next_turn(&l, &self.me(), &new_boxes);
                    if current.living().is_attacking() {
                        let a: Rc<dyn IAction> = crate::actions::wait_living_attacking_action::WaitLivingAttackingAction::new(&current, self.m_turn_index(), (self.get_turn_time() + 20) * 1000);
                        self.add_action(&a);
                        // a dungeon ally bot plays its turn by itself: it shoots at the NPCs
                        if let Some(bot) = current.as_player() {
                            if bot.is_auto_bot() {
                                crate::cmd::bot_command::BotCommand::play_pve_turn(&self.me(), &bot);
                            }
                        }
                    }
                }
                if let Some(p) = current.as_player() {
                    let nick = p.player_detail().player_character().nick_name.borrow().clone();
                    self.set_continuous_running_player(&nick);
                }
            }
        }
        self.on_begin_new_turn();
        let _ = try_catch(|| mai.on_begin_new_turn());
    }
    /// C#: PVEGame.cs:1510
    pub fn show_big_box(&self) {
        let mut info: Vec<Rc<ItemInfo>> = Vec::new();
        DropInventory::copy_drop(self.mission_info_ref().id, self.pve.session_id.get(), &mut info);
        let mut list: Vec<i32> = Vec::new();
        for item_info in info.iter() {
            list.push(item_info.template_id());
        }
        for all_fight_player in self.get_all_fight_players() {
            let detail = all_fight_player.player_detail();
            if self.labyrinth_award(&detail.process_labyrinth_award()) {
                let l: Rc<dyn LivingObj> = all_fight_player.clone();
                self.method_34(&l, &list);
                detail.update_labyrinth(self.pve.session_id.get(), self.mission_info_ref().id, true);
            }
        }
    }
    /// C#: PVEGame.cs:1532 (internal)
    pub fn on_shooted(&self) {
        let mai = self.mai();
        let _ = try_catch(|| mai.on_shooted());
    }
    /// C#: PVEGame.cs:1544 (internal)
    pub fn on_calculate_point(&self, point: i32, is_double: bool) {
        let mai = self.mai();
        let _ = try_catch(|| mai.on_calculate_point(point, is_double));
    }
    /// C#: PVEGame.cs:1556 (`Prepare`; PVPGame has its own)
    pub fn pve_prepare(&self) {
        if self.get_all_players().is_empty() {
            self.game_state.set(EGameState::Stopped);
            tracing::error!("Prepare GetAllPlayers().Length == 0");
        } else if self.game_state() == EGameState::Inited {
            self.game_state.set(EGameState::Prepared);
            self.send_create_game();
            self.check_state(0);
            let gai = self.gai();
            let _ = try_catch(|| gai.on_prepated());
        }
    }
    /// C#: PVEGame.cs:1579
    pub fn prepare_new_game(&self) {
        if self.game_state() == EGameState::GameStart {
            self.game_state.set(EGameState::Playing);
            self.set_boss_card_count(0);
            self.send_sync_life_time();
            self.wait_time(self.player_count() * 1000);
            let mai = self.mai();
            let _ = try_catch(|| mai.on_prepare_new_game());
            let _ = try_catch(|| mai.on_start_game());
        }
    }
    /// C#: PVEGame.cs:1606
    pub fn waiting_game_state(&self) {
        if self.game_state() == EGameState::Playing || self.game_state() == EGameState::Waiting {
            self.game_state.set(self.game_state_modify());
            let mai = self.mai();
            let _ = try_catch(|| mai.on_waiting_game_state());
        }
    }
    /// C#: PVEGame.cs:1621
    pub fn prepare_game_over(&self) {
        if self.game_state() == EGameState::Playing {
            self.game_state.set(EGameState::PrepareGameOver);
            let mai = self.mai();
            let _ = try_catch(|| mai.on_prepare_game_over());
        }
    }
    /// C#: PVEGame.cs:1637
    pub fn prepare_new_session(&self) {
        let gs = self.game_state();
        if gs != EGameState::Prepared && gs != EGameState::GameOver && gs != EGameState::ALLSessionStopped && gs != EGameState::TryAgain {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::SessionPrepared);
        pve.session_id.set(pve.session_id.get() + 1);
        self.clear_loading_files();
        self.clear_mission_data();
        pve.game_over_resources.borrow_mut().clear();
        pve.want_try_again.set(0);
        let sid = pve.session_id.get();
        let mi = *pve.misssions.borrow().get(&sid).unwrap_or_else(|| panic!("KeyNotFoundException: Misssions[{}]", sid));
        pve.mission_info.set(mi);
        let mi = match mi {
            None => {
                self.game_state.set(EGameState::ALLSessionStopped);
                self.set_is_wrong(true);
                return;
            }
            Some(m) => m,
        };
        pve.pve_game_delay.set(mi.delay);
        pve.total_count.set(mi.total_count);
        pve.total_turn.set(mi.total_turn);
        pve.param1.set(mi.param1);
        pve.param2.set(mi.param2);
        pve.param3.set(-1);
        pve.param4.set(-1);
        let old = self.mai();
        for value in self.player_values_pub() {
            value.mission_event_handle.remove(HandlerKey::of(&*old, "OnMissionEvent"));
        }
        let new_ai = script_mgr::create_instance(Some(&mi.script)).and_then(|s| s.as_mission_control());
        *pve.mission_ai.borrow_mut() = new_ai.clone();
        for value2 in self.player_values_pub() {
            // C#: `+= m_missionAI.OnMissionEvent` with a null m_missionAI throws (delegate to an instance
            // method with a null target) before the Simple fallback below: CSHARP_BUGS_TODO.md
            let m = new_ai.clone().unwrap_or_else(|| panic!("ArgumentException: Delegate to an instance method cannot have null 'this' (mission script {})", mi.script));
            let m2 = m.clone();
            value2.mission_event_handle.add(HandlerKey::of(&*m, "OnMissionEvent"), move |p: &Packet| {
                let mut p = p.clone();
                m2.on_mission_event(&mut p);
            });
        }
        if new_ai.is_none() {
            tracing::error!("Can't create game mission ai :{}", mi.script);
            *pve.mission_ai.borrow_mut() = Some(SimpleMissionControl::simple());
        }
        if self.room_type() == ERoomType::Dungeon {
            *pve.pic.borrow_mut() = Some(format!("show{}.jpg", pve.session_id.get()));
            let pic = pve.pic.borrow().clone().unwrap();
            for all_fight_player in self.get_all_fight_players() {
                all_fight_player.player_detail().update_barrier(pve.session_id.get(), &pic);
            }
        }
        let mai = self.mai();
        mai.mission().set_game(Some(&self.me()));
        let _ = try_catch(|| mai.on_prepare_new_session());
    }
    /// C#: PVEGame.cs:1697 (override of BaseGame.RemovePlayer)
    pub fn pve_remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        let player = self.get_player(gp);
        if let Some(player) = &player {
            let pc = gp.player_character();
            let g12 = pc.grade.get() * 12;
            let nick = pc.nick_name.borrow().clone();
            player.player_detail().remove_gp(g12);
            player.player_detail().clear_fight_buff_one_match();
            let mut msg: Option<String> = None;
            if player.is_living() && (self.game_state() == EGameState::GameStart || self.game_state() == EGameState::Playing) {
                msg = Some(LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg4", &[&g12]));
                let translation2 = LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg5", &[&nick, &g12]);
                self.send_message(gp, msg.as_deref(), Some(&translation2), 3);
            } else {
                let translation = LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg1", &[&nick]);
                self.send_message(gp, msg.as_deref(), Some(&translation), 3);
            }
            self.base_remove_player(gp, is_kick);
            // the last real player left: the ally bots go too, so the game ends as an empty one does
            if !player.is_auto_bot() && !self.get_all_fight_players().iter().any(|p| !p.is_auto_bot()) {
                for bot in self.get_all_fight_players() {
                    self.base_remove_player(&bot.player_detail(), false);
                }
            }
        }
        player
    }
    /// C#: PVEGame.cs:1729 (private)
    pub fn send_create_game_to_single(&self, game: &Rc<BaseGame>, game_player: &Rc<dyn GamePlayer>) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::GAME_ROOM_INFO.0 as u8);
        pkg.write_int(game.map().info().id);
        pkg.write_int(game.room_type().0 as u8 as i32);
        pkg.write_int(game.game_type().0 as u8 as i32);
        pkg.write_int(game.time_type());
        let all_fight_players = game.get_all_fight_players();
        pkg.write_int(all_fight_players.len() as i32);
        for player in all_fight_players.iter() {
            let player_detail = player.player_detail();
            let pc = player_detail.player_character();
            pkg.write_int(pc.id.get());
            pkg.write_string(&pc.nick_name.borrow().clone());
            pkg.write_bool(player_detail.is_viewer());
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
                    let t = w.template.get().expect("NullReferenceException: MainWeapon.Template");
                    pkg.write_int(w.template_id());
                    pkg.write_int(t.refinery_level);
                    pkg.write_string(&t.name);
                    // DateTime.MinValue
                    let min = chrono::NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
                    pkg.write_datetime(&min);
                }
            }
            match player_detail.second_weapon() {
                None => pkg.write_int(0),
                Some(w) => pkg.write_int(w.template_id()),
            }
            pkg.write_int(pc.consortia_id.get());
            pkg.write_string(&pc.consortia_name.borrow().clone());
            pkg.write_int(pc.badge_id.get());
            pkg.write_int(pc.consortia_level.get());
            pkg.write_int(pc.consortia_repute.get());
            pkg.write_bool(false);
            pkg.write_int(0);
            pkg.write_int(player.team());
            pkg.write_int(player.id());
            pkg.write_int(player.max_blood.get());
            pkg.write_bool(player.ready.get());
        }
        let session_id = game.pve.session_id.get();
        let info = game.pve.misssions.borrow().get(&session_id).copied().unwrap_or_else(|| panic!("KeyNotFoundException: Misssions[{}]", session_id));
        let info = info.expect("NullReferenceException: Misssions[sessionId]");
        pkg.write_string(&info.name);
        pkg.write_string(&format!("show{}.jpg", session_id));
        pkg.write_string(&info.success);
        pkg.write_string(&info.failure);
        pkg.write_string(&info.description);
        pkg.write_int(game.pve.total_mission_count.get());
        pkg.write_int(session_id);
        game_player.send_tcp(&mut pkg);
    }
    /// C#: PVEGame.cs:1797 (FocusFreeAction)
    pub fn send_free_focus(&self, x: i32, y: i32, type_: i32, delay: i32, finish_time: i32) {
        let a: Rc<dyn IAction> = crate::actions::focus_free_action::FocusFreeAction::new(x, y, type_, delay, finish_time);
        self.add_action(&a);
    }
    /// C#: PVEGame.cs:1810 `SendGameFocus(int x, int y, int type, int delay, int finishTime)`
    pub fn send_game_focus(&self, x: i32, y: i32, type_: i32, delay: i32, finish_time: i32) {
        let _ = type_;
        self.createlayer(x, y, "pic", "", "", 1, 0);
        self.send_game_object_focus(1, "pic", delay, finish_time);
    }
    /// C#: PVEGame.cs:1816 (FocusAction)
    pub fn send_game_object_focus(&self, type_: i32, name: &str, delay: i32, finish_time: i32) {
        for obj in self.find_physical_obj_by_name(name) {
            let o: Rc<dyn PhysObj> = obj;
            let a: Rc<dyn IAction> = crate::actions::focus_action::FocusAction::new(&o, type_, delay, finish_time);
            self.add_action(&a);
        }
    }
    /// C#: PVEGame.cs:1847 (`loadingFileInfos` None = null: nothing sent)
    pub fn send_load_resource(&self, loading_file_infos: &[LoadingFileInfo]) {
        if loading_file_infos.is_empty() {
            return;
        }
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::LOAD_RESOURCE.0 as u8);
        pkg.write_int(loading_file_infos.len() as i32);
        for info in loading_file_infos.iter() {
            pkg.write_int(info.type_);
            pkg.write_string(&info.path);
            pkg.write_string(&info.class_name);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1865
    pub fn send_mission_info(&self) {
        if let Some(mi) = self.pve.mission_info.get() {
            let pve = &self.pve;
            let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
            pkg.write_byte(ETankCmdType::GAME_MISSION_INFO.0 as u8);
            pkg.write_int(mi.id);
            pkg.write_string(&mi.name);
            pkg.write_string(&mi.success);
            pkg.write_string(&mi.failure);
            pkg.write_string(&mi.description);
            pkg.write_string(&mi.title);
            pkg.write_int(pve.total_mission_count.get());
            pkg.write_int(pve.session_id.get());
            pkg.write_int(pve.total_turn.get());
            pkg.write_int(pve.total_count.get());
            pkg.write_int(pve.param2.get());
            pkg.write_int(pve.param4.get());
            pkg.write_int(pve.want_try_again.get());
            // `WriteString(null)` writes an empty string
            pkg.write_string(pve.pic.borrow().as_deref().unwrap_or(""));
            self.send_to_all(&mut pkg);
        }
    }
    /// C#: PVEGame.cs:1889
    pub fn send_mission_try_again(&self) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::GAME_MISSION_TRY_AGAIN.0 as u8);
        pkg.write_int(self.pve.want_try_again.get());
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1897
    pub fn send_object_focus(&self, m_helper: &Rc<dyn PhysObj>, p1: i32, p2: i32, p3: i32) {
        let a: Rc<dyn IAction> = crate::actions::focus_action::FocusAction::new(m_helper, p1, p2, p3);
        self.add_action(&a);
    }
    /// C#: PVEGame.cs:1902
    pub fn send_player_info_in_game(&self, game: &Rc<BaseGame>, gp: &Rc<dyn GamePlayer>, p: &Rc<Player>) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.param2 = self.life_time();
        pkg.write_byte(ETankCmdType::PLAY_INFO_IN_GAME.0 as u8);
        pkg.write_int(gp.zone_id());
        pkg.write_int(gp.player_character().id.get());
        pkg.write_int(p.team());
        pkg.write_int(p.id());
        pkg.write_int(p.max_blood.get());
        pkg.write_bool(p.ready.get());
        game.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1918
    pub fn send_players_picture(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool) {
        self.method_47(living, type_, state);
    }
    /// C#: PVEGame.cs:1923
    pub fn send_play_sound(&self, play_str: &str) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::PLAY_SOUND.0 as u8);
        pkg.write_string(play_str);
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1931 (internal)
    pub fn send_show_cards(&self) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(ETankCmdType::SHOW_CARDS.0 as u8);
        let mut val = 0;
        let mut list: Vec<i32> = Vec::new();
        let cards = self.cards.borrow().clone();
        for i in 0..cards.len() {
            if cards[i] == 0 {
                list.push(i as i32);
                val += 1;
            }
        }
        let mut template_id = 0;
        let mut count = 0;
        pkg.write_int(val);
        let id = self.mission_info_ref().id;
        for &num6 in list.iter() {
            let list2 = DropInventory::copy_system_drop(id, list.len() as i32);
            for item in list2.iter() {
                template_id = item.template_id();
                count = item.count.get();
            }
            pkg.write_byte(num6 as u8);
            pkg.write_int(template_id);
            pkg.write_int(count);
        }
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1967
    pub fn send_update_ui_data(&self) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(104);
        let mai = self.mai();
        // log.ErrorFormat("game ai script {0} error:{1}", "m_missionAI.UpdateUIData()", ex) on error
        let val = try_catch(|| mai.update_ui_data()).unwrap_or(0);
        pkg.write_int(self.turn_index.get());
        pkg.write_int(val);
        pkg.write_int(self.pve.param1.get());
        pkg.write_int(self.pve.param3.get());
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:1987
    pub fn setup_missions(&self, mission_ids: &str) {
        if !mission_ids.is_empty() {
            let mut key = 0;
            for s in mission_ids.split(',') {
                key += 1;
                let id = s.trim().parse::<i32>().unwrap_or_else(|_| panic!("FormatException: '{}' is not a valid int", s));
                let mission_info = MissionInfoMgr::get_mission_info(id);
                if !self.pve.misssions.borrow_mut().try_add(key, mission_info) {
                    panic!("ArgumentException: An item with the same key has already been added. Key: {}", key);
                }
            }
        }
    }
    /// C#: PVEGame.cs:2003
    pub fn show_dragon_lair_card(&self) {
        if self.game_state() != EGameState::ALLSessionStopped || !self.pve.is_win.get() {
            return;
        }
        for player in self.get_all_fight_players() {
            if player.is_active() && player.can_take_out.get() > 0 {
                let can_take_out = player.can_take_out.get();
                for _ in 0..can_take_out {
                    self.take_card(&player);
                }
            }
        }
        self.send_show_cards();
    }
    /// C#: PVEGame.cs:2024
    pub fn is_can_prepare_game_over(&self) -> bool {
        // `Map == null` / `Map.Info == null`: never null in the port
        let id = self.map().info().id;
        id == 1166 || id == 1207 || id == 1209 || id == 1216
    }
    /// C#: PVEGame.cs:2032 (`StartGame`; PVPGame has its own)
    pub fn pve_start_game(&self) {
        if self.game_state() != EGameState::Loading {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::GameStart);
        self.send_sync_life_time();
        pve.total_kill_count.set(0);
        pve.total_npc_grade.set(0.0);
        pve.total_npc_experience.set(0.0);
        self.total_hurt.set(0);
        pve.boss_card_count.set(0);
        *pve.boss_cards.borrow_mut() = None;
        let all_fight_players = self.get_all_fighting_players();
        *pve.map_pos.borrow_mut() = Some(MapMgr::get_pve_map_random_pos(self.map().info().id).expect("NullReferenceException: MapPoint").clone());
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(99);
        pkg.write_int(all_fight_players.len() as i32);
        for player2 in all_fight_players.iter() {
            if !player2.is_living() {
                let l: Rc<dyn LivingObj> = player2.clone();
                self.add_living(&l);
            }
            player2.reset();
            let player_point = {
                let mut mp = pve.map_pos.borrow_mut();
                self.get_player_point_map(mp.as_mut().unwrap(), player2.team())
            };
            player2.set_xy_point(player_point);
            let phy: Rc<dyn PhysObj> = player2.clone();
            self.map().add_physical(&phy);
            player2.start_moving();
            player2.start_game();
            pkg.write_int(player2.id());
            pkg.write_int(player2.x());
            pkg.write_int(player2.y());
            if player_point.x < 600 {
                player2.set_direction(1);
            } else {
                player2.set_direction(-1);
            }
            pkg.write_int(player2.direction());
            pkg.write_int(player2.blood());
            pkg.write_int(player2.max_blood.get());
            pkg.write_int(player2.team());
            pkg.write_int(player2.weapon().expect("NullReferenceException: Weapon").refinery_level());
            pkg.write_int(50);
            pkg.write_int(player2.dander());
            let detail = player2.player_detail();
            let fight_buffs = detail.fight_buffs();
            pkg.write_int(fight_buffs.len() as i32);
            for fight_buff in fight_buffs.iter() {
                pkg.write_int(fight_buff.type_.get());
                pkg.write_int(fight_buff.value.get());
            }
            pkg.write_int(0);
            pkg.write_bool(player2.is_frost());
            pkg.write_bool(player2.is_hide());
            pkg.write_bool(player2.is_no_hole());
            pkg.write_bool(false);
            pkg.write_int(0);
        }
        pkg.write_datetime(&clock::now());
        self.send_to_all(&mut pkg);
        let mai = self.mai();
        let _ = try_catch(|| mai.on_prepare_start_game());
        self.send_update_ui_data();
        self.wait_time(self.player_count() * 2500 + 1000);
        self.on_game_started();
    }
    /// C#: PVEGame.cs:2114 (`StartLoading`; PVPGame has its own)
    pub fn pve_start_loading(&self) {
        if self.game_state() == EGameState::SessionPrepared {
            self.game_state.set(EGameState::Loading);
            self.set_m_turn_index(0);
            self.send_mission_info();
            self.send_start_loading(60);
            // ally bots have nothing to load
            for bot in self.get_all_fight_players().into_iter().filter(|p| p.is_auto_bot()) {
                bot.loading_process.set(100);
                let mut loaded = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
                loaded.write_byte(ETankCmdType::LOAD.0 as u8);
                loaded.write_int(100);
                loaded.write_int(bot.player_detail().zone_id());
                loaded.write_int(bot.player_detail().player_character().id.get());
                self.send_to_all(&mut loaded);
            }
            self.vane_loading();
            let a: Rc<dyn IAction> = crate::actions::wait_player_loading_action::WaitPlayerLoadingAction::new(&self.me(), 61000);
            self.add_action(&a);
        }
    }
    /// C#: PVEGame.cs:2138 (override of PVPGame/AbstractGame.Stop)
    pub fn pve_stop(&self) {
        if self.game_state() != EGameState::ALLSessionStopped {
            return;
        }
        let pve = &self.pve;
        self.game_state.set(EGameState::Stopped);
        let all_fight_players = self.get_all_fight_players();
        if pve.is_win.get() {
            for player in all_fight_players.iter() {
                if player.is_active() && player.can_take_out.get() > 0 {
                    player.has_payment_take_card.set(true);
                    let can_take_out = player.can_take_out.get();
                    for _ in 0..can_take_out {
                        self.take_card(player);
                    }
                }
            }
            if self.room_type() == ERoomType::Dungeon {
                self.send_show_cards();
            }
            if self.room_type() == ERoomType::Dungeon {
                for item in all_fight_players.iter() {
                    item.player_detail().set_pve_permission(self.info_ref().id, self.get_next_hard_level(pve.hard_level.get()));
                }
            }
        }
        let next_mission = self.misssions_contains(1 + pve.session_id.get());
        for p in all_fight_players.iter() {
            p.player_detail().reset_room(pve.is_win.get(), if next_mission { "True" } else { "False" });
        }
        self.players.borrow_mut().clear();
        self.on_game_stopped();
    }
    /// C#: PVEGame.cs:2184 (override of AbstractGame.StopTimeOut)
    pub fn pve_stop_time_out(&self) {
        self.game_state.set(EGameState::Stopped);
        let all_fight_players = self.get_all_fight_players();
        let next_mission = self.misssions_contains(1 + self.pve.session_id.get());
        for p in all_fight_players.iter() {
            p.player_detail().reset_room(self.pve.is_win.get(), if next_mission { "True" } else { "False" });
        }
        self.players.borrow_mut().clear();
        self.on_game_stopped();
    }
    /// C#: PVEGame.cs:2200 (override of BaseGame.TakeCard(Player))
    pub fn pve_take_card(&self, player: &Rc<Player>) -> bool {
        let mut index = 0;
        let cards = self.cards.borrow().clone();
        for i in 0..cards.len() {
            if cards[i] == 0 {
                index = i as i32;
                break;
            }
        }
        self.take_card_index(player, index, true)
    }
    /// C#: PVEGame.cs:2214 (override of BaseGame.TakeCard(Player, int, bool))
    pub fn pve_take_card_index(&self, player: &Rc<Player>, index: i32, is_auto: bool) -> bool {
        let detail = player.player_detail();
        if player.can_take_out.get() == 0 {
            detail.add_log("PVE", "Error No. 1");
            return false;
        }
        let len = self.cards.borrow().len() as i32;
        // C# quirk: `index > Cards.Length` lets index == Length through, and Cards[index] then throws.
        if !player.is_active() || index < 0 || index > len || player.finish_take_card.get() || self.cards.borrow()[index as usize] > 0 {
            detail.add_log("PVE", "Error No. 2");
            return false;
        }
        let (mut gold, mut money, mut gift_token, mut medal, mut honor, mut hard_currency, mut token, mut dragon_token, mut magic_stone_point) = (0, 0, 0, 0, 0, 0, 0, 0, 0);
        let mut template_id = 0;
        let mut count = 0;
        let mut list: Vec<Rc<ItemInfo>> = Vec::new();
        let take_card_id = self.pve.take_card_id.get();
        let id = if take_card_id == 0 { self.mission_info_ref().id } else { take_card_id };
        if DropInventory::copy_drop(id, 1, &mut list) {
            for info in list.iter() {
                ShopMgr::find_special_item_info(info, &mut gold, &mut money, &mut gift_token, &mut medal, &mut honor, &mut hard_currency, &mut token, &mut dragon_token, &mut magic_stone_point);
                if info.template_id() > 0 {
                    template_id = info.template_id();
                    count = info.count.get();
                    detail.add_template(info, EBageType::TempBag, info.count.get(), EGameView::dungeonTypeGet);
                }
                if info.is_tips.get() {
                    let mission_name = self.mission_info_ref().name.clone();
                    let nick = detail.player_character().nick_name.borrow().clone();
                    detail.pve_reward_notice(&format!("[{}] Chúc mừng người chơi [{}] tại phó bản {} nhận được vật phẩm {} x{}. ", detail.zone_name(), nick, mission_name, info.template_id(), info.count.get()), info.item_id.get(), info.template_id());
                    detail.add_log("TakeCard PVE: ", &format!("MissionName: {}|Name: {}|Count: {}", mission_name, info.name(), info.count.get()));
                }
            }
            detail.add_gold(gold);
            detail.add_money(money);
            let pc = detail.player_character();
            detail.log_add_money(AddMoneyType::Award, AddMoneyType::Award_TakeCard, pc.id.get(), money, pc.money.get());
            detail.add_gift_token(gift_token);
            detail.add_honor(honor);
            if template_id == 0 && gold > 0 {
                template_id = -100;
                count = gold;
            }
        }
        if self.room_type() == ERoomType::Dungeon {
            player.can_take_out.set(player.can_take_out.get() - 1);
            if player.can_take_out.get() == 0 {
                player.finish_take_card.set(true);
            }
        } else {
            player.finish_take_card.set(true);
        }
        self.cards.borrow_mut()[index as usize] = 1;
        self.send_game_player_take_card(player, is_auto, index, template_id, count);
        true
    }
    /// C#: PVEGame.cs:2288
    pub fn send_play_background_sound(&self, is_play: bool) {
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as u8 as i16);
        pkg.write_byte(71);
        pkg.write_bool(is_play);
        self.send_to_all(&mut pkg);
    }
    /// C#: PVEGame.cs:2296
    pub fn change_target(&self, id: i32) {
        self.send_game_change_target(id);
    }
    /// C#: PVEGame.cs:2300 `SendGameFocus(Physics p, int delay, int finishTime)`
    pub fn send_game_focus_phys(&self, p: &Rc<dyn PhysObj>, delay: i32, finish_time: i32) {
        let a: Rc<dyn IAction> = crate::actions::focus_action::FocusAction::new(p, 1, delay, finish_time);
        self.add_action(&a);
    }
    /// C#: PVEGame.cs:2305
    pub fn reset_for_try(&self) {
        self.set_m_turn_index(0);
        for all_fight_player in self.get_all_fight_players() {
            all_fight_player.ready.set(true);
        }
        self.game_state.set(EGameState::TryAgain);
    }
    /// C#: PVEGame.cs:2315 (internal)
    pub fn on_take_damage(&self) {
        let mai = self.mai();
        let _ = try_catch(|| mai.on_take_damage());
    }
    /// C#: PVEGame.cs:2327 (internal)
    pub fn on_moving(&self) {
        let mai = self.mai();
        let _ = try_catch(|| mai.on_moving());
    }
}

/// `double.ToString()` in a StringBuilder (.NET "R"-style shortest round-trip; integers print without ".0").
fn net_double(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{ABrainData, ScriptInstance};
    use crate::mgr::leak;

    thread_local! {
        static LOG: RefCell<Vec<String>> = RefCell::new(Vec::new());
    }

    #[derive(Default)]
    struct TestBrain {
        data: ABrainData,
    }
    impl ABrain for TestBrain {
        fn brain(&self) -> &ABrainData {
            &self.data
        }
        fn on_created(&self) {
            let body = self.body().expect("Body set before OnCreated");
            let game = self.game().expect("Game set before OnCreated");
            LOG.with(|l| l.borrow_mut().push(format!("created {} pve={}", body.living().name(), game.is_pve_game())));
        }
        fn on_die(&self) {
            LOG.with(|l| l.borrow_mut().push("die".to_string()));
        }
    }

    fn test_brain() -> ScriptInstance {
        ScriptInstance::Brain(Rc::new(TestBrain::default()))
    }

    fn pve_game() -> Rc<BaseGame> {
        let map = Map::new(leak(MapInfo::default()), Some(Tile::new(vec![0; 101 * 600], 800, 600, true)), None);
        let info = leak(PveInfo { simple_game_script: Some("Test.UnknownGameScript".to_string()), ..Default::default() });
        BaseGame::new_pve(1, 1, Some(info), &[], map, ERoomType::Dungeon, EGameType::Boss, 0, EHardLevel::Easy, 0)
    }

    #[test]
    fn script_registry_lookup() {
        script_mgr::register("Test.Registry.Brain", test_brain);
        assert!(script_mgr::create_instance(Some("Test.Registry.Brain")).and_then(|s| s.as_brain()).is_some());
        // registered as a brain: `as APVEGameControl` is null
        assert!(script_mgr::create_instance(Some("Test.Registry.Brain")).and_then(|s| s.as_game_control()).is_none());
        assert!(script_mgr::create_instance(Some("Test.Registry.Missing")).is_none());
        assert!(std::panic::catch_unwind(|| script_mgr::create_instance(Some(""))).is_err());
        assert!(std::panic::catch_unwind(|| script_mgr::create_instance(None)).is_err());
    }

    #[test]
    fn pve_game_npc_and_objects() {
        script_mgr::register("Test.Npc.Brain", test_brain);
        let game = pve_game();
        assert!(game.is_pve_game() && !game.is_pvp_game());
        assert!(game.game_ai().is_some() && game.mission_ai().is_some());

        let npc_info = leak(NpcInfo { id: 4, name: "Bia".to_string(), script: "Test.Npc.Brain".to_string(), blood: 500, camp: 2, level: 7, ..Default::default() });
        let npc = SimpleNpc::new(game.next_physical_id(), &game, Some(npc_info), 0, -1, "stand");
        npc.set_config(game.base_living_config());
        npc.reset();
        assert_eq!(npc.living().type_(), ELivingType::SimpleNpc);
        assert_eq!(npc.blood(), 500);
        assert_eq!(npc.grade.get(), 7);
        assert!(npc.living().npc_info().is_none(), "Living.NpcInfo stays null");
        assert_eq!(npc.npc_info().id, 4);
        let l: Rc<dyn LivingObj> = npc.clone();
        game.add_living(&l);
        assert!(l.as_simple_npc().is_some() && l.as_simple_boss().is_none());
        assert_eq!(game.get_living_camp(&l), 2);
        assert_eq!(game.pve_get_npc_living_with_id(4).len(), 1);
        npc.die();
        assert!(!npc.is_living());
        LOG.with(|log| assert_eq!(*log.borrow(), vec!["created Bia pve=true".to_string(), "die".to_string()]));

        // unknown brain script: SimpleBrain fallback
        let boss_info = leak(NpcInfo { id: 5, script: "Test.Missing".to_string(), blood: 1000, delay: 3, ..Default::default() });
        let boss = SimpleBoss::new_wing(game.next_physical_id(), &game, Some(boss_info), 1, 1);
        assert!(boss.as_simple_boss().is_some() && boss.as_simple_wing_boss().is_some());
        assert_eq!(boss.living().type_(), ELivingType::SimpleBoss);

        // PhysicalObj.Type is virtual
        let layer: Rc<dyn PhysicalObject> = game.createlayer(10, 20, "top", "m", "a", 1, 0);
        let gate: Rc<dyn PhysicalObject> = game.create_transmission_gate(1, 2, "t", "m", "a", 1, 1);
        let ball: Rc<dyn PhysicalObject> = game.create_ball(5, 5, "s1");
        let bx: Rc<dyn PhysicalObject> = GameBox::new(99, "1", None, 1);
        assert_eq!((layer.type_(), gate.type_(), ball.type_(), bx.type_()), (2, 3, 0, 1));
        assert_eq!(layer.phy_bring_to_front(), 1);
        assert_eq!(game.temp_ball.borrow().len(), 1);
    }

    /// 800x600 map whose rows y >= 400 are solid ground.
    fn ground_map() -> Rc<Map> {
        let bw = 800 / 8 + 1;
        let mut data = vec![0u8; bw * 600];
        for b in data[bw * 400..].iter_mut() {
            *b = 0xFF;
        }
        Map::new(leak(MapInfo::default()), Some(Tile::new(data, 800, 600, true)), None)
    }

    fn run_actions(game: &Rc<BaseGame>) {
        let start = crate::clock::ticks();
        let mut tick = start;
        while !game.actions.borrow().is_empty() {
            tick += 1000;
            assert!(tick - start < 1_000_000, "actions never finish");
            game.update(tick);
        }
    }

    #[test]
    fn pve_game_prepare_and_sessions_with_simple_controls() {
        let game = pve_game();
        // unknown game script: SimplePVEGameControl / SimpleMissionControl fallbacks
        assert!(game.game_ai().is_some() && game.mission_ai().is_some());
        assert_eq!(game.game_state(), EGameState::Inited);
        // no players: PVEGame.Prepare stops the game
        game.prepare();
        assert_eq!(game.game_state(), EGameState::Stopped);

        // session 1: a mission whose script is not registered (no players: the Simple fallback)
        let mission = leak(MissionInfo { id: 7, script: "Test.Missing.Mission".to_string(), delay: 11, total_count: 3, total_turn: 9, param1: 4, ..Default::default() });
        assert!(game.pve.misssions.borrow_mut().try_add(1, Some(mission)));
        assert!(game.pve.misssions.borrow_mut().try_add(2, None));
        game.game_state.set(EGameState::Prepared);
        game.prepare_new_session();
        assert_eq!(game.game_state(), EGameState::SessionPrepared);
        assert_eq!(game.pve.session_id.get(), 1);
        assert_eq!(game.mission_info().map(|m| m.id), Some(7));
        assert_eq!((game.pve.pve_game_delay.get(), game.pve.total_count.get(), game.pve.total_turn.get()), (11, 3, 9));
        assert!(game.mission_ai().is_some());
        // PVEGame.StartLoading through the dispatching BaseGame name (VaneLoading reads WindMgr)
        if crate::mgr::wind_mgr::WIND_MGR.try_get().is_none() {
            crate::mgr::wind_mgr::WIND_MGR.set(NetDict::new());
        }
        game.start_loading();
        assert_eq!(game.game_state(), EGameState::Loading);

        // session 2: a null MissionInfo ends every session
        game.game_state.set(EGameState::GameOver);
        game.prepare_new_session();
        assert_eq!(game.game_state(), EGameState::ALLSessionStopped);
        assert!(game.mission_info().is_none());
        // session 3: no entry -> KeyNotFoundException
        game.game_state.set(EGameState::GameOver);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.prepare_new_session())).is_err());
    }

    #[test]
    fn npc_move_to_and_beat_on_a_test_map() {
        let map = ground_map();
        let info = leak(PveInfo { simple_game_script: Some("Test.UnknownGameScript".to_string()), ..Default::default() });
        let game = BaseGame::new_pve(2, 2, Some(info), &[], map, ERoomType::Dungeon, EGameType::Boss, 0, EHardLevel::Easy, 0);
        let npc_info = leak(NpcInfo { id: 41, script: "Test.Missing".to_string(), blood: 1000, base_damage: 300, ..Default::default() });
        let mk = |x: i32| {
            let npc = SimpleNpc::new(game.next_physical_id(), &game, Some(npc_info), 0, 1, "stand");
            npc.set_config(game.base_living_config());
            npc.reset();
            npc.set_xy(x, 399);
            let l: Rc<dyn LivingObj> = npc.clone();
            game.add_living(&l);
            npc
        };
        let walker = mk(100);
        let target = mk(400);
        assert_eq!(game.find_all_npc().len(), 2);
        assert_eq!(game.get_lived_npcs(41).len(), 2);
        assert_eq!(game.get_fight_football_livings().len(), 2);

        // MoveTo walks the ground path; LivingMoveToAction places it on the last point
        assert!(walker.move_to(300, 399, "walk", 0));
        run_actions(&game);
        // C#: the walk steps speed * StepX (3 * 3) px and stops on the first step past x: 100 + 23 * 9
        assert_eq!(walker.x(), 307);
        assert_eq!(walker.direction(), 1);
        // standing still: no path
        assert!(!walker.move_to(307, walker.y(), "walk", 0));

        // Beat: out of reach -> false; in reach -> LivingBeatAction damages the target
        walker.living().max_beat_dis.set(50);
        let t: Rc<dyn LivingObj> = target.clone();
        assert!(!walker.beat(Some(&t), "beat", 0, 0, 0));
        walker.living().max_beat_dis.set(200);
        let before = target.blood();
        // CurrentDamagePlus / CurrentShootMinus are 0 until Living.PrepareNewTurn sets them to 1
        assert_eq!(walker.make_damage(&t), 0);
        walker.prepare_new_turn();
        assert!(walker.make_damage(&t) > 0);
        assert!(walker.beat(Some(&t), "beat", 0, 0, 0));
        run_actions(&game);
        assert!(target.blood() < before, "beat took no blood ({} -> {})", before, target.blood());
        // a dead target is skipped
        target.die();
        assert!(!walker.beat(Some(&t), "beat", 0, 0, 0));
        assert_eq!(game.get_died_npc_count(), 1);
        assert_eq!(game.get_lived_npcs(41).len(), 1);
        // ClearAllChildByID: every m_livings element is a SimpleNpc here
        game.clear_all_child_by_id(41);
        assert_eq!(game.find_all_npc().len(), 1, "only the living one is removed");
    }
}
