//! C#: Game.Logic/Effects/AddDamageTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddDamageTurnEffect.cs:5 `class AddDamageTurnEffect : BasePlayerEffect`
pub struct AddDamageTurnEffect {
    pub me: Weak<AddDamageTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
}

impl AddDamageTurnEffect {
    pub fn me(&self) -> Rc<AddDamageTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddDamageTurnEffect.cs:11")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:45 (private)
    pub fn method_0(&self, player_0: &Rc<Player>) {
        todo!("C#: Effects/AddDamageTurnEffect.cs:45")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:50 (private)
    pub fn method_1(&self, living_0: &Rc<dyn LivingObj>, living_1: &Rc<dyn LivingObj>, int_2: &mut i32, int_3: &mut i32) {
        todo!("C#: Effects/AddDamageTurnEffect.cs:50")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:58 (private)
    pub fn method_2(&self, living_0: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddDamageTurnEffect.cs:58")
    }
}

impl Effect for AddDamageTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddDamageTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddDamageTurnEffect.cs:18")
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

impl PlayerEffect for AddDamageTurnEffect {
    /// C#: Effects/AddDamageTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddDamageTurnEffect.cs:29")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddDamageTurnEffect.cs:37")
    }
}
