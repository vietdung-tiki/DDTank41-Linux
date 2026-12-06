//! C#: Game.Logic/Actions/CheckPVPGameStateAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/CheckPVPGameStateAction.cs:6 `class CheckPVPGameStateAction : IAction`
pub struct CheckPVPGameStateAction {
    /// C#: 10 m_isFinished
    pub is_finished: Cell<bool>,
    /// C#: 12 m_tick
    pub tick: Cell<i64>,
}

impl CheckPVPGameStateAction {
    /// C#: Actions/CheckPVPGameStateAction.cs:14 (constructor)
    pub fn new(delay: i32) -> Rc<Self> {
        // C#: m_tick += TickHelper.GetTickCount() + delay (the field starts at 0)
        Rc::new(CheckPVPGameStateAction { is_finished: Cell::new(false), tick: Cell::new(0i64 + (clock::ticks() + delay as i64)) })
    }
}

impl IAction for CheckPVPGameStateAction {
    /// C#: Actions/CheckPVPGameStateAction.cs:19
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        if self.tick.get() > tick {
            return;
        }
        // `game as PVPGame`: always non-null in Fighting (the game is a BattleGame)
        let pvp = game;
        match game.game_state() {
            EGameState::Inited => {
                pvp.prepare();
            }
            EGameState::Prepared => {
                pvp.start_loading();
            }
            EGameState::Loading => {
                if pvp.is_all_complete() {
                    pvp.start_game();
                }
            }
            EGameState::Playing => {
                let cur = pvp.current_player();
                if cur.is_none() || !cur.as_ref().unwrap().is_attacking() {
                    if pvp.turn_index() >= 100 && pvp.room_type() == ERoomType::Match {
                        pvp.game_over();
                    }
                    if pvp.can_game_over() {
                        pvp.game_over();
                    } else {
                        pvp.next_turn();
                    }
                }
            }
            EGameState::GameOver => {
                pvp.stop();
            }
            _ => {}
        }
        self.is_finished.set(true);
    }
    /// C#: Actions/CheckPVPGameStateAction.cs:67
    fn is_finished(&self, _tick: i64) -> bool {
        self.is_finished.get()
    }
}

// C#: Actions/CheckPVPGameStateAction.cs:8 static ILog log: not ported (logging / Random -> crate::rnd)
