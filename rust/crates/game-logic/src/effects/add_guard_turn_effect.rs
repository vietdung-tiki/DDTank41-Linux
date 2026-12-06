//! C#: Game.Logic/Effects/AddGuardTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddGuardTurnEffect.cs:5 `class AddGuardTurnEffect : BasePlayerEffect`
pub struct AddGuardTurnEffect {
    pub me: Weak<AddGuardTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 9 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AddGuardTurnEffect {
    pub fn me(&self) -> Rc<AddGuardTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddGuardTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddGuardTurnEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddGuardTurnEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AddGuardTurnEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        // never subscribed in C#
        player.flying_partical.set(0);
    }
    /// C#: Effects/AddGuardTurnEffect.cs:48 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        *damage_amount -= self.count.get();
        if *damage_amount <= 0 {
            *damage_amount = 1;
        }
    }
    /// C#: Effects/AddGuardTurnEffect.cs:57 (private)
    pub fn player_self_turn(&self, living: &Rc<dyn LivingObj>) {
        self.probability.set(self.probability.get() - 1);
        if self.probability.get() < 0 {
            self.stop();
        }
    }
}

impl Effect for AddGuardTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddGuardTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddGuardTurnEffect).and_then(abstract_effect::downcast_effect::<AddGuardTurnEffect>);
        if let Some(effect) = effect {
            // C# quirk: the max goes to this (discarded) instance, the existing effect is unchanged.
            self.probability.set(if self.probability.get() > effect.probability.get() { self.probability.get() } else { effect.probability.get() });
            return true;
        }
        base_player_effect::base_start(self, living)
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

impl PlayerEffect for AddGuardTurnEffect {
    /// C#: Effects/AddGuardTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.before_take_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "player_SelfTurn"), move |l: &Rc<dyn LivingObj>| m.player_self_turn(l));
        player.game().send_player_picture(&player.me_living(), 30, true);
    }
    /// C#: Effects/AddGuardTurnEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.before_take_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
        player.begin_self_turn.remove(HandlerKey::of(self, "player_SelfTurn"));
        player.game().send_player_picture(&player.me_living(), 30, false);
    }
}
