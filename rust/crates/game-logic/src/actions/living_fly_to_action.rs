//! C#: Game.Logic/Actions/LivingFlyToAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingFlyToAction.cs:7 `class LivingFlyToAction : BaseAction`
pub struct LivingFlyToAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_action
    pub action: String,
    /// C#: 11 m_callback (nullable)
    pub callback: Option<LivingCallBack>,
    /// C#: 13 m_fromX
    pub from_x: i32,
    /// C#: 15 m_fromY
    pub from_y: i32,
    /// C#: 17 m_isSent
    pub is_sent: Cell<bool>,
    /// C#: 19 m_living
    pub living: Rc<dyn LivingObj>,
    // C#: 21 m_path: never assigned
    /// C#: 23 m_speed
    pub speed: i32,
    /// C#: 25 m_toX
    pub to_x: i32,
    /// C#: 27 m_toY
    pub to_y: i32,
}

impl LivingFlyToAction {
    /// C#: Actions/LivingFlyToAction.cs:29 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, from_x: i32, from_y: i32, to_x: i32, to_y: i32, action: &str, delay: i32, speed: i32, callback: Option<LivingCallBack>) -> Rc<Self> {
        Rc::new(LivingFlyToAction {
            base: BaseActionData::new_finish(delay, 0),
            action: action.to_string(),
            callback,
            from_x,
            from_y,
            is_sent: Cell::new(false),
            living: living.clone(),
            speed,
            to_x,
            to_y,
        })
    }
}

impl IAction for LivingFlyToAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingFlyToAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingFlyToAction.cs:43 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        if !self.is_sent.get() {
            self.is_sent.set(true);
            game.send_living_move_to(&self.living, self.from_x, self.from_y, self.to_x, self.to_y, &self.action, self.speed);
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
