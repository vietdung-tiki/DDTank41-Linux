//! C#: Game.Logic/PVEGame.cs (class PVEGame : BaseGame).
//!
//! A PVEGame is a [`BaseGame`] built by [`BaseGame::new_pve`]: `is_pve == true` and PVEGame's
//! instance fields in `game.pve` ([`PveGameData`]). Phase 6b-2 ports the fields, properties, the
//! constructor and the object factories (CreateNpc/CreateBoss/Createlayer/...); every other PVEGame
//! method is declared below as a `todo!("6b-3: PVEGame.cs:LINE")` stub with its final signature.
//!
//! Naming: PVEGame methods whose name already exists on BaseGame (because PVPGame has a method of
//! the same name, or because it is a virtual that PVEGame overrides) get a `pve_` prefix
//! (`pve_next_turn`, `pve_stop`, `pve_add_living`, ...). The virtual dispatch of the public
//! BaseGame names (`stop`, `check_state`, `add_living`, `remove_player`, ...) to these overrides when
//! `is_pve_game()` is wired in 6b-3.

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
    pub map_pos: Cell<Option<&'static MapPoint>>,
    /// C#: PVEGame.cs:63 Misssions
    pub misssions: RefCell<NetDict<i32, &'static MissionInfo>>,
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
    pub fn map_pos(&self) -> Option<&'static MapPoint> { self.pve.map_pos.get() }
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

    // ---------------------------------------------------------------- 6b-3 (declared, not ported)

    /// C#: PVEGame.cs:290 (override of AbstractGame.AddPlayer(IGamePlayer))
    pub fn pve_add_player(&self, gp: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        todo!("6b-3: PVEGame.cs:290")
    }
    /// C#: PVEGame.cs:367 (private)
    pub fn pve_calculate_experience(&self, p: &Rc<Player>) -> i32 {
        todo!("6b-3: PVEGame.cs:367")
    }
    /// C#: PVEGame.cs:406 (private)
    pub fn calculate_hit_rate(&self, hit_target_count: i32, shoot_count: i32) -> i32 {
        todo!("6b-3: PVEGame.cs:406")
    }
    /// C#: PVEGame.cs:416 (private)
    pub fn calculate_score(&self, p: &Rc<Player>) -> i32 {
        todo!("6b-3: PVEGame.cs:416")
    }
    /// C#: PVEGame.cs:426 (override of AbstractGame.CanAddPlayer)
    pub fn pve_can_add_player(&self) -> bool {
        todo!("6b-3: PVEGame.cs:426")
    }
    /// C#: PVEGame.cs:434
    pub fn pve_can_game_over(&self) -> bool {
        todo!("6b-3: PVEGame.cs:434")
    }
    /// C#: PVEGame.cs:496
    pub fn can_start_new_session(&self) -> bool {
        todo!("6b-3: PVEGame.cs:496")
    }
    /// C#: PVEGame.cs:505
    pub fn can_stop_game(&self) {
        todo!("6b-3: PVEGame.cs:505")
    }
    /// C#: PVEGame.cs:525
    pub fn is_show_large_cards(&self) -> bool {
        todo!("6b-3: PVEGame.cs:525")
    }
    /// C#: PVEGame.cs:538 `SetupStyle()`
    pub fn setup_style(&self) {
        todo!("6b-3: PVEGame.cs:538")
    }
    /// C#: PVEGame.cs:543 (internal) `SetupStyle(int ID)`
    pub fn setup_style_id(&self, id: i32) {
        todo!("6b-3: PVEGame.cs:543")
    }
    /// C#: PVEGame.cs:572
    pub fn gulu_olympics(&self, style: &str, place: i32) -> String {
        todo!("6b-3: PVEGame.cs:572")
    }
    /// C#: PVEGame.cs:591
    pub fn clear_mission_data(&self) {
        todo!("6b-3: PVEGame.cs:591")
    }
    /// C#: PVEGame.cs:735 (override of BaseGame.CheckState)
    pub fn pve_check_state(&self, delay: i32) {
        todo!("6b-3: PVEGame.cs:735")
    }
    /// C#: PVEGame.cs:740 (protected override of AbstractGame.Dispose(bool))
    pub fn pve_dispose_disposing(&self, disposing: bool) {
        todo!("6b-3: PVEGame.cs:740")
    }
    /// C#: PVEGame.cs:765
    pub fn do_other(&self) {
        todo!("6b-3: PVEGame.cs:765")
    }
    /// C#: PVEGame.cs:777
    pub fn pve_game_over(&self) {
        todo!("6b-3: PVEGame.cs:777")
    }
    /// C#: PVEGame.cs:931
    pub fn is_labyrinth(&self) -> bool {
        todo!("6b-3: PVEGame.cs:931")
    }
    /// C#: PVEGame.cs:936
    pub fn prepare_fighting_livings(&self) {
        todo!("6b-3: PVEGame.cs:936")
    }
    /// C#: PVEGame.cs:954
    pub fn game_over_all_session(&self) {
        todo!("6b-3: PVEGame.cs:954")
    }
    /// C#: PVEGame.cs:1023 (private)
    pub fn labyrinth_award(&self, string_1: &str) -> bool {
        todo!("6b-3: PVEGame.cs:1023")
    }
    /// C#: PVEGame.cs:1045
    pub fn game_over_movie(&self) {
        todo!("6b-3: PVEGame.cs:1045")
    }
    /// C#: PVEGame.cs:1152
    pub fn enter_next_floor(&self) {
        todo!("6b-3: PVEGame.cs:1152")
    }
    /// C#: PVEGame.cs:1223
    pub fn has_next_session(&self) -> bool {
        todo!("6b-3: PVEGame.cs:1223")
    }
    /// C#: PVEGame.cs:1236
    pub fn is_all_ready(&self) -> bool {
        todo!("6b-3: PVEGame.cs:1236")
    }
    /// C#: PVEGame.cs:1258 (internal)
    pub fn method_67(&self) {
        todo!("6b-3: PVEGame.cs:1258")
    }
    /// C#: PVEGame.cs:1270
    pub fn load_npc_game_over_resources(&self, npc_ids: &[i32]) {
        todo!("6b-3: PVEGame.cs:1270")
    }
    /// C#: PVEGame.cs:1290
    pub fn load_resources(&self, npc_ids: &[i32]) {
        todo!("6b-3: PVEGame.cs:1290")
    }
    /// C#: PVEGame.cs:1310 (override of BaseGame.MinusDelays)
    pub fn pve_minus_delays(&self, lowest_delay: i32) {
        todo!("6b-3: PVEGame.cs:1310")
    }
    /// C#: PVEGame.cs:1320 (override of AbstractGame.MissionStart)
    pub fn pve_mission_start(&self, host: &Rc<dyn GamePlayer>) {
        todo!("6b-3: PVEGame.cs:1320")
    }
    /// C#: PVEGame.cs:1333
    pub fn config_living_say_rule(&self) {
        todo!("6b-3: PVEGame.cs:1333")
    }
    /// C#: PVEGame.cs:1366
    pub fn find_turn_npc_rank(&self) -> i32 {
        todo!("6b-3: PVEGame.cs:1366")
    }
    /// C#: PVEGame.cs:1381
    pub fn general_command(&self, packet: &mut Packet) {
        todo!("6b-3: PVEGame.cs:1381")
    }
    /// C#: PVEGame.cs:1397
    pub fn pve_next_turn(&self) {
        todo!("6b-3: PVEGame.cs:1397")
    }
    /// C#: PVEGame.cs:1510
    pub fn show_big_box(&self) {
        todo!("6b-3: PVEGame.cs:1510")
    }
    /// C#: PVEGame.cs:1532 (internal)
    pub fn on_shooted(&self) {
        todo!("6b-3: PVEGame.cs:1532")
    }
    /// C#: PVEGame.cs:1544 (internal)
    pub fn on_calculate_point(&self, point: i32, is_double: bool) {
        todo!("6b-3: PVEGame.cs:1544")
    }
    /// C#: PVEGame.cs:1556
    pub fn pve_prepare(&self) {
        todo!("6b-3: PVEGame.cs:1556")
    }
    /// C#: PVEGame.cs:1579
    pub fn prepare_new_game(&self) {
        todo!("6b-3: PVEGame.cs:1579")
    }
    /// C#: PVEGame.cs:1606
    pub fn waiting_game_state(&self) {
        todo!("6b-3: PVEGame.cs:1606")
    }
    /// C#: PVEGame.cs:1621
    pub fn prepare_game_over(&self) {
        todo!("6b-3: PVEGame.cs:1621")
    }
    /// C#: PVEGame.cs:1637
    pub fn prepare_new_session(&self) {
        todo!("6b-3: PVEGame.cs:1637")
    }
    /// C#: PVEGame.cs:1697 (override of BaseGame.RemovePlayer)
    pub fn pve_remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        todo!("6b-3: PVEGame.cs:1697")
    }
    /// C#: PVEGame.cs:1729 (private)
    pub fn send_create_game_to_single(&self, game: &Rc<BaseGame>, game_player: &Rc<dyn GamePlayer>) {
        todo!("6b-3: PVEGame.cs:1729")
    }
    /// C#: PVEGame.cs:1797 (FocusFreeAction)
    pub fn send_free_focus(&self, x: i32, y: i32, type_: i32, delay: i32, finish_time: i32) {
        todo!("6b-3: PVEGame.cs:1797")
    }
    /// C#: PVEGame.cs:1810 `SendGameFocus(int x, int y, int type, int delay, int finishTime)`
    pub fn send_game_focus(&self, x: i32, y: i32, type_: i32, delay: i32, finish_time: i32) {
        todo!("6b-3: PVEGame.cs:1810")
    }
    /// C#: PVEGame.cs:1816 (FocusAction)
    pub fn send_game_object_focus(&self, type_: i32, name: &str, delay: i32, finish_time: i32) {
        todo!("6b-3: PVEGame.cs:1816")
    }
    /// C#: PVEGame.cs:1847
    pub fn send_load_resource(&self, loading_file_infos: &[LoadingFileInfo]) {
        todo!("6b-3: PVEGame.cs:1847")
    }
    /// C#: PVEGame.cs:1865
    pub fn send_mission_info(&self) {
        todo!("6b-3: PVEGame.cs:1865")
    }
    /// C#: PVEGame.cs:1889
    pub fn send_mission_try_again(&self) {
        todo!("6b-3: PVEGame.cs:1889")
    }
    /// C#: PVEGame.cs:1897
    pub fn send_object_focus(&self, m_helper: &Rc<dyn PhysObj>, p1: i32, p2: i32, p3: i32) {
        todo!("6b-3: PVEGame.cs:1897")
    }
    /// C#: PVEGame.cs:1902
    pub fn send_player_info_in_game(&self, game: &Rc<BaseGame>, gp: &Rc<dyn GamePlayer>, p: &Rc<Player>) {
        todo!("6b-3: PVEGame.cs:1902")
    }
    /// C#: PVEGame.cs:1918
    pub fn send_players_picture(&self, living: &Rc<dyn LivingObj>, type_: i32, state: bool) {
        todo!("6b-3: PVEGame.cs:1918")
    }
    /// C#: PVEGame.cs:1923
    pub fn send_play_sound(&self, play_str: &str) {
        todo!("6b-3: PVEGame.cs:1923")
    }
    /// C#: PVEGame.cs:1931 (internal)
    pub fn send_show_cards(&self) {
        todo!("6b-3: PVEGame.cs:1931")
    }
    /// C#: PVEGame.cs:1967
    pub fn send_update_ui_data(&self) {
        todo!("6b-3: PVEGame.cs:1967")
    }
    /// C#: PVEGame.cs:1987
    pub fn setup_missions(&self, mission_ids: &str) {
        todo!("6b-3: PVEGame.cs:1987")
    }
    /// C#: PVEGame.cs:2003
    pub fn show_dragon_lair_card(&self) {
        todo!("6b-3: PVEGame.cs:2003")
    }
    /// C#: PVEGame.cs:2024
    pub fn is_can_prepare_game_over(&self) -> bool {
        todo!("6b-3: PVEGame.cs:2024")
    }
    /// C#: PVEGame.cs:2032
    pub fn pve_start_game(&self) {
        todo!("6b-3: PVEGame.cs:2032")
    }
    /// C#: PVEGame.cs:2114
    pub fn pve_start_loading(&self) {
        todo!("6b-3: PVEGame.cs:2114")
    }
    /// C#: PVEGame.cs:2138 (override of PVPGame/AbstractGame.Stop)
    pub fn pve_stop(&self) {
        todo!("6b-3: PVEGame.cs:2138")
    }
    /// C#: PVEGame.cs:2184 (override of AbstractGame.StopTimeOut)
    pub fn pve_stop_time_out(&self) {
        todo!("6b-3: PVEGame.cs:2184")
    }
    /// C#: PVEGame.cs:2200 (override of BaseGame.TakeCard(Player))
    pub fn pve_take_card(&self, player: &Rc<Player>) -> bool {
        todo!("6b-3: PVEGame.cs:2200")
    }
    /// C#: PVEGame.cs:2214 (override of BaseGame.TakeCard(Player, int, bool))
    pub fn pve_take_card_index(&self, player: &Rc<Player>, index: i32, is_auto: bool) -> bool {
        todo!("6b-3: PVEGame.cs:2214")
    }
    /// C#: PVEGame.cs:2288
    pub fn send_play_background_sound(&self, is_play: bool) {
        todo!("6b-3: PVEGame.cs:2288")
    }
    /// C#: PVEGame.cs:2296
    pub fn change_target(&self, id: i32) {
        todo!("6b-3: PVEGame.cs:2296")
    }
    /// C#: PVEGame.cs:2300 `SendGameFocus(Physics p, int delay, int finishTime)`
    pub fn send_game_focus_phys(&self, p: &Rc<dyn PhysObj>, delay: i32, finish_time: i32) {
        todo!("6b-3: PVEGame.cs:2300")
    }
    /// C#: PVEGame.cs:2305
    pub fn reset_for_try(&self) {
        todo!("6b-3: PVEGame.cs:2305")
    }
    /// C#: PVEGame.cs:2315 (internal)
    pub fn on_take_damage(&self) {
        todo!("6b-3: PVEGame.cs:2315")
    }
    /// C#: PVEGame.cs:2327 (internal)
    pub fn on_moving(&self) {
        todo!("6b-3: PVEGame.cs:2327")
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
}
