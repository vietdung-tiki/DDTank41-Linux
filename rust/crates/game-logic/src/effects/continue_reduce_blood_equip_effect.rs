//! C#: Game.Logic/Effects/ContinueReduceBloodEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceBloodEquipEffect.cs:7 `class ContinueReduceBloodEquipEffect : BasePlayerEffect`
pub struct ContinueReduceBloodEquipEffect {
    pub me: Weak<ContinueReduceBloodEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_blood (= 0)
    pub blood: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl ContinueReduceBloodEquipEffect {
    pub fn me(&self) -> Rc<ContinueReduceBloodEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:13 (constructor)
    pub fn new(blood: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:13")
    }
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:37 (protected)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:37")
    }
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:51 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:51")
    }
}

impl Effect for ContinueReduceBloodEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:20")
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

impl PlayerEffect for ContinueReduceBloodEquipEffect {
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:31")
    }
    /// C#: Effects/ContinueReduceBloodEquipEffect.cs:45 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ContinueReduceBloodEquipEffect.cs:45")
    }
}
