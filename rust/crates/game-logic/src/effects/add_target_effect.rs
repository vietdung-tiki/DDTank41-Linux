//! C#: Game.Logic/Effects/AddTargetEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddTargetEffect.cs:5 `class AddTargetEffect : BasePlayerEffect`
pub struct AddTargetEffect {
    pub me: Weak<AddTargetEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
}

impl AddTargetEffect {
    pub fn me(&self) -> Rc<AddTargetEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddTargetEffect.cs:7 (constructor)
    pub fn new() -> Rc<Self> {
        todo!("C#: Effects/AddTargetEffect.cs:7")
    }
}

impl Effect for AddTargetEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddTargetEffect.cs:12 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AddTargetEffect.cs:12")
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

impl PlayerEffect for AddTargetEffect {
    /// C#: Effects/AddTargetEffect.cs:22 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTargetEffect.cs:22")
    }
    /// C#: Effects/AddTargetEffect.cs:27 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AddTargetEffect.cs:27")
    }
}
