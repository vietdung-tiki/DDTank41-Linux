//! C#: Game.Logic/Effects/LockDirectionEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/LockDirectionEquipEffect.cs:7 `class LockDirectionEquipEffect : BasePlayerEffect`
pub struct LockDirectionEquipEffect {
    pub me: Weak<LockDirectionEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl LockDirectionEquipEffect {
    pub fn me(&self) -> Rc<LockDirectionEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/LockDirectionEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:13")
    }
    /// C#: Effects/LockDirectionEquipEffect.cs:37 (private)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:37")
    }
    /// C#: Effects/LockDirectionEquipEffect.cs:51 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:51")
    }
}

impl Effect for LockDirectionEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/LockDirectionEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:20")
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

impl PlayerEffect for LockDirectionEquipEffect {
    /// C#: Effects/LockDirectionEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:31")
    }
    /// C#: Effects/LockDirectionEquipEffect.cs:45 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/LockDirectionEquipEffect.cs:45")
    }
}
