//! C#: Game.Logic/Actions/LivingBeatAction.cs (complete).

use crate::prelude::*;

/// C#: Actions/LivingBeatAction.cs:3 `class LivingBeatAction : BaseAction`
pub struct LivingBeatAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 5 m_action
    pub action: String,
    /// C#: 7 m_attackEffect
    pub attack_effect: i32,
    /// C#: 9 m_criticalAmount
    pub critical_amount: Cell<i32>,
    /// C#: 11 m_demageAmount
    pub demage_amount: Cell<i32>,
    /// C#: 13 m_living
    pub living: Rc<dyn LivingObj>,
    /// C#: 15 m_livingCount
    pub living_count: i32,
    /// C#: 17 m_target
    pub target: Rc<dyn LivingObj>,
}

impl LivingBeatAction {
    /// C#: Actions/LivingBeatAction.cs:19 (constructor)
    pub fn new(living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, demage_amount: i32, critical_amount: i32, action: &str, delay: i32, living_count: i32, attack_effect: i32) -> Rc<Self> {
        Rc::new(LivingBeatAction {
            base: BaseActionData::new(delay),
            action: action.to_string(),
            attack_effect,
            critical_amount: Cell::new(critical_amount),
            demage_amount: Cell::new(demage_amount),
            living: living.clone(),
            living_count,
            target: target.clone(),
        })
    }
}

impl IAction for LivingBeatAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for LivingBeatAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/LivingBeatAction.cs:31 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        self.target.living().set_sync_at_time(false);
        base_action::try_finally(
            || {
                let (mut d, mut c) = (self.demage_amount.get(), self.critical_amount.get());
                let taken = self.target.take_damage(&self.living, &mut d, &mut c, "LivingFire");
                self.demage_amount.set(d);
                self.critical_amount.set(c);
                if taken {
                    let total_demage_amount = d + c;
                    game.send_living_beat(&self.living, &self.target, total_demage_amount, &self.action, self.living_count, self.attack_effect);
                }
                self.target.set_is_frost(false);
                self.base.finish(tick);
            },
            || self.target.living().set_sync_at_time(true),
        );
    }
}
