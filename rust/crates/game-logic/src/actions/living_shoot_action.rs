//! C#: Game.Logic/Actions/LivingShootAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingShootAction.cs:5 `class LivingShootAction : BaseAction`
pub struct LivingShootAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_callBack
    pub call_back: Option<LivingCallBack>,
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
        Self::new_call_back(living, bomb_id, x, y, force, angle, bomb_count, min_time, max_time, time, delay, None)
    }
    /// C#: Actions/LivingShootAction.cs:45 (constructor). `callBack` is nullable in C#
    /// (`Living.ShootPoint` without a callback passes null, Living.cs:1912).
    pub fn new_call_back(living: &Rc<dyn LivingObj>, bomb_id: i32, x: i32, y: i32, force: i32, angle: i32, bomb_count: i32, min_time: i32, max_time: i32, time: f32, delay: i32, call_back: Option<LivingCallBack>) -> Rc<Self> {
        Rc::new(LivingShootAction {
            base: BaseActionData::new_finish(delay, 1000),
            call_back,
            angle: Cell::new(angle),
            bomb_count: Cell::new(bomb_count),
            bomb_id: Cell::new(bomb_id),
            force: Cell::new(force),
            living: RefCell::new(Some(living.clone())),
            max_time: Cell::new(max_time),
            min_time: Cell::new(min_time),
            time: Cell::new(time),
            tx: Cell::new(x),
            ty: Cell::new(y),
        })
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
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.living.borrow().clone().expect("null: m_living");
        if living.as_simple_boss().is_some() || living.as_simple_npc().is_some() {
            let (mut tx, mut ty, mut force, mut angle) = (self.tx.get(), self.ty.get(), self.force.get(), self.angle.get());
            living.get_shoot_force_and_angle(&mut tx, &mut ty, self.bomb_id.get(), self.min_time.get(), self.max_time.get(), self.bomb_count.get(), self.time.get(), &mut force, &mut angle);
            self.tx.set(tx);
            self.ty.set(ty);
            self.force.set(force);
            self.angle.set(angle);
        }
        if living.as_player().is_some() && self.min_time.get() == 1001 && self.max_time.get() == 10001 {
            let (mut tx, mut ty, mut force, mut angle) = (self.tx.get(), self.ty.get(), self.force.get(), self.angle.get());
            living.get_shoot_force_and_angle(&mut tx, &mut ty, self.bomb_id.get(), self.min_time.get(), self.max_time.get(), self.bomb_count.get(), self.time.get(), &mut force, &mut angle);
            self.tx.set(tx);
            self.ty.set(ty);
            self.force.set(force);
            self.angle.set(angle);
        }
        if living.shoot_imp(self.bomb_id.get(), self.tx.get(), self.ty.get(), self.force.get(), self.angle.get(), self.bomb_count.get(), 0) && self.call_back.is_some() {
            let cb = self.call_back.clone().unwrap();
            living.call_fuction(cb, living.living().last_life_time_shoot.get());
        }
        self.base.finish(tick);
    }
}
