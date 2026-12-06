//! C#: Game.Logic/Actions/LivingSealAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingSealAction.cs:5 `class LivingSealAction : BaseAction`
pub struct LivingSealAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_Living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_Target
    pub target: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 11 m_Type
    pub type_: Cell<i32>,
}

impl LivingSealAction {
    /// C#: Actions/LivingSealAction.cs:13 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, type_: i32, delay: i32) -> Rc<Self> {
        Rc::new(LivingSealAction {
            base: BaseActionData::new_finish(delay, 2000),
            living: RefCell::new(Some(living.clone())),
            target: RefCell::new(Some(target.clone())),
            type_: Cell::new(type_),
        })
    }
}

impl IAction for LivingSealAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingSealAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingSealAction.cs:21 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let target = self.target.borrow().clone().expect("null: m_Target");
        let effect: Rc<dyn Effect> = crate::effects::seal_effect::SealEffect::new(2);
        target.add_effect(&effect, 0);
        self.base.finish(tick);
    }
}
