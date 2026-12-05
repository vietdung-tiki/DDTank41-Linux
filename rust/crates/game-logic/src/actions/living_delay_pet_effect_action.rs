//! C#: Game.Logic/Actions/LivingDelayPetEffectAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingDelayPetEffectAction.cs:5 `class LivingDelayPetEffectAction : BaseAction`
pub struct LivingDelayPetEffectAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 abstractPetEffect_0
    pub abstract_pet_effect_0: RefCell<Option<Rc<dyn PetEffect>>>,
    /// C#: 9 living_0
    pub living_0: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingDelayPetEffectAction {
    /// C#: Actions/LivingDelayPetEffectAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, effect: &Rc<dyn PetEffect>, delay: i32) -> Rc<Self> {
        todo!("C#: Actions/LivingDelayPetEffectAction.cs:11")
    }
}

impl IAction for LivingDelayPetEffectAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingDelayPetEffectAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingDelayPetEffectAction.cs:18 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/LivingDelayPetEffectAction.cs:18")
    }
}
