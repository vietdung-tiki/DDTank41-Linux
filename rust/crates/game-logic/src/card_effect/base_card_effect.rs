//! C#: Game.Logic/CardEffect/BaseCardEffect.cs (complete). Same pattern as `BasePlayerEffect`.

use crate::prelude::*;

pub trait PlayerCardEffect: CardEffect {
    /// `protected virtual void OnAttachedToPlayer(Player player)`
    fn on_attached_to_player(&self, player: &Rc<Player>);
    /// `protected virtual void OnRemovedFromPlayer(Player player)`
    fn on_removed_from_player(&self, player: &Rc<Player>);
    /// `protected virtual void OnPausedOnPlayer(Player player)`
    fn on_paused_on_player(&self, player: &Rc<Player>);
}

/// `sealed override OnAttached`
pub fn on_attached<T: PlayerCardEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) {
    if let Some(player) = living.as_player() {
        this.on_attached_to_player(&player);
    }
}
/// `sealed override OnRemoved`
pub fn on_removed<T: PlayerCardEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) {
    if let Some(player) = living.as_player() {
        this.on_removed_from_player(&player);
    }
}
/// `sealed override OnPaused`
pub fn on_paused<T: PlayerCardEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) {
    if let Some(player) = living.as_player() {
        this.on_paused_on_player(&player);
    }
}
/// `override bool Start(Living living)`
pub fn base_start<T: PlayerCardEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) -> bool {
    if living.as_player().is_some() {
        abstract_card_effect::base_start(this, living)
    } else {
        false
    }
}
