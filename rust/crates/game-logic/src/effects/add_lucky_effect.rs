//! C#: Game.Logic/Effects/AddLuckyEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddLuckyEffect.cs:7 `class AddLuckyEffect : BasePlayerEffect`
pub struct AddLuckyEffect {
    pub me: Weak<AddLuckyEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl AddLuckyEffect {
    pub fn me(&self) -> Rc<AddLuckyEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddLuckyEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AddLuckyEffect.cs:15")
    }
    /// C#: Effects/AddLuckyEffect.cs:46 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddLuckyEffect.cs:46")
    }
    /// C#: Effects/AddLuckyEffect.cs:51 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddLuckyEffect.cs:51")
    }
}

impl Effect for AddLuckyEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddLuckyEffect.cs:23 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddLuckyEffect.cs:23")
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

impl PlayerEffect for AddLuckyEffect {
    /// C#: Effects/AddLuckyEffect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddLuckyEffect.cs:34")
    }
    /// C#: Effects/AddLuckyEffect.cs:40 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddLuckyEffect.cs:40")
    }
}
