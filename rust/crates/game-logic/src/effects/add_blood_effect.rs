//! C#: Game.Logic/Effects/AddBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddBloodEffect.cs:6 `class AddBloodEffect : BasePlayerEffect`
pub struct AddBloodEffect {
    pub me: Weak<AddBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 10 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AddBloodEffect {
    pub fn me(&self) -> Rc<AddBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBloodEffect.cs:12 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddBloodEffect.cs:12")
    }
    /// C#: Effects/AddBloodEffect.cs:42
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddBloodEffect.cs:42")
    }
}

impl Effect for AddBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBloodEffect.cs:19 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddBloodEffect.cs:19")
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

impl PlayerEffect for AddBloodEffect {
    /// C#: Effects/AddBloodEffect.cs:30 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBloodEffect.cs:30")
    }
    /// C#: Effects/AddBloodEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddBloodEffect.cs:36")
    }
}
