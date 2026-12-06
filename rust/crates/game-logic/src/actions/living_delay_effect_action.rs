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
        Rc::new(LivingDelayEffectAction {
            base: BaseActionData::new(delay),
            effect: RefCell::new(Some(effect.clone())),
            living: RefCell::new(Some(living.clone())),
        })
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
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let effect = self.effect.borrow().clone().expect("null: m_effect");
        let living = self.living.borrow().clone().expect("null: m_living");
        effect.start(&living);
        self.base.finish(tick);
    }
}
