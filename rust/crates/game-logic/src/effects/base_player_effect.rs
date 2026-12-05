//! C#: Game.Logic/Effects/BasePlayerEffect.cs (complete).
//!
//! `BasePlayerEffect : AbstractEffect` adds two protected virtuals, the [`PlayerEffect`] trait.
//! Its sealed `OnAttached`/`OnRemoved` and its `Start` override are the free functions below; a
//! BasePlayerEffect subclass calls them from its `Effect` impl unless it overrides `Start`.

use crate::prelude::*;

pub trait PlayerEffect: Effect {
    /// C#: Effects/BasePlayerEffect.cs:21 `protected virtual void OnAttachedToPlayer(Player player)`
    fn on_attached_to_player(&self, player: &Rc<Player>);
    /// C#: Effects/BasePlayerEffect.cs:33 `protected virtual void OnRemovedFromPlayer(Player player)`
    fn on_removed_from_player(&self, player: &Rc<Player>);
}

/// C#: Effects/BasePlayerEffect.cs:13 `sealed override OnAttached`
pub fn on_attached<T: PlayerEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) {
    if let Some(player) = living.as_player() {
        this.on_attached_to_player(&player);
    }
}
/// C#: Effects/BasePlayerEffect.cs:25 `sealed override OnRemoved`
pub fn on_removed<T: PlayerEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) {
    if let Some(player) = living.as_player() {
        this.on_removed_from_player(&player);
    }
}
/// C#: Effects/BasePlayerEffect.cs:37 `override bool Start(Living living)`
pub fn base_start<T: PlayerEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) -> bool {
    if living.as_player().is_some() {
        abstract_effect::base_start(this, living)
    } else {
        false
    }
}
