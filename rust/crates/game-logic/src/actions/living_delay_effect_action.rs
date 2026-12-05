//! C#: Game.Logic/Actions/LivingDelayEffectAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingDelayEffectAction.cs:5 `class LivingDelayEffectAction : BaseAction`
pub struct LivingDelayEffectAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_effect
    pub effect: RefCell<Option<Rc<dyn Effect>>>,
    /// C#: 9 m_living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingDelayEffectAction {
    /// C#: Actions/LivingDelayEffectAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, effect: &Rc<dyn Effect>, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingDelayEffectAction.cs:11")
    }
}

impl IAction for LivingDelayEffectAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingDelayEffectAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingDelayEffectAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingDelayEffectAction.cs:18")
    }
}
