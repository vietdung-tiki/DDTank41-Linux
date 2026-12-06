//! C#: Game.Logic/Effects/AddBloodTurnEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddBloodTurnEffect.cs:5 `class AddBloodTurnEffect : BasePlayerEffect`
pub struct AddBloodTurnEffect {
    pub me: Weak<AddBloodTurnEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
}

impl AddBloodTurnEffect {
    pub fn me(&self) -> Rc<AddBloodTurnEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBloodTurnEffect.cs:11 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddBloodTurnEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddBloodTurnEffect),
            int_0: Cell::new(count),
            int_1: Cell::new(probability),
        })
    }
    /// C#: Effects/AddBloodTurnEffect.cs:39 (private)
    pub fn method_0(&self, living_0: &Rc<dyn LivingObj>) {
        self.int_1.set(self.int_1.get() - 1);
        if self.int_1.get() < 0 {
            self.stop();
        } else {
            let l = living_0.living();
            l.set_blood(l.blood() + self.int_0.get());
        }
    }
}

impl Effect for AddBloodTurnEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBloodTurnEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddBloodTurnEffect).and_then(abstract_effect::downcast_effect::<AddBloodTurnEffect>);
        if let Some(effect) = effect {
            effect.int_1.set(self.int_1.get());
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

impl PlayerEffect for AddBloodTurnEffect {
    /// C#: Effects/AddBloodTurnEffect.cs:29 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "method_0"), move |l: &Rc<dyn LivingObj>| m.method_0(l));
    }
    /// C#: Effects/AddBloodTurnEffect.cs:34 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_self_turn.remove(HandlerKey::of(self, "method_0"));
    }
}
