//! C#: Game.Logic/Effects/IceFronzeEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/IceFronzeEquipEffect.cs:9 `class IceFronzeEquipEffect : BasePlayerEffect`
pub struct IceFronzeEquipEffect {
    pub me: Weak<IceFronzeEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 11 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 13 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl IceFronzeEquipEffect {
    pub fn me(&self) -> Rc<IceFronzeEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/IceFronzeEquipEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/IceFronzeEquipEffect.cs:15")
    }
    /// C#: Effects/IceFronzeEquipEffect.cs:43 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/IceFronzeEquipEffect.cs:43")
    }
}

impl Effect for IceFronzeEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/IceFronzeEquipEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/IceFronzeEquipEffect.cs:22")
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

impl PlayerEffect for IceFronzeEquipEffect {
    /// C#: Effects/IceFronzeEquipEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/IceFronzeEquipEffect.cs:33")
    }
    /// C#: Effects/IceFronzeEquipEffect.cs:38 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/IceFronzeEquipEffect.cs:38")
    }
}
