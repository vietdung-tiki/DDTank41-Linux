//! FightLab 1001 "Cách đánh góc 20" (easy, mission 102) without a database: the PVEGame with one
//! fake player, driven from Prepare to Loading, then the FLSS102 mission commands.

use std::sync::Once;

use game_logic::mgr::leak;
use game_logic::mgr::map_mgr::{MapMgrData, MapTemplate, MAP_MGR};
use game_logic::mgr::wind_mgr::WIND_MGR;
use game_logic::prelude::*;
use game_scripts::ai::messions::fl_twenty::FlTwenty;

/// A player that records what the game sends it.
struct Fake {
    character: Rc<PlayerInfo>,
    sent: RefCell<Vec<Packet>>,
    game_player_id: Cell<i32>,
    game_id: Cell<i32>,
    viewer: Cell<bool>,
}

impl Fake {
    fn new(id: i32) -> Rc<Fake> {
        let c = PlayerInfo::default();
        c.id.set(id);
        *c.nick_name.borrow_mut() = format!("p{id}");
        c.grade.set(20);
        c.hp.set(1000);
        Rc::new(Fake { character: Rc::new(c), sent: RefCell::new(Vec::new()), game_player_id: Cell::new(0), game_id: Cell::new(0), viewer: Cell::new(false) })
    }
    /// The GAME_CMD sub-codes sent so far.
    fn cmds(&self) -> Vec<u8> {
        self.sent
            .borrow()
            .iter()
            .filter(|p| p.code == 91)
            .map(|p| {
                let mut p = p.clone();
                p.set_offset(ddt_core::packet::HDR_SIZE);
                p.read_byte().unwrap()
            })
            .collect()
    }
}

#[allow(unused_variables)]
impl GamePlayer for Fake {
    fn as_any(&self) -> &dyn Any { self }
    fn is_viewer(&self) -> bool { self.viewer.get() }
    fn set_is_viewer(&self, value: bool) { self.viewer.set(value) }
    fn all_world_dame_boss(&self) -> i64 { 0 }
    fn can_use_prop(&self) -> bool { true }
    fn set_can_use_prop(&self, value: bool) {}
    fn can_x2_exp(&self) -> bool { false }
    fn set_can_x2_exp(&self, value: bool) {}
    fn can_x3_exp(&self) -> bool { false }
    fn set_can_x3_exp(&self, value: bool) {}
    fn equip_effect(&self) -> Vec<i32> { Vec::new() }
    fn fight_buffs(&self) -> Vec<Rc<BufferInfo>> { Vec::new() }
    fn card_buff(&self) -> Vec<i32> { Vec::new() }
    fn game_player_id(&self) -> i32 { self.game_player_id.get() }
    fn set_game_player_id(&self, value: i32) { self.game_player_id.set(value) }
    fn healstone(&self) -> Option<Rc<ItemInfo>> { None }
    fn main_weapon(&self) -> Option<Rc<ItemInfo>> { None }
    fn match_info(&self) -> Option<Rc<UserMatchInfo>> { Some(Rc::new(UserMatchInfo::default())) }
    fn pet(&self) -> Option<Rc<UsersPetInfo>> { None }
    fn player_character(&self) -> Rc<PlayerInfo> { self.character.clone() }
    fn process_labyrinth_award(&self) -> String { String::new() }
    fn set_process_labyrinth_award(&self, value: &str) {}
    fn second_weapon(&self) -> Option<Rc<ItemInfo>> { None }
    fn server_id(&self) -> i32 { 0 }
    fn set_server_id(&self, value: i32) {}
    fn worldboss_bood(&self) -> i64 { 0 }
    fn zone_id(&self) -> i32 { 4 }
    fn zone_name(&self) -> String { "test".into() }
    fn gp_add_plus(&self) -> f64 { 1.0 }
    fn set_gp_add_plus(&self, value: f64) {}
    fn offer_add_plus(&self) -> f64 { 1.0 }
    fn set_offer_add_plus(&self, value: f64) {}
    fn gp_apprentice_online(&self) -> f64 { 0.0 }
    fn set_gp_apprentice_online(&self, value: f64) {}
    fn gp_apprentice_team(&self) -> f64 { 0.0 }
    fn set_gp_apprentice_team(&self, value: f64) {}
    fn gp_spouse_team(&self) -> f64 { 0.0 }
    fn set_gp_spouse_team(&self, value: f64) {}
    fn is_account_limit(&self) -> bool { false }
    fn set_is_account_limit(&self, value: bool) {}
    fn current_enemy_id(&self) -> i32 { 0 }
    fn set_current_enemy_id(&self, value: i32) {}
    fn game_id(&self) -> i32 { self.game_id.get() }
    fn set_game_id(&self, value: i32) { self.game_id.set(value) }
    fn add_gold(&self, value: i32) -> i32 { value }
    fn add_gp(&self, gp: i32) -> i32 { gp }
    fn add_gift_token(&self, value: i32) -> i32 { value }
    fn add_money(&self, value: i32) -> i32 { value }
    fn add_money_igrone_all(&self, value: i32, igrone_all: bool) -> i32 { value }
    fn add_offer(&self, value: i32) -> i32 { value }
    fn add_riches_offer(&self, value: i32) -> i32 { value }
    fn add_rob_riches(&self, value: i32) -> i32 { value }
    fn add_template(&self, clone_item: &Rc<ItemInfo>, bag_type: EBageType, count: i32, game_view: EGameView) -> bool { true }
    fn clear_fight_bag(&self) -> bool { true }
    fn clear_fight_buff_one_match(&self) {}
    fn clear_temp_bag(&self) -> bool { true }
    fn consortia_fight(&self, consortia_win: i32, consortia_lose: i32, players: &NetDict<i32, Rc<Player>>, room_type: ERoomType, game_class: EGameType, total_kill_health: i32, count: i32) -> i32 { 0 }
    fn disconnect(&self) {}
    fn update_rest_count(&self) {}
    fn get_base_attack(&self) -> f64 { 100.0 }
    fn get_base_blood(&self) -> f64 { 1000.0 }
    fn get_base_defence(&self) -> f64 { 100.0 }
    fn log_add_money(&self, master_type: AddMoneyType, son_type: AddMoneyType, user_id: i32, moneys: i32, spare_money: i32) {}
    fn on_game_over(&self, game: &Rc<BaseGame>, is_win: bool, gain_gp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32) {}
    fn on_killing_boss(&self, game: &Rc<BaseGame>, npc: &'static NpcInfo, damage: i32) {}
    fn on_killing_living(&self, game: &Rc<BaseGame>, type_: i32, id: i32, is_living: bool, demage: i32) {}
    fn on_mission_over(&self, game: &Rc<BaseGame>, is_win: bool, mission_id: i32, turn_num: i32) {}
    fn remove_gold(&self, value: i32) -> i32 { value }
    fn remove_gp(&self, gp: i32) -> i32 { gp }
    fn remove_gift_token(&self, value: i32) -> i32 { value }
    fn remove_healstone(&self) -> bool { false }
    fn remove_medal(&self, value: i32) -> i32 { value }
    fn remove_money(&self, value: i32) -> i32 { value }
    fn remove_offer(&self, value: i32) -> i32 { value }
    fn send_consortia_fight(&self, consortia_id: i32, riches: i32, msg: &str) {}
    fn set_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool { true }
    fn is_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool { true }
    fn send_hide_message(&self, msg: &str) {}
    fn send_insufficient_money(&self, type_: i32) {}
    fn send_message(&self, msg: &str) {}
    fn send_tcp(&self, pkg: &mut Packet) { self.sent.borrow_mut().push(pkg.clone()) }
    fn update_barrier(&self, barrier: i32, pic: &str) {}
    fn update_pve_result(&self, type_: &str, value: i32, is_win: bool) {}
    fn use_prop_item(&self, game: &Rc<BaseGame>, bag: i32, place: i32, template_id: i32, is_living: bool) -> bool { false }
    fn set_fight_lab_permission(&self, copy_id: i32, hard_level: EHardLevel, mission_id: i32) -> bool { true }
    fn is_fight_lab_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool { true }
    fn pve_reward_notice(&self, msg: &str, item_id: i32, template_id: i32) {}
    fn add_log(&self, type_: &str, content: &str) {}
    fn use_pay_buff(&self, type_: BuffType) -> bool { false }
    fn update_labyrinth(&self, current_floor: i32, m_mission_info_id: i32, big_award: bool) {}
    fn out_labyrinth(&self, is_win: bool) {}
    fn add_elite_score(&self, value: i32) -> i32 { value }
    fn remove_elite_score(&self, value: i32) -> i32 { value }
    fn send_win_elite_champion(&self) {}
    fn reset_room(&self, is_win: bool, parram: &str) {}
    fn update_public_player(&self, temp_style: &str) {}
    fn add_damage_scores(&self, value: i32) -> i32 { value }
    fn add_honor(&self, value: i32) -> i32 { value }
    fn add_prestige(&self, is_win: bool, room_type: ERoomType) {}
}

/// An 2000x1000 map whose rows y >= 600 are solid ground.
fn ground_tile() -> Tile {
    let (w, h) = (2000usize, 1000usize);
    let bw = w / 8 + 1;
    let mut data = vec![0u8; bw * h];
    for b in data[bw * 600..].iter_mut() {
        *b = 0xFF;
    }
    Tile::new(data, w as i32, h as i32, true)
}

/// The managers the game reads, from the DB rows of pve_info 1001, mission_info 102 and
/// npc_info 4 (2026-12-17).
fn setup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        game_scripts::register_all();
        let mut missions = NetDict::new();
        missions.insert(102, leak(MissionInfo { id: 102, name: "Góc 20 độ dễ".into(), total_count: 3, total_turn: 12, script: "GameServerScript.AI.Messions.FLSS102".into(), success: "Hạ Bia".into(), failure: "Vượt quá turn.".into(), description: "Hạ Bia".into(), increment_delay: 2400, delay: 0, title: "TURN,Hạ Bia".into(), param1: -1, param2: -1, try_again: false, try_again_cost: 0, ..MissionInfo::default() }));
        MissionInfoMgr::install(missions);
        let mut npcs = NetDict::new();
        npcs.insert(4, leak(NpcInfo { id: 4, name: "Bia".into(), level: 1, camp: 2, type_: 1, x: -16, y: -45, width: 34, height: 48, blood: 100, base_damage: 100, agility: 100, lucky: 100, model_id: "game.living.Living140".into(), resources_path: "image/game/living/Living140.swf".into(), experience: 500, delay: 2400, script: "GameServerScript.AI.NPC.NullAi".into(), ..NpcInfo::default() }));
        NPCInfoMgr::install(npcs);
        let mut map_infos = NetDict::new();
        map_infos.insert(1133, MapTemplate { info: leak(MapInfo { id: 1133, ..MapInfo::default() }), layer1: Some(ground_tile()), layer2: None });
        let mut maps = NetDict::new();
        maps.insert(1133, leak(MapPoint { pos_x: vec![Point::new(300, 500), Point::new(400, 500)], pos_x1: vec![Point::new(1500, 500)] }));
        MAP_MGR.set(MapMgrData { map_infos, maps, server_map: NetDict::new() });
        if WIND_MGR.try_get().is_none() {
            WIND_MGR.set(NetDict::new());
        }
    });
}

fn pve_info() -> &'static PveInfo {
    leak(PveInfo {
        id: 1001,
        name: "Cách đánh góc 20".into(),
        type_: 5,
        simple_game_script: Some("GameServerScript.AI.Game.FightLabTwentySimple".into()),
        normal_game_script: Some("GameServerScript.AI.Game.FightLabTwentyNormal".into()),
        hard_game_script: Some("GameServerScript.AI.Game.FightLabTwentyHard".into()),
        terror_game_script: Some(String::new()),
        pic: "1073".into(),
        ..PveInfo::default()
    })
}

fn run_until(game: &Rc<BaseGame>, tick: &mut i64, done: impl Fn(&BaseGame) -> bool) {
    for _ in 0..200 {
        if done(game) {
            return;
        }
        *tick += 100;
        game.update(*tick);
    }
    panic!("state {:?} never reached the expected one", game.game_state());
}

#[test]
fn fight_lab_1001_simple_prepare_to_loading_and_mission_commands() {
    setup();
    rnd::seed(1001);
    let fake = Fake::new(7);
    let gp: Rc<dyn GamePlayer> = fake.clone();
    // GameMgr.StartPVEGame passes a null map: SetMap of the mission sets it
    let placeholder = Map::null_map();
    let game = BaseGame::new_pve(1, 1, Some(pve_info()), &[gp.clone()], placeholder, ERoomType::FightLab, EGameType::FightLab, 3, EHardLevel::Simple, 1);
    // FightLabTwentySimple.OnCreated: SetupMissions("102"), TotalMissionCount = 1
    assert_eq!(game.pve.total_mission_count.get(), 1);
    assert!(game.misssions_contains(1));

    let mut tick = clock::ticks();
    game.prepare();
    assert_eq!(game.game_state(), EGameState::Prepared);
    // FightLabTwentySimple.OnPrepated: SessionId = 0 (the ctor had set currentFloor - 1 = 0)
    assert_eq!(game.pve.session_id.get(), 0);
    run_until(&game, &mut tick, |g| g.game_state() == EGameState::SessionPrepared);
    assert_eq!(game.pve.session_id.get(), 1);
    assert_eq!(game.mission_info().map(|m| m.id), Some(102));
    // FLSS102.OnPrepareNewSession: SetMap(1133)
    assert_eq!(game.map().info().id, 1133);
    let mission = game.mission_ai().unwrap();
    let fl = (mission.as_ref() as &dyn Any).downcast_ref::<FlTwenty>().expect("FLSS102 is the mission script");

    // StartGameMissionAction: Game.MissionStart(room.Host)
    game.mission_start(&gp);
    run_until(&game, &mut tick, |g| g.game_state() == EGameState::Loading);
    let cmds = fake.cmds();
    // the mission info (113) and the start loading (103)
    assert!(cmds.contains(&(ETankCmdType::GAME_LOAD.0 as u8)) && cmds.contains(&(ETankCmdType::GAME_MISSION_INFO.0 as u8)), "packets: {cmds:?}");

    // FLSS102.OnPrepareNewGame: ten positions, Next(3, 10), no two equal neighbours
    mission.on_prepare_new_game();
    let xs = fl.create_npc_x();
    for w in xs.windows(2) {
        assert_ne!(w[0], w[1]);
    }
    for x in xs {
        assert!((475..=1075).contains(&x) && (x - 75) % 100 == 0, "x = {x}");
    }

    // OnGeneralCommand(0): the first target at 1075 (isCreateNpcFirst), NullAi brain, IsTurn false
    let mut p = Packet::new(91);
    p.write_int(0);
    p.set_offset(ddt_core::packet::HDR_SIZE);
    mission.on_general_command(&mut p);
    let npc = fl.some_npc().expect("someNpc");
    assert_eq!((npc.x(), npc.y()), (1075, 515));
    assert!(!npc.living().config().is_turn.get());
    assert_eq!(npc.npc_info().id, 4);
    assert_eq!(fl.create_npc_count(), 0);
    // NullAi.OnBeginNewTurn
    let body: Rc<dyn LivingObj> = npc.clone();
    body.living().current_damage_plus.set(0.0);
    let brain = npc.abrain.borrow().clone();
    assert!((brain.as_ref() as &dyn Any).is::<game_scripts::ai::npc::null_ai::NullAi>());
    brain.on_begin_new_turn();
    assert_eq!(body.living().current_damage_plus.get(), 1.0);

    // nothing hit yet
    assert!(!mission.can_game_over());
    assert_eq!(mission.update_ui_data(), 0);

    // OnGeneralCommand(1): Reset + KillNpc
    let mut p = Packet::new(91);
    p.write_int(1);
    p.set_offset(ddt_core::packet::HDR_SIZE);
    mission.on_general_command(&mut p);
    assert!(fl.some_npc().is_none());
    // RemoveLiving takes it off the map (it stays IsLiving) and tells the client (REMOVE_LIVING)
    let phy: Rc<dyn PhysObj> = npc.clone();
    assert!(!game.map().objects.borrow().contains(&PhysRef(phy)));

    // after Reset isCreateNpcFirst is true again; the targets after the first walk createNpcX
    mission.on_general_command(&mut {
        let mut p = Packet::new(91);
        p.write_int(0);
        p.set_offset(ddt_core::packet::HDR_SIZE);
        p
    });
    mission.on_general_command(&mut {
        let mut p = Packet::new(91);
        p.write_int(0);
        p.set_offset(ddt_core::packet::HDR_SIZE);
        p
    });
    assert_eq!(fl.some_npc().unwrap().x(), xs[0]);
    assert_eq!(fl.create_npc_count(), 1);
    // UpdateUIData: Param1 = createNpcCount
    mission.update_ui_data();
    assert_eq!(game.pve.param1.get(), 1);
}

#[test]
fn every_fight_lab_1001_script_is_registered() {
    setup();
    for name in game_scripts::REGISTERED {
        assert!(script_mgr::is_registered(name), "{name}");
    }
    let s = script_mgr::create_instance(Some("GameServerScript.AI.Messions.FLNS112")).and_then(|s| s.as_mission_control()).unwrap();
    assert_eq!(s.calculate_score_grade(1871), 3);
    assert!(script_mgr::create_instance(Some("GameServerScript.AI.NPC.NullAi")).and_then(|s| s.as_brain()).is_some());
    assert!(script_mgr::create_instance(Some("GameServerScript.AI.Game.FightLabTwentyHard")).and_then(|s| s.as_game_control()).is_some());
}
