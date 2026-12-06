//! C#: Game.Logic/Actions/WaitLivingAttackingAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/WaitLivingAttackingAction.cs:5 `class WaitLivingAttackingAction : BaseAction`
pub struct WaitLivingAttackingAction {
    /// `BaseAction` part (tick, finish tick, finish delay)
    pub base: BaseActionData,
    /// C#: 7 m_living
    pub living: RefCell<Option<Rc<dyn TurnedLivingObj>>>,
    /// C#: 9 m_turnIndex
    pub turn_index: Cell<i32>,
}

impl WaitLivingAttackingAction {
    /// C#: Actions/WaitLivingAttackingAction.cs:11 (constructor)
    pub fn new(living: &Rc<dyn TurnedLivingObj>, turn_index: i32, delay: i32) -> Rc<Self> {
        let me = Rc::new(WaitLivingAttackingAction {
            base: BaseActionData::new(delay),
            living: RefCell::new(Some(living.clone())),
            turn_index: Cell::new(turn_index),
        });
        let m = me.clone();
        living.living().end_attacking.add(HandlerKey::of(&*me, "player_EndAttacking"), move |p: &Rc<dyn LivingObj>| m.player_end_attacking(p));
        me
    }
    /// C#: Actions/WaitLivingAttackingAction.cs:29 (private)
    pub fn player_end_attacking(&self, player: &Rc<dyn LivingObj>) {
        player.living().end_attacking.remove(HandlerKey::of(self, "player_EndAttacking"));
        self.base.finish(clock::ticks());
    }
}

impl IAction for WaitLivingAttackingAction {
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        base_action::execute(self, game, tick)
    }
    fn is_finished(&self, tick: i64) -> bool {
        self.base.is_finished(tick)
    }
}

impl BaseAction for WaitLivingAttackingAction {
    fn ba(&self) -> &BaseActionData {
        &self.base
    }
    /// C#: Actions/WaitLivingAttackingAction.cs:19 (protected override)
    fn execute_imp(&self, game: &Rc<BaseGame>, tick: i64) {
        self.base.finish(tick);
        let living = self.living.borrow().clone().expect("null: m_living");
        if game.turn_index() == self.turn_index.get() && living.living().is_attacking() {
            living.stop_attacking();
            game.check_state(0);
        }
    }
}
