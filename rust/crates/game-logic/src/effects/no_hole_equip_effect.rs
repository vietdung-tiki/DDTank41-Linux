//! C#: Game.Logic/Effects/NoHoleEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/NoHoleEquipEffect.cs:9 `class NoHoleEquipEffect : BasePlayerEffect`
pub struct NoHoleEquipEffect {
    pub me: Weak<NoHoleEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 11 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 13 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl NoHoleEquipEffect {
    pub fn me(&self) -> Rc<NoHoleEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/NoHoleEquipEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/NoHoleEquipEffect.cs:15")
    }
    /// C#: Effects/NoHoleEquipEffect.cs:45 (private)
    pub fn player_after_killed_by_living(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/NoHoleEquipEffect.cs:45")
    }
}

impl Effect for NoHoleEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/NoHoleEquipEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/NoHoleEquipEffect.cs:22")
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

impl PlayerEffect for NoHoleEquipEffect {
    /// C#: Effects/NoHoleEquipEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/NoHoleEquipEffect.cs:33")
    }
    /// C#: Effects/NoHoleEquipEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/NoHoleEquipEffect.cs:39")
    }
}
