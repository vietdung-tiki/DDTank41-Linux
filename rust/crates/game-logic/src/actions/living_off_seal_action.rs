//! C#: Game.Logic/Actions/LivingOffSealAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingOffSealAction.cs:5 `class LivingOffSealAction : BaseAction`
pub struct LivingOffSealAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_Living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_Target
    pub target: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingOffSealAction {
    /// C#: Actions/LivingOffSealAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, delay: i32) -> Rc<Self> {
        Rc::new(LivingOffSealAction {
            base: BaseActionData::new_finish(delay, 1000),
            living: RefCell::new(Some(living.clone())),
            target: RefCell::new(Some(target.clone())),
        })
    }
}

impl IAction for LivingOffSealAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingOffSealAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingOffSealAction.cs:18 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let target = self.target.borrow().clone().expect("null: m_Target");
        // ((SealEffect)m_Target.EffectList.GetOfType(eEffectType.SealEffect))?.Stop()
        let e = target.living().effect_list.get_of_type(EEffectType::SealEffect);
        if let Some(e) = e {
            let seal = abstract_effect::downcast_effect::<crate::effects::seal_effect::SealEffect>(e).expect("InvalidCastException: SealEffect");
            seal.stop();
        }
        self.base.finish(tick);
    }
}
