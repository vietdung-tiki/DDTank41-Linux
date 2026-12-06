//! C#: Game.Logic/Actions/LivingAfterHealAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingAfterHealAction.cs:3 `class LivingAfterHealAction : BaseAction`
pub struct LivingAfterHealAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_owner
    pub owner: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 m_target
    pub target: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_blood
    pub blood: Cell<i32>,
}

impl LivingAfterHealAction {
    /// C#: Actions/LivingAfterHealAction.cs:10 (constructor)
    pub fn new(owner: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, blood: i32, delay: i32) -> Rc<Self> {
        Rc::new(LivingAfterHealAction {
            base: BaseActionData::new_finish(delay, 0),
            owner: RefCell::new(Some(owner.clone())),
            target: RefCell::new(Some(target.clone())),
            blood: Cell::new(blood),
        })
    }
}

impl IAction for LivingAfterHealAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingAfterHealAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingAfterHealAction.cs:18 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let target = self.target.borrow().clone().expect("null: m_target");
        target.on_heal(self.blood.get());
        self.base.finish(tick);
    }
}
