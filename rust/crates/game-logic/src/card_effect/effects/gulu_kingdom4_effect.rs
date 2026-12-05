//! C#: Game.Logic/CardEffect/Effects/GuluKingdom4Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/GuluKingdom4Effect.cs:7 `class GuluKingdom4Effect : BaseCardEffect`
pub struct GuluKingdom4Effect {
    pub me: Weak<GuluKingdom4Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl GuluKingdom4Effect {
    pub fn me(&self) -> Rc<GuluKingdom4Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/GuluKingdom4Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        todo!("C#: CardEffect/Effects/GuluKingdom4Effect.cs:15")
    }
    /// C#: CardEffect/Effects/GuluKingdom4Effect.cs:46 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        todo!("C#: CardEffect/Effects/GuluKingdom4Effect.cs:46")
    }
}

impl CardEffect for GuluKingdom4Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/GuluKingdom4Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: CardEffect/Effects/GuluKingdom4Effect.cs:26")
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

impl PlayerCardEffect for GuluKingdom4Effect {
    /// C#: CardEffect/Effects/GuluKingdom4Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/GuluKingdom4Effect.cs:36")
    }
    /// C#: CardEffect/Effects/GuluKingdom4Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/GuluKingdom4Effect.cs:41")
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
