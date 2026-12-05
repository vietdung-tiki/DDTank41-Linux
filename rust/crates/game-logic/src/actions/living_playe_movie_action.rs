//! C#: Game.Logic/Actions/LivingPlayeMovieAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingPlayeMovieAction.cs:3 `class LivingPlayeMovieAction : BaseAction`
pub struct LivingPlayeMovieAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 string_0
    pub string_0: RefCell<String>,
}

impl LivingPlayeMovieAction {
    /// C#: Actions/LivingPlayeMovieAction.cs:9 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, action: &str, delay: i32, movie_time: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingPlayeMovieAction.cs:9")
    }
}

impl IAction for LivingPlayeMovieAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingPlayeMovieAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingPlayeMovieAction.cs:16 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingPlayeMovieAction.cs:16")
    }
}
