//! C#: Game.Logic/Actions/LivingAfterShootedAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/LivingAfterShootedAction.cs:3 `class LivingAfterShootedAction : BaseAction`
pub struct LivingAfterShootedAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 VrtQboWger
    pub vrt_qbo_wger: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 7 living_1
    pub living_1: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl LivingAfterShootedAction {
    /// C#: Actions/LivingAfterShootedAction.cs:9 (constructor)
    pub fn new(owner: &Rc<dyn LivingObj>, living: &Rc<dyn LivingObj>, delay: i32) -> Rc<Self> {
        Rc::new(LivingAfterShootedAction {
            base: BaseActionData::new_finish(delay, 0),
            vrt_qbo_wger: RefCell::new(Some(living.clone())),
            living_1: RefCell::new(Some(owner.clone())),
        })
    }
}

impl IAction for LivingAfterShootedAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingAfterShootedAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingAfterShootedAction.cs:16 (protected override)
    fn execute_imp(&self, _game: &Rc<BaseGame>, tick: i64) {
        let living = self.vrt_qbo_wger.borrow().clone().expect("null: VrtQboWger");
        let owner = self.living_1.borrow().clone().expect("null: living_1");
        living.on_after_taked_bomb();
        living.on_after_take_damage(&owner);
        self.base.finish(tick);
    }
}
