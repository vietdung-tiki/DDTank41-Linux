//! C#: Game.Logic/CardEffect/Effects/FiveGodSoldier2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:7 `class FiveGodSoldier2Effect : BaseCardEffect`
pub struct FiveGodSoldier2Effect {
    pub me: Weak<FiveGodSoldier2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0.0)
    pub added: Cell<f64>,
}

impl FiveGodSoldier2Effect {
    pub fn me(&self) -> Rc<FiveGodSoldier2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:15")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:46 (private)
    pub fn player_after_killing_living(&self, player: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:46")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:57 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:57")
    }
}

impl CardEffect for FiveGodSoldier2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:26")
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

impl PlayerCardEffect for FiveGodSoldier2Effect {
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:36")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:41")
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
