//! C#: Game.Logic/Actions/PlayerSpeedMultAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/PlayerSpeedMultAction.cs:7 `class PlayerSpeedMultAction : BaseAction`
pub struct PlayerSpeedMultAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_target
    pub target: Cell<Point>,
    /// C#: 10 m_player
    pub player: RefCell<Option<Rc<Player>>>,
    /// C#: 11 m_v
    pub v: Cell<Point>,
    /// C#: 12 m_isSend
    pub is_send: Cell<bool>,
}

impl PlayerSpeedMultAction {
    /// C#: Actions/PlayerSpeedMultAction.cs:14 (constructor)
    pub fn new(player: &Rc<Player>, target: Point, delay: i32) -> Rc<Self> {
        let v = Point::new(target.x - player.x(), target.y - player.y());
        // C# quirk: `m_v.Normalize(20)` returns a new Point that is discarded
        let _ = v.normalize(20);
        Rc::new(PlayerSpeedMultAction {
            base: BaseActionData::new_finish(0, delay),
            target: Cell::new(target),
            player: RefCell::new(Some(player.clone())),
            v: Cell::new(v),
            is_send: Cell::new(false),
        })
    }
}

impl IAction for PlayerSpeedMultAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for PlayerSpeedMultAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/PlayerSpeedMultAction.cs:23 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let player = self.player.borrow().clone().expect("null: m_player");
        let target = self.target.get();
        let v = self.v.get();
        if !self.is_send.get() {
            self.is_send.set(true);
            player.speed_mult_x(18);
            // (byte)(m_v.X > 0 ? 1 : -1)
            let dir: u8 = if v.x > 0 { 1i32 as u8 } else { -1i32 as u8 };
            game.send_player_move6(&player, 4, target.x, target.y, dir, player.is_living());
        }
        if target.distance_xy(player.x(), player.y()) > 20.0 {
            player.set_xy(player.x() + v.x, player.y() + v.y);
        } else {
            player.set_xy(target.x, target.y);
            self.base.finish(tick);
        }
    }
}
