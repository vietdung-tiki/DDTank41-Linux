//! C#: Game.Logic/Actions/LivingShootAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingShootAction.cs:5 `class LivingShootAction : BaseAction`
pub struct LivingShootAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_callBack
    pub call_back: LivingCallBack,
    /// C#: 9 m_angle
    pub angle: Cell<i32>,
    /// C#: 11 m_bombCount
    pub bomb_count: Cell<i32>,
    /// C#: 13 m_bombId
    pub bomb_id: Cell<i32>,
    /// C#: 15 m_force
    pub force: Cell<i32>,
    /// C#: 17 m_living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 19 m_maxTime
    pub max_time: Cell<i32>,
    /// C#: 21 m_minTime
    pub min_time: Cell<i32>,
    /// C#: 23 m_Time
    pub time: Cell<f32>,
    /// C#: 25 m_tx
    pub tx: Cell<i32>,
    /// C#: 27 m_ty
    pub ty: Cell<i32>,
}

impl LivingShootAction {
    /// C#: Actions/LivingShootAction.cs:29 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, bomb_id: i32, x: i32, y: i32, force: i32, angle: i32, bomb_count: i32, min_time: i32, max_time: i32, time: f32, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingShootAction.cs:29")
    }
    /// C#: Actions/LivingShootAction.cs:45 (constructor)
    pub fn new_call_back(living: &Rc<dyn LivingObj>, bomb_id: i32, x: i32, y: i32, force: i32, angle: i32, bomb_count: i32, min_time: i32, max_time: i32, time: f32, delay: i32, call_back: LivingCallBack) -> Rc<Self> {
        todo!("C#: Actions/LivingShootAction.cs:45")
    }
}

impl IAction for LivingShootAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingShootAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingShootAction.cs:62 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingShootAction.cs:62")
    }
}
