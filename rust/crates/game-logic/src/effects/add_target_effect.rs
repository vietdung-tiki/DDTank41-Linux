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
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddTargetEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddTargetEffect),
        })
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
        let effect = living.living().effect_list.get_of_type(EEffectType::AddTargetEffect).and_then(abstract_effect::downcast_effect::<AddTargetEffect>);
        if effect.is_some() {
            return true;
        }
        base_player_effect::base_start(self, living)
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
        player.game().send_player_picture(&player.me_living(), 7, true);
    }
    /// C#: Effects/AddTargetEffect.cs:27 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.game().send_player_picture(&player.me_living(), 7, false);
    }
}
