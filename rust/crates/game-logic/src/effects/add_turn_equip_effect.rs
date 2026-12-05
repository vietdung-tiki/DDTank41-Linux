//! C#: Game.Logic/Effects/AddTurnEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddTurnEquipEffect.cs:8 `class AddTurnEquipEffect : BasePlayerEffect`
pub struct AddTurnEquipEffect {
    pub me: Weak<AddTurnEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 10 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 12 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 14 m_templateID (= 0)
    pub template_id: Cell<i32>,
}

impl AddTurnEquipEffect {
    pub fn me(&self) -> Rc<AddTurnEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:16 (constructor)
    pub fn new(count: i32, probability: i32, template_id: i32) -> Rc<Self> {
        todo!("C#: Effects/AddTurnEquipEffect.cs:16")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:42 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTurnEquipEffect.cs:42")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:58
    pub fn player_begin_next_turn(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/AddTurnEquipEffect.cs:58")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:104 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTurnEquipEffect.cs:104")
    }
}

impl Effect for AddTurnEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddTurnEquipEffect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddTurnEquipEffect.cs:24")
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

impl PlayerEffect for AddTurnEquipEffect {
    /// C#: Effects/AddTurnEquipEffect.cs:35 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTurnEquipEffect.cs:35")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:51 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTurnEquipEffect.cs:51")
    }
}
