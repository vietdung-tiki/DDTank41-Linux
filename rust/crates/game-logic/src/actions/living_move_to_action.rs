//! C#: Game.Logic/Actions/LivingMoveToAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingMoveToAction.cs:7 `class LivingMoveToAction : BaseAction`
pub struct LivingMoveToAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 9 m_living
    pub living: Rc<dyn LivingObj>,
    /// C#: 11 m_path
    pub path: Vec<Point>,
    /// C#: 13 m_action
    pub action: String,
    /// C#: 15 m_isSent
    pub is_sent: Cell<bool>,
    /// C#: 17 m_saction
    pub saction: String,
    /// C#: 19 m_index
    pub index: Cell<i32>,
    /// C#: 21 m_speed
    pub speed: i32,
    /// C#: 23 m_callback (nullable)
    pub callback: Option<LivingCallBack>,
    /// C#: 25 m_delayCallback
    pub delay_callback: i32,
}

impl LivingMoveToAction {
    /// C#: Actions/LivingMoveToAction.cs:27 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, path: Vec<Point>, action: &str, delay: i32, speed: i32, s_action: &str, callback: Option<LivingCallBack>, delay_callback: i32) -> Rc<Self> {
        Rc::new(LivingMoveToAction {
            base: BaseActionData::new_finish(delay, 0),
            living: living.clone(),
            path,
            action: action.to_string(),
            saction: s_action.to_string(),
            is_sent: Cell::new(false),
            index: Cell::new(0),
            callback,
            speed,
            delay_callback,
        })
    }
}

impl IAction for LivingMoveToAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingMoveToAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingMoveToAction.cs:41 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        if !self.is_sent.get() {
            self.is_sent.set(true);
            let last = *self.path.last().expect("ArgumentOutOfRangeException: m_path[m_path.Count - 1]");
            game.send_living_move_to_s(&self.living, self.living.x(), self.living.y(), last.x, last.y, &self.action, self.speed, &self.saction);
        }
        self.index.set(self.index.get() + 1);
        let index = self.index.get();
        if index >= self.path.len() as i32 {
            let p = self.path[(index - 1) as usize];
            if p.x > self.living.x() {
                self.living.set_direction(1);
            } else {
                self.living.set_direction(-1);
            }
            self.living.set_xy(p.x, p.y);
            if let Some(cb) = &self.callback {
                self.living.call_fuction(cb.clone(), self.delay_callback);
            }
            self.base.finish(tick);
        }
    }
}
