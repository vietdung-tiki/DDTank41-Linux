//! C#: Game.Logic/Effects/AddAgilityEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddAgilityEffect.cs:6 `class AddAgilityEffect : BasePlayerEffect`
pub struct AddAgilityEffect {
    pub me: Weak<AddAgilityEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 10 m_probablity (= 0)
    pub probablity: Cell<i32>,
    /// C#: 12 m_added (= 0)
    pub added: Cell<i32>,
}

impl AddAgilityEffect {
    pub fn me(&self) -> Rc<AddAgilityEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddAgilityEffect.cs:14 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddAgilityEffect.cs:14")
    }
    /// C#: Effects/AddAgilityEffect.cs:42 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddAgilityEffect.cs:42")
    }
}

impl Effect for AddAgilityEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddAgilityEffect.cs:21 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddAgilityEffect.cs:21")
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

impl PlayerEffect for AddAgilityEffect {
    /// C#: Effects/AddAgilityEffect.cs:32 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAgilityEffect.cs:32")
    }
    /// C#: Effects/AddAgilityEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAgilityEffect.cs:37")
    }
}
