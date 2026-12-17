//! C#: Game.Logic/Actions/CheckPVEGameStateAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/CheckPVEGameStateAction.cs:3 `class CheckPVEGameStateAction : IAction`
pub struct CheckPVEGameStateAction {
    /// C#: 5 m_time
    pub time: Cell<i64>,
    /// C#: 7 m_isFinished
    pub is_finished: Cell<bool>,
}

impl CheckPVEGameStateAction {
    /// C#: Actions/CheckPVEGameStateAction.cs:9 (constructor)
    pub fn new(delay: i32) -> Rc<Self> {
        Rc::new(CheckPVEGameStateAction { time: Cell::new(clock::ticks() + delay as i64), is_finished: Cell::new(false) })
    }
}

impl IAction for CheckPVEGameStateAction {
    /// C#: Actions/CheckPVEGameStateAction.cs:15
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        if self.time.get() > tick || game.get_wait_timer() >= tick {
            return;
        }
        // `game as PVEGame`
        if game.is_pve_game() {
            let pve = game;
            match pve.game_state() {
                EGameState::Inited => {
                    pve.pve_prepare();
                }
                EGameState::Prepared => {
                    pve.prepare_new_session();
                }
                EGameState::Loading => {
                    if pve.is_all_complete() {
                        pve.pve_start_game();
                    } else {
                        game.wait_time(1000);
                    }
                }
                EGameState::GameStart => {
                    if game.room_type() == ERoomType::FightLab {
                        if game.current_action_count.get() <= 1 {
                            pve.prepare_fighting_livings();
                        }
                    } else {
                        pve.prepare_new_game();
                    }
                }
                EGameState::Playing => {
                    let cur = pve.current_living();
                    if (cur.is_some() && cur.as_ref().unwrap().living().is_attacking()) || game.current_action_count.get() > 1 {
                        // break
                    } else if pve.pve_can_game_over() {
                        if pve.is_labyrinth() && pve.pve.can_enter_gate.get() {
                            pve.game_over_movie();
                        } else if pve.current_action_count.get() <= 1 {
                            if !pve.is_can_prepare_game_over() {
                                pve.pve_game_over();
                            } else {
                                pve.prepare_game_over();
                            }
                        }
                    } else if pve.game_state_modify() == EGameState::Waiting {
                        pve.waiting_game_state();
                    } else {
                        pve.pve_next_turn();
                    }
                }
                EGameState::Waiting => {
                    pve.waiting_game_state();
                }
                EGameState::PrepareGameOver => {
                    if pve.pve.can_end_game.get() {
                        pve.pve_game_over();
                    } else {
                        pve.prepare_game_over();
                    }
                }
                EGameState::GameOver => {
                    if !pve.has_next_session() {
                        pve.game_over_all_session();
                    } else {
                        pve.prepare_new_session();
                    }
                }
                EGameState::SessionPrepared => {
                    if pve.can_start_new_session() {
                        pve.setup_style();
                        pve.pve_start_loading();
                    } else {
                        game.wait_time(1000);
                    }
                }
                EGameState::ALLSessionStopped => {
                    let want_try_again = pve.pve.want_try_again.get();
                    if pve.player_count() == 0 || want_try_again == 0 {
                        pve.pve_stop();
                    } else if want_try_again == 1 {
                        pve.show_dragon_lair_card();
                        pve.prepare_new_session();
                    } else if want_try_again == 2 {
                        pve.pve.session_id.set(pve.pve.session_id.get() - 1);
                        pve.prepare_new_session();
                    } else {
                        game.wait_time(1000);
                    }
                }
                _ => {}
            }
        }
        self.is_finished.set(true);
    }
    /// C#: Actions/CheckPVEGameStateAction.cs:142
    fn is_finished(&self, _tick: i64) -> bool {
        self.is_finished.get()
    }
}
