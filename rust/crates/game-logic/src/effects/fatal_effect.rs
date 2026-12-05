//! C#: Game.Logic/Effects/FatalEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/FatalEffect.cs:7 `class FatalEffect : BasePlayerEffect`
pub struct FatalEffect {
    pub me: Weak<FatalEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_saycount (= 0)
    pub saycount: Cell<i32>,
}

impl FatalEffect {
    pub fn me(&self) -> Rc<FatalEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/FatalEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        todo!("C#: Effects/FatalEffect.cs:15")
    }
    /// C#: Effects/FatalEffect.cs:49 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        todo!("C#: Effects/FatalEffect.cs:49")
    }
    /// C#: Effects/FatalEffect.cs:56 (private)
    pub fn player_begin_next_turn(&self, living: &Rc<dyn LivingObj>) {
        todo!("C#: Effects/FatalEffect.cs:56")
    }
    /// C#: Effects/FatalEffect.cs:61 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: Effects/FatalEffect.cs:61")
    }
    /// C#: Effects/FatalEffect.cs:69 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: Effects/FatalEffect.cs:69")
    }
}

impl Effect for FatalEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/FatalEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: Effects/FatalEffect.cs:22")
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

impl PlayerEffect for FatalEffect {
    /// C#: Effects/FatalEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/FatalEffect.cs:33")
    }
    /// C#: Effects/FatalEffect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: Effects/FatalEffect.cs:41")
    }
}
