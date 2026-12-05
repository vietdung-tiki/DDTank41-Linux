//! C#: Game.Logic/Effects/AddGuardTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddGuardTurnEffect.cs:5 `class AddGuardTurnEffect : BasePlayerEffect`
pub struct AddGuardTurnEffect {
    pub me: Weak<AddGuardTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 9 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AddGuardTurnEffect {
    pub fn me(&self) -> Rc<AddGuardTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddGuardTurnEffect.cs:11")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddGuardTurnEffect.cs:43")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:48 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/AddGuardTurnEffect.cs:48")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:57 (private)
    pub fn player_self_turn(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddGuardTurnEffect.cs:57")
    }
}

impl Effect for AddGuardTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddGuardTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddGuardTurnEffect.cs:18")
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        base_player_effect::on_attached(self, living)
    }
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        base_player_effect::on_removed(self, living)
    }
}

impl PlayerEffect for AddGuardTurnEffect {
    /// C#: Effects/AddGuardTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddGuardTurnEffect.cs:29")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddGuardTurnEffect.cs:36")
    }
}
