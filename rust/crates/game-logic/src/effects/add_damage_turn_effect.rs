//! C#: Game.Logic/Effects/AddDamageTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddDamageTurnEffect.cs:5 `class AddDamageTurnEffect : BasePlayerEffect`
pub struct AddDamageTurnEffect {
    pub me: Weak<AddDamageTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
}

impl AddDamageTurnEffect {
    pub fn me(&self) -> Rc<AddDamageTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddDamageTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddDamageTurnEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddDamageTurnEffect),
            int_0: Cell::new(count),
            int_1: Cell::new(probability),
        })
    }
    /// C#: Effects/AddDamageTurnEffect.cs:45 (private)
    pub fn method_0(&self, player_0: &Rc<Player>) {
        player_0.flying_partical.set(0);
    }
    /// C#: Effects/AddDamageTurnEffect.cs:50 (private)
    pub fn method_1(&self, living_0: &Rc<dyn LivingObj>, living_1: &Rc<dyn LivingObj>, int_2: &mut i32, int_3: &mut i32) {
        if self.base.is_trigger() {
            *int_2 += self.int_0.get();
        }
    }
    /// C#: Effects/AddDamageTurnEffect.cs:58 (private)
    pub fn method_2(&self, living_0: &Rc<dyn LivingObj>) {
        self.int_1.set(self.int_1.get() - 1);
        if self.int_1.get() < 0 {
            self.stop();
        }
    }
}

impl Effect for AddDamageTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddDamageTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddDamageTurnEffect).and_then(abstract_effect::downcast_effect::<AddDamageTurnEffect>);
        if let Some(effect) = effect {
            // C# quirk: the max goes to this (discarded) instance, the existing effect is unchanged.
            self.int_1.set(if self.int_1.get() > effect.int_1.get() { self.int_1.get() } else { effect.int_1.get() });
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

impl PlayerEffect for AddDamageTurnEffect {
    /// C#: Effects/AddDamageTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.take_player_damage.add(HandlerKey::of(&*me, "method_1"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.method_1(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
        let m = me.clone();
        player.after_player_shooted.add(HandlerKey::of(&*me, "method_0"), move |p: &Rc<Player>| m.method_0(p));
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "method_2"), move |l: &Rc<dyn LivingObj>| m.method_2(l));
        player.game().method_59(&player.me_living(), 29, true);
    }
    /// C#: Effects/AddDamageTurnEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.take_player_damage.remove(HandlerKey::of(self, "method_1"));
        player.after_player_shooted.remove(HandlerKey::of(self, "method_0"));
        player.begin_self_turn.remove(HandlerKey::of(self, "method_2"));
        player.game().method_59(&player.me_living(), 29, false);
    }
}
