//! C#: Game.Logic/Effects/MakeCriticalEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/MakeCriticalEffect.cs:7 `class MakeCriticalEffect : BasePlayerEffect`
pub struct MakeCriticalEffect {
    pub me: Weak<MakeCriticalEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl MakeCriticalEffect {
    pub fn me(&self) -> Rc<MakeCriticalEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/MakeCriticalEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/MakeCriticalEffect.cs:13")
    }
    /// C#: Effects/MakeCriticalEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/MakeCriticalEffect.cs:43")
    }
    /// C#: Effects/MakeCriticalEffect.cs:48 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/MakeCriticalEffect.cs:48")
    }
}

impl Effect for MakeCriticalEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/MakeCriticalEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/MakeCriticalEffect.cs:20")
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

impl PlayerEffect for MakeCriticalEffect {
    /// C#: Effects/MakeCriticalEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/MakeCriticalEffect.cs:31")
    }
    /// C#: Effects/MakeCriticalEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/MakeCriticalEffect.cs:37")
    }
}
