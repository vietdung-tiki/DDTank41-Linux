//! C#: Game.Logic/Effects/SealEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/SealEffect.cs:3 `class SealEffect : AbstractEffect`
pub struct SealEffect {
    pub me: Weak<SealEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl SealEffect {
    pub fn me(&self) -> Rc<SealEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/SealEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| SealEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::SealEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/SealEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() <= 0 {
            self.stop();
        }
    }
}

impl Effect for SealEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/SealEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::SealEffect).and_then(abstract_effect::downcast_effect::<SealEffect>);
        if let Some(of_type) = of_type {
            of_type.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/SealEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.set_seal(true);
    }
    /// C#: Effects/SealEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.set_seal(false);
    }
}
