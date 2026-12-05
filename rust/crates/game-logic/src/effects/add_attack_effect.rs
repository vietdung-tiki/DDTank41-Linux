//! C#: Game.Logic/Effects/AddAttackEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddAttackEffect.cs:7 `class AddAttackEffect : BasePlayerEffect`
pub struct AddAttackEffect {
    pub me: Weak<AddAttackEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl AddAttackEffect {
    pub fn me(&self) -> Rc<AddAttackEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddAttackEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddAttackEffect.cs:15")
    }
    /// C#: Effects/AddAttackEffect.cs:45 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAttackEffect.cs:45")
    }
    /// C#: Effects/AddAttackEffect.cs:50 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAttackEffect.cs:50")
    }
}

impl Effect for AddAttackEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddAttackEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddAttackEffect.cs:22")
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

impl PlayerEffect for AddAttackEffect {
    /// C#: Effects/AddAttackEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAttackEffect.cs:33")
    }
    /// C#: Effects/AddAttackEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddAttackEffect.cs:39")
    }
}
