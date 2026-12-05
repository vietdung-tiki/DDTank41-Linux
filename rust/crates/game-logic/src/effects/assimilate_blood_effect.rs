//! C#: Game.Logic/Effects/AssimilateBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AssimilateBloodEffect.cs:7 `class AssimilateBloodEffect : BasePlayerEffect`
pub struct AssimilateBloodEffect {
    pub me: Weak<AssimilateBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AssimilateBloodEffect {
    pub fn me(&self) -> Rc<AssimilateBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AssimilateBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/AssimilateBloodEffect.cs:13")
    }
    /// C#: Effects/AssimilateBloodEffect.cs:43 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/AssimilateBloodEffect.cs:43")
    }
    /// C#: Effects/AssimilateBloodEffect.cs:53 (private)
    pub fn player_player_shoot(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AssimilateBloodEffect.cs:53")
    }
}

impl Effect for AssimilateBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AssimilateBloodEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/AssimilateBloodEffect.cs:20")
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

impl PlayerEffect for AssimilateBloodEffect {
    /// C#: Effects/AssimilateBloodEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AssimilateBloodEffect.cs:31")
    }
    /// C#: Effects/AssimilateBloodEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/AssimilateBloodEffect.cs:37")
    }
}
