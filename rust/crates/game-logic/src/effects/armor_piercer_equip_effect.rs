//! C#: Game.Logic/Effects/ArmorPiercerEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ArmorPiercerEquipEffect.cs:7 `class ArmorPiercerEquipEffect : BasePlayerEffect`
pub struct ArmorPiercerEquipEffect {
    pub me: Weak<ArmorPiercerEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl ArmorPiercerEquipEffect {
    pub fn me(&self) -> Rc<ArmorPiercerEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:13")
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:43")
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:49 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:49")
    }
}

impl Effect for ArmorPiercerEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:20")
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

impl PlayerEffect for ArmorPiercerEquipEffect {
    /// C#: Effects/ArmorPiercerEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:31")
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/ArmorPiercerEquipEffect.cs:37")
    }
}
