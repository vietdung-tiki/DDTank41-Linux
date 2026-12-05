//! C#: Game.Logic/CardEffect/Effects/FiveGodSoldier5Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:7 `class FiveGodSoldier5Effect : BaseCardEffect`
pub struct FiveGodSoldier5Effect {
    pub me: Weak<FiveGodSoldier5Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl FiveGodSoldier5Effect {
    pub fn me(&self) -> Rc<FiveGodSoldier5Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:15")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:41 (private)
    pub fn player_after_killed_by_living(&self, player: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:41")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:66 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:66")
    }
}

impl CardEffect for FiveGodSoldier5Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:26")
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

impl PlayerCardEffect for FiveGodSoldier5Effect {
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:36")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:61 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/FiveGodSoldier5Effect.cs:61")
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
