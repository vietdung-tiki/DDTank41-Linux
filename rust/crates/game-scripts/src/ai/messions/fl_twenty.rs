//! C#: GameServerScript/AI/Messions/FLSS102.cs, FLNS112.cs, FLHS122.cs (complete): the missions of
//! FightLab 1001 "Cách đánh góc 20" (easy / normal / hard). The three classes are the same code
//! except for four constants, kept in [`Variant`]:
//!
//! | | FLSS102 | FLNS112 | FLHS122 |
//! |---|---|---|---|
//! | `isCreateNpcFirst` initial value | true | false (default) | false (default) |
//! | `needHitCount` | 3 | 6 | 9 |
//! | `Random.Next(3, max)` of OnPrepareNewGame | 10 | 20 | 20 |
//! | `SetMap` of OnPrepareNewSession | 1133 | 1134 | 1134 |
//!
//! FLSS102 also overrides OnStartGame with `base.OnStartGame()` (empty), FLNS112 / FLHS122 too: no
//! difference. Line numbers below are FLSS102.cs's.

use game_logic::actions::living_call_function_action::LivingCallFunctionAction;
use game_logic::ai::{AMissionControl, AMissionControlData, ScriptInstance};
use game_logic::prelude::*;

/// The constants that differ between the three classes.
#[derive(Clone, Copy)]
pub struct Variant {
    pub is_create_npc_first: bool,
    pub need_hit_count: i32,
    pub random_max: i32,
    pub map_id: i32,
}

pub const FLSS102: Variant = Variant { is_create_npc_first: true, need_hit_count: 3, random_max: 10, map_id: 1133 };
pub const FLNS112: Variant = Variant { is_create_npc_first: false, need_hit_count: 6, random_max: 20, map_id: 1134 };
pub const FLHS122: Variant = Variant { is_create_npc_first: false, need_hit_count: 9, random_max: 20, map_id: 1134 };

/// `class FLSS102 : AMissionControl` (and FLNS112 / FLHS122).
pub struct FlTwenty {
    data: AMissionControlData,
    me: Weak<FlTwenty>,
    v: Variant,
    /// C#: FLSS102.cs:12 someNpc
    some_npc: RefCell<Option<Rc<SimpleNpc>>>,
    /// C#: FLSS102.cs:14 isBeginHit
    is_begin_hit: Cell<bool>,
    /// C#: FLSS102.cs:16 isCreateNpcFirst
    is_create_npc_first: Cell<bool>,
    /// C#: FLSS102.cs:18 createNpcCount
    create_npc_count: Cell<i32>,
    /// C#: FLSS102.cs:20 hitCount
    hit_count: Cell<i32>,
    /// C#: FLSS102.cs:24 currTurnID
    curr_turn_id: Cell<i32>,
    /// C#: FLSS102.cs:30 createNpcX (new int[10])
    create_npc_x: RefCell<[i32; 10]>,
}

/// C#: FLSS102.cs:26 redNpcID
const RED_NPC_ID: i32 = 4;
/// C#: FLSS102.cs:28 maxTurnSize
const MAX_TURN_SIZE: i32 = 10;

impl FlTwenty {
    pub fn new(v: Variant) -> Rc<FlTwenty> {
        Rc::new_cyclic(|me| FlTwenty {
            data: AMissionControlData::default(),
            me: me.clone(),
            v,
            some_npc: RefCell::new(None),
            is_begin_hit: Cell::new(false),
            is_create_npc_first: Cell::new(v.is_create_npc_first),
            create_npc_count: Cell::new(0),
            hit_count: Cell::new(0),
            curr_turn_id: Cell::new(0),
            create_npc_x: RefCell::new([0; 10]),
        })
    }

    fn game_(&self) -> Rc<BaseGame> {
        self.game().unwrap_or_else(|| panic!("NullReferenceException: base.Game"))
    }

    /// C#: FLSS102.cs:102
    pub fn skip(&self) {
        let p = self.game_().current_player().unwrap_or_else(|| panic!("NullReferenceException: base.Game.CurrentPlayer"));
        p.skip(0);
    }

    /// C#: FLSS102.cs:107
    pub fn create_npc(&self) {
        if self.create_npc_count.get() <= MAX_TURN_SIZE {
            let game = self.game_();
            if self.is_create_npc_first.get() {
                let npc = game.create_npc_dir_config(RED_NPC_ID, 1075, 515, 2, -1, Some(game.base_living_config()));
                npc.living().config().is_turn.set(false);
                *self.some_npc.borrow_mut() = Some(npc);
                self.is_create_npc_first.set(false);
                game.wait_time(0);
            } else {
                let i = self.curr_turn_id.get();
                let x = *self.create_npc_x.borrow().get(i as usize).unwrap_or_else(|| panic!("IndexOutOfRangeException: createNpcX[{i}]"));
                let npc = game.create_npc_dir_config(RED_NPC_ID, x, 515, 2, -1, Some(game.base_living_config()));
                npc.living().config().is_turn.set(false);
                *self.some_npc.borrow_mut() = Some(npc);
                self.create_npc_count.set(self.create_npc_count.get() + 1);
                self.curr_turn_id.set(self.curr_turn_id.get() + 1);
                game.wait_time(0);
            }
        }
    }

    /// C#: FLSS102.cs:129
    pub fn kill_npc(&self) {
        let npc = self.some_npc.borrow().clone();
        if let Some(npc) = npc {
            if npc.is_living() {
                let l: Rc<dyn LivingObj> = npc;
                self.game_().remove_living_obj(&l, true);
                *self.some_npc.borrow_mut() = None;
            }
        }
    }

    /// C#: FLSS102.cs:138
    pub fn reset(&self) {
        self.curr_turn_id.set(0);
        self.hit_count.set(0);
        self.create_npc_count.set(0);
        self.is_create_npc_first.set(true);
        self.is_begin_hit.set(false);
    }

    /// hitCount (the script's state, for tests).
    pub fn hit_count(&self) -> i32 {
        self.hit_count.get()
    }

    /// createNpcCount (for tests).
    pub fn create_npc_count(&self) -> i32 {
        self.create_npc_count.get()
    }

    /// someNpc (for tests).
    pub fn some_npc(&self) -> Option<Rc<SimpleNpc>> {
        self.some_npc.borrow().clone()
    }

    /// createNpcX (for tests).
    pub fn create_npc_x(&self) -> [i32; 10] {
        *self.create_npc_x.borrow()
    }
}

impl AMissionControl for FlTwenty {
    fn mission(&self) -> &AMissionControlData {
        &self.data
    }

    /// C#: FLSS102.cs:32 (`base.CalculateScoreGrade(score)` returns 0, no side effect)
    fn calculate_score_grade(&self, score: i32) -> i32 {
        if score > 1870 {
            return 3;
        }
        if score > 1825 {
            return 2;
        }
        if score > 1780 {
            return 1;
        }
        0
    }

    /// C#: FLSS102.cs:50 (`base.OnStartGame()` only)
    fn on_start_game(&self) {}

    /// C#: FLSS102.cs:55
    fn on_prepare_new_game(&self) {
        let mut num = -1;
        let mut num2;
        for i in 0..MAX_TURN_SIZE as usize {
            loop {
                num2 = rnd::next_range(3, self.v.random_max);
                self.create_npc_x.borrow_mut()[i] = (num2 + 1) * 100 + 75;
                if num2 != num {
                    break;
                }
            }
            num = num2;
        }
    }

    /// C#: FLSS102.cs:72
    fn on_begin_new_turn(&self) {
        if self.is_begin_hit.get() {
            self.kill_npc();
            self.create_npc();
        }
    }

    /// C#: FLSS102.cs:82
    fn on_general_command(&self, packet: &mut Packet) {
        match packet.read_int().expect("ReadInt past the packet end") {
            0 => self.create_npc(),
            1 => {
                self.is_begin_hit.set(false);
                self.reset();
                self.kill_npc();
            }
            2 => {
                self.is_begin_hit.set(true);
                *self.some_npc.borrow_mut() = None;
                let me = self.me.clone();
                let skip: LivingCallBack = Rc::new(move || {
                    if let Some(me) = me.upgrade() {
                        me.skip();
                    }
                });
                let action: Rc<dyn IAction> = LivingCallFunctionAction::new_opt(None, skip, 4000);
                self.game_().add_action(&action);
            }
            _ => {}
        }
    }

    /// C#: FLSS102.cs:147
    fn on_prepare_new_session(&self) {
        let npc_ids = [RED_NPC_ID];
        let npc_ids2 = [RED_NPC_ID, RED_NPC_ID, RED_NPC_ID];
        let game = self.game_();
        game.load_resources(&npc_ids);
        game.load_npc_game_over_resources(&npc_ids2);
        game.set_map(self.v.map_id);
    }

    /// C#: FLSS102.cs:157
    fn on_new_turn_started(&self) {
        let game = self.game_();
        if let Some(current) = game.current_living() {
            // `((Player)base.Game.CurrentLiving).Seal((Player)base.Game.CurrentLiving, 0, 0)`
            let p = current.as_player().unwrap_or_else(|| panic!("InvalidCastException: CurrentLiving is not a Player"));
            p.seal_player(&p, 0, 0);
        }
    }

    /// C#: FLSS102.cs:166
    fn can_game_over(&self) -> bool {
        let dead = self.some_npc.borrow().as_ref().is_some_and(|n| !n.is_living());
        if self.is_begin_hit.get() && dead {
            self.hit_count.set(self.hit_count.get() + 1);
        }
        let game = self.game_();
        if self.hit_count.get() >= self.v.need_hit_count {
            game.pve.is_win.set(true);
            return true;
        }
        if self.create_npc_count.get() == MAX_TURN_SIZE {
            if self.hit_count.get() >= self.v.need_hit_count {
                game.pve.is_win.set(true);
            } else {
                game.pve.is_win.set(false);
            }
            return true;
        }
        false
    }

    /// C#: FLSS102.cs:192
    fn update_ui_data(&self) -> i32 {
        self.game_().pve.param1.set(self.create_npc_count.get());
        self.hit_count.get()
    }

    /// C#: FLSS102.cs:198 (`base.OnGameOver(); new List<LoadingFileInfo>();`: nothing)
    fn on_game_over(&self) {}
}

/// `new FLSS102()`.
pub fn flss102() -> ScriptInstance {
    ScriptInstance::MissionControl(FlTwenty::new(FLSS102))
}

/// `new FLNS112()`.
pub fn flns112() -> ScriptInstance {
    ScriptInstance::MissionControl(FlTwenty::new(FLNS112))
}

/// `new FLHS122()`.
pub fn flhs122() -> ScriptInstance {
    ScriptInstance::MissionControl(FlTwenty::new(FLHS122))
}
