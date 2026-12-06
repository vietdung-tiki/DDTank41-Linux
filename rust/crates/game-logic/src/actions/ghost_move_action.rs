//! C#: Game.Logic/Actions/GhostMoveAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/GhostMoveAction.cs:7 `class GhostMoveAction : BaseAction`
pub struct GhostMoveAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_target
    pub target: Cell<Point>,
    /// C#: 11 m_player
    pub player: RefCell<Option<Rc<Player>>>,
    /// C#: 13 m_v
    pub v: Cell<Point>,
    /// C#: 15 m_isSend
    pub is_send: Cell<bool>,
}

impl GhostMoveAction {
    /// C#: Actions/GhostMoveAction.cs:17 (constructor)
    pub fn new(player: &Rc<Player>, target: Point) -> Rc<Self> {
        let v = Point::new(target.x - player.x(), target.y - player.y());
        // C# quirk: `m_v.Normalize(2)` returns a new Point that is discarded; m_v keeps the full vector
        let _ = v.normalize(2);
        Rc::new(GhostMoveAction {
            base: BaseActionData::new_finish(0, 1000),
            target: Cell::new(target),
            player: RefCell::new(Some(player.clone())),
            v: Cell::new(v),
            is_send: Cell::new(false),
        })
    }
}

impl IAction for GhostMoveAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for GhostMoveAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/GhostMoveAction.cs:26 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let player = self.player.borrow().clone().expect("null: m_player");
        let target = self.target.get();
        let v = self.v.get();
        if !self.is_send.get() {
            self.is_send.set(true);
            // (byte)(m_v.X > 0 ? 1u : uint.MaxValue)
            let dir: u8 = if v.x > 0 { 1u32 as u8 } else { u32::MAX as u8 };
            game.send_player_move6(&player, 2, target.x, target.y, dir, player.is_living());
        }
        if target.distance_xy(player.x(), player.y()) > 2.0 {
            player.set_xy(player.x() + v.x, player.y() + v.y);
            return;
        }
        game.check_box();
        player.set_xy(target.x, target.y);
        self.base.finish(tick);
    }
}
