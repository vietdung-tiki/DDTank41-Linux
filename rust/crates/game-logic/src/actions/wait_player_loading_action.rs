//! C#: Game.Logic/Actions/WaitPlayerLoadingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/WaitPlayerLoadingAction.cs:6 `class WaitPlayerLoadingAction : IAction`
pub struct WaitPlayerLoadingAction {
    /// C#: 8 m_time
    pub time: Cell<i64>,
    /// C#: 10 m_isFinished
    pub is_finished: Cell<bool>,
    /// Rust only: the latest a slow but still loading player is waited for (`m_time` when there is no grace).
    pub hard_end: Cell<i64>,
    /// Rust only: the loading progress of the players not at 100 yet, summed at the last deadline.
    pub last_progress: Cell<i32>,
}

/// Rust only: PvP gives 20 s to load, which a phone loading 8 players' outfits can miss while still
/// loading (it was dropped at the end, "kicked while loading"). At the deadline, if a player still
/// loading has gone further since the last check, wait `GRACE_STEP` more, up to `GRACE_END` after the
/// start. A player stuck at the same progress is still dropped on time. The client gives up by itself
/// after 64 s (RoomLoadingView).
const GRACE_STEP: i64 = 5000;
const GRACE_END: i64 = 60000;

impl WaitPlayerLoadingAction {
    /// C#: Actions/WaitPlayerLoadingAction.cs:12 (constructor)
    pub fn new(game: &Rc<BaseGame>, max_time: i32) -> Rc<Self> {
        let now = clock::ticks();
        let time = now + max_time as i64;
        let me = Rc::new(WaitPlayerLoadingAction {
            time: Cell::new(time),
            is_finished: Cell::new(false),
            hard_end: Cell::new(time.max(now + GRACE_END)),
            last_progress: Cell::new(0),
        });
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
            let progress: i32 = player.iter().filter(|p| p.loading_process() < 100).map(|p| p.loading_process()).sum();
            if progress > self.last_progress.get() && tick < self.hard_end.get() {
                self.last_progress.set(progress);
                self.time.set((tick + GRACE_STEP).min(self.hard_end.get()));
                return;
            }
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
