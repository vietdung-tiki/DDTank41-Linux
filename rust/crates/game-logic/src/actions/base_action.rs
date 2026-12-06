//! C#: Game.Logic/Actions/BaseAction.cs (complete).
//!
//! `BaseAction : IAction`: data in [`BaseActionData`] (embedded as `base`), the one virtual
//! (`ExecuteImp`) in the [`BaseAction`] trait. A subclass implements `IAction` by delegating to
//! [`execute`] and `BaseActionData::is_finished` (both non-virtual in C#).

use crate::prelude::*;

/// C#: Actions/BaseAction.cs:3 (fields)
#[derive(Debug)]
pub struct BaseActionData {
    /// C#: 5 m_finishDelay
    pub finish_delay: Cell<i64>,
    /// C#: 7 m_finishTick
    pub finish_tick: Cell<i64>,
    /// C#: 9 m_tick
    pub tick: Cell<i64>,
}

impl BaseActionData {
    /// C#: Actions/BaseAction.cs:11 `BaseAction(int delay)` = `this(delay, 0)`
    pub fn new(delay: i32) -> Self {
        Self::new_finish(delay, 0)
    }
    /// C#: Actions/BaseAction.cs:16 `BaseAction(int delay, int finishDelay)`
    pub fn new_finish(delay: i32, finish_delay: i32) -> Self {
        BaseActionData {
            tick: Cell::new(crate::clock::ticks() + delay as i64),
            finish_delay: Cell::new(finish_delay as i64),
            finish_tick: Cell::new(i64::MAX),
        }
    }
    /// C#: Actions/BaseAction.cs:36
    pub fn finish(&self, tick: i64) {
        self.finish_tick.set(tick.wrapping_add(self.finish_delay.get()));
    }
    /// C#: Actions/BaseAction.cs:41
    pub fn is_finished(&self, tick: i64) -> bool {
        self.finish_tick.get() <= tick
    }
}

pub trait BaseAction: IAction {
    fn ba(&self) -> &BaseActionData;
    /// C#: Actions/BaseAction.cs:31 `protected virtual void ExecuteImp(BaseGame game, long tick)`
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64);
}

/// C#: Actions/BaseAction.cs:23 `Execute` (non-virtual: every subclass's `IAction::execute`).
pub fn execute<T: BaseAction + ?Sized>(this: &T, game: &Rc<BaseGame>, tick: i64) {
    if this.ba().tick.get() <= tick && this.ba().finish_tick.get() == i64::MAX {
        this.execute_imp(game, tick);
    }
}
/// C# `try { body() } finally { fin() }`: `fin` runs whether or not `body` panics (= throws);
/// a panic is re-raised after `fin`, like the exception leaving the finally block.
pub fn try_finally(body: impl FnOnce(), fin: impl FnOnce()) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    fin();
    if let Err(e) = r {
        std::panic::resume_unwind(e);
    }
}

/// C#: Actions/BaseAction.cs:31 (base body: `Finish(tick)`)
pub fn base_execute_imp<T: BaseAction + ?Sized>(this: &T, _game: &Rc<BaseGame>, tick: i64) {
    this.ba().finish(tick);
}
