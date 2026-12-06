//! C#: Game.Logic/Actions/WaitPlayerLoadingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/WaitPlayerLoadingAction.cs:6 `class WaitPlayerLoadingAction : IAction`
pub struct WaitPlayerLoadingAction {
    /// C#: 8 m_time
    pub time: Cell<i64>,
    /// C#: 10 m_isFinished
    pub is_finished: Cell<bool>,
}

impl WaitPlayerLoadingAction {
    /// C#: Actions/WaitPlayerLoadingAction.cs:12 (constructor)
    pub fn new(game: &Rc<BaseGame>, max_time: i32) -> Rc<Self> {
        let me = Rc::new(WaitPlayerLoadingAction { time: Cell::new(clock::ticks() + max_time as i64), is_finished: Cell::new(false) });
        let m = me.clone();
        game.game_started.add(HandlerKey::of(&*me, "game_GameStarted"), move |g: &Rc<BaseGame>| m.game_game_started(g));
        me
    }
    /// C#: Actions/WaitPlayerLoadingAction.cs:18 (private)
    pub fn game_game_started(&self, game: &Rc<BaseGame>) {
        game.game_started.remove(HandlerKey::of(self, "game_GameStarted"));
        self.is_finished.set(true);
    }
}

impl IAction for WaitPlayerLoadingAction {
    /// C#: Actions/WaitPlayerLoadingAction.cs:24
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        if self.is_finished.get() || tick <= self.time.get() || game.game_state() != EGameState::Loading {
            return;
        }
        if game.game_state() == EGameState::Loading {
            let player = game.get_all_fight_players();
            for p in player.iter() {
                if p.loading_process() < 100 {
                    game.send_player_remove(p);
                    game.remove_player(&p.player_detail(), false);
                }
            }
            game.check_state(0);
        }
        self.is_finished.set(true);
    }
    /// C#: Actions/WaitPlayerLoadingAction.cs:46
    fn is_finished(&self, _tick: i64) -> bool {
        self.is_finished.get()
    }
}
