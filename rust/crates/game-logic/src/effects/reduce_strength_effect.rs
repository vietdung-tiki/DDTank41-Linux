//! C#: Game.Logic/Effects/ReduceStrengthEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ReduceStrengthEffect.cs:5 `class ReduceStrengthEffect : AbstractEffect`
pub struct ReduceStrengthEffect {
    pub me: Weak<ReduceStrengthEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
    /// C#: 9 m_reduce
    pub reduce: Cell<i32>,
}

impl ReduceStrengthEffect {
    pub fn me(&self) -> Rc<ReduceStrengthEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ReduceStrengthEffect.cs:11 (constructor)
    pub fn new(count: i32, reduce: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ReduceStrengthEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ReduceStrengthEffect),
            count: Cell::new(count),
            reduce: Cell::new(reduce),
        })
    }
    /// C#: Effects/ReduceStrengthEffect.cs:41 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if let Some(p) = living.as_player() {
            p.set_energy(p.energy() - self.reduce.get());
        }
        if self.count.get() < 0 {
            if let Some(p) = living.as_player() {
                p.limit_energy.set(false);
            }
            self.stop();
        }
    }
}

impl Effect for ReduceStrengthEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ReduceStrengthEffect.cs:18 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::ReduceStrengthEffect).and_then(abstract_effect::downcast_effect::<ReduceStrengthEffect>);
        if let Some(effect) = effect {
            effect.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ReduceStrengthEffect.cs:29 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.living().game().send_player_picture(living, 1, true);
    }
    /// C#: Effects/ReduceStrengthEffect.cs:35 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.living().game().send_player_picture(living, 1, false);
    }
}
