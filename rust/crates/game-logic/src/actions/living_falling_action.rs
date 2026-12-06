//! C#: Game.Logic/Actions/LivingFallingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingFallingAction.cs:5 `class LivingFallingAction : BaseAction`
pub struct LivingFallingAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_fallSpeed
    pub fall_speed: Cell<i32>,
    /// C#: 11 m_toX
    pub to_x: Cell<i32>,
    /// C#: 13 m_toY
    pub to_y: Cell<i32>,
    /// C#: 15 m_isSent
    pub is_sent: Cell<bool>,
    /// C#: 17 m_action
    pub action: RefCell<String>,
    /// C#: 19 m_type
    pub type_: Cell<i32>,
    /// C#: 21 m_callback
    pub callback: Option<LivingCallBack>,
}

impl LivingFallingAction {
    /// C#: Actions/LivingFallingAction.cs:23 (constructor). `callback` is nullable in C#
    /// (`Player.cs:2966` and `Living.FallFrom` without a callback pass null).
    pub fn new(living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, delay: i32, type_: i32, callback: Option<LivingCallBack>) -> Rc<Self> {
        Rc::new(LivingFallingAction {
            base: BaseActionData::new_finish(delay, 2000),
            living: RefCell::new(Some(living.clone())),
            fall_speed: Cell::new(speed),
            action: RefCell::new(action.to_string()),
            to_x: Cell::new(to_x),
            to_y: Cell::new(to_y),
            is_sent: Cell::new(false),
            type_: Cell::new(type_),
            callback,
        })
    }
}

impl IAction for LivingFallingAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingFallingAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingFallingAction.cs:36 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let living = self.living.borrow().clone().expect("null: m_living");
        let (to_x, to_y, fall_speed) = (self.to_x.get(), self.to_y.get(), self.fall_speed.get());
        if !self.is_sent.get() {
            self.is_sent.set(true);
            let action = self.action.borrow().clone();
            game.send_living_fall(&living, to_x, to_y, fall_speed, &action, self.type_.get());
        }
        if to_y > living.y() + fall_speed {
            living.set_xy(to_x, living.y() + fall_speed);
            return;
        }
        living.set_xy(to_x, to_y);
        if game.map().is_out_map(to_x, to_y) {
            living.living().set_sync_at_time(false);
            living.die();
        }
        if let Some(cb) = &self.callback {
            living.call_fuction(cb.clone(), 0);
        }
        self.base.finish(tick);
    }
}
