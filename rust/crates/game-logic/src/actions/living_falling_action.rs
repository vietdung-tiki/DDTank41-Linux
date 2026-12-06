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
    /// C#: Actions/LivingFallingAction.cs:23 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, to_x: i32, to_y: i32, speed: i32, action: &str, delay: i32, type_: i32, callback: Option<LivingCallBack>) -> Rc<Self> {
        todo!("C#: Actions/LivingFallingAction.cs:23")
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
        todo!("C#: Actions/LivingFallingAction.cs:36")
    }
}
