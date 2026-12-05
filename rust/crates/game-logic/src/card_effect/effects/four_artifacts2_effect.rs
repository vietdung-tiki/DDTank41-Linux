//! C#: Game.Logic/CardEffect/Effects/FourArtifacts2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/FourArtifacts2Effect.cs:7 `class FourArtifacts2Effect : BaseCardEffect`
pub struct FourArtifacts2Effect {
    pub me: Weak<FourArtifacts2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
}

impl FourArtifacts2Effect {
    pub fn me(&self) -> Rc<FourArtifacts2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:13 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:13")
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:44 (private)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:44")
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:52 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:52")
    }
}

impl CardEffect for FourArtifacts2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:24")
    }
    fn stop(&self) -> bool {
        abstract_card_effect::base_stop(self)
    }
    fn pause(&self) -> bool {
        abstract_card_effect::base_pause(self)
    }
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_attached(self, living)
    }
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_removed(self, living)
    }
    fn on_paused(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_paused(self, living)
    }
}

impl PlayerCardEffect for FourArtifacts2Effect {
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:34")
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FourArtifacts2Effect.cs:39")
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
