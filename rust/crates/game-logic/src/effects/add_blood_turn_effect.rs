//! C#: Game.Logic/Effects/AddBloodTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddBloodTurnEffect.cs:5 `class AddBloodTurnEffect : BasePlayerEffect`
pub struct AddBloodTurnEffect {
    pub me: Weak<AddBloodTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
}

impl AddBloodTurnEffect {
    pub fn me(&self) -> Rc<AddBloodTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBloodTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddBloodTurnEffect.cs:11")
    }
    /// C#: Effects/AddBloodTurnEffect.cs:39 (private)
    pub fn method_0(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddBloodTurnEffect.cs:39")
    }
}

impl Effect for AddBloodTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBloodTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddBloodTurnEffect.cs:18")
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

impl PlayerEffect for AddBloodTurnEffect {
    /// C#: Effects/AddBloodTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBloodTurnEffect.cs:29")
    }
    /// C#: Effects/AddBloodTurnEffect.cs:34 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBloodTurnEffect.cs:34")
    }
}
