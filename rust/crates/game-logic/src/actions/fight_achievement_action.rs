//! C#: Game.Logic/Actions/FightAchievementAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/FightAchievementAction.cs:3 `class FightAchievementAction : BaseAction`
pub struct FightAchievementAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_delay
    pub delay: Cell<i32>,
    /// C#: 7 m_living
    pub living: RefCell<Option<Rc<dyn LivingObj>>>,
    /// C#: 9 m_num
    pub num: Cell<i32>,
    /// C#: 11 m_type
    pub type_: Cell<i32>,
}

impl FightAchievementAction {
    /// C#: Actions/FightAchievementAction.cs:13 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, type_: EFightAchievementType, num: i32, delay: i32) -> Rc<Self> {
        Rc::new(FightAchievementAction {
            base: BaseActionData::new_finish(delay, 1500),
            delay: Cell::new(delay),
            living: RefCell::new(Some(living.clone())),
            num: Cell::new(num),
            type_: Cell::new(type_.0),
        })
    }
}

impl IAction for FightAchievementAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for FightAchievementAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/FightAchievementAction.cs:22 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        let living = self.living.borrow().clone().expect("null: m_living");
        game.send_fight_achievement(&living, self.type_.get(), self.num.get(), self.delay.get());
        self.base.finish(tick);
    }
}
