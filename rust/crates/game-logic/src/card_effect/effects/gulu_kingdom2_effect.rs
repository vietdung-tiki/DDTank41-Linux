//! C#: Game.Logic/CardEffect/Effects/GuluKingdom2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/GuluKingdom2Effect.cs:7 `class GuluKingdom2Effect : BaseCardEffect`
pub struct GuluKingdom2Effect {
    pub me: Weak<GuluKingdom2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
}

impl GuluKingdom2Effect {
    pub fn me(&self) -> Rc<GuluKingdom2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:13 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        todo!("C#: CardEffect/Effects/GuluKingdom2Effect.cs:13")
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:44 (private)
    pub fn change_property(&self, player: &Rc<dyn LivingObj>) {
        todo!("C#: CardEffect/Effects/GuluKingdom2Effect.cs:44")
    }
}

impl CardEffect for GuluKingdom2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        todo!("C#: CardEffect/Effects/GuluKingdom2Effect.cs:24")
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

impl PlayerCardEffect for GuluKingdom2Effect {
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/GuluKingdom2Effect.cs:34")
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        todo!("C#: CardEffect/Effects/GuluKingdom2Effect.cs:39")
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
