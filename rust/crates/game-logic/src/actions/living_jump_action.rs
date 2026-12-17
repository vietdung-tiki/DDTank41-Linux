//! C#: Game.Logic/Actions/LivingJumpAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingJumpAction.cs:5 `class LivingJumpAction : BaseAction`
pub struct LivingJumpAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_action
    pub action: String,
    /// C#: 9 m_callback (nullable)
    pub callback: Option<LivingCallBack>,
    /// C#: 11 m_isSent
    pub is_sent: Cell<bool>,
    /// C#: 13 m_living
    pub living: Rc<dyn LivingObj>,
    /// C#: 15 m_speed
    pub speed: i32,
    /// C#: 17 m_toX
    pub to_x: i32,
    /// C#: 19 m_toY
    pub to_y: i32,
    /// C#: 21 m_type
    pub type_: i32,
}

impl LivingJumpAction {
    /// C#: Actions/LivingJumpAction.cs:23 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, delay: i32, type_: i32, callback: Option<LivingCallBack>) -> Rc<Self> {
        Rc::new(LivingJumpAction {
            base: BaseActionData::new_finish(delay, 2000),
            action: action.to_string(),
            callback,
            is_sent: Cell::new(false),
            living: living.clone(),
            speed,
            to_x,
            to_y,
            type_,
        })
    }
}

impl IAction for LivingJumpAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingJumpAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingJumpAction.cs:36 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        if !self.is_sent.get() {
            self.is_sent.set(true);
            game.send_living_jump(&self.living, self.to_x, self.to_y, self.speed, &self.action, self.type_);
        }
        if self.to_y < self.living.y() - self.speed {
            self.living.set_xy(self.to_x, self.living.y() - self.speed);
            return;
        }
        self.living.set_xy(self.to_x, self.to_y);
        if let Some(cb) = &self.callback {
            self.living.call_fuction(cb.clone(), 0);
        }
        self.base.finish(tick);
    }
}
