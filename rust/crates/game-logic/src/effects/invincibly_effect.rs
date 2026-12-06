//! C#: Game.Logic/Effects/InvinciblyEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/InvinciblyEffect.cs:3 `class InvinciblyEffect : AbstractEffect`
pub struct InvinciblyEffect {
    pub me: Weak<InvinciblyEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl InvinciblyEffect {
    pub fn me(&self) -> Rc<InvinciblyEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/InvinciblyEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| InvinciblyEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::InvinciblyEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/InvinciblyEffect.cs:23 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() <= 0 {
            self.stop();
        }
    }
}

impl Effect for InvinciblyEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/InvinciblyEffect.cs:32 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::InvinciblyEffect).and_then(abstract_effect::downcast_effect::<InvinciblyEffect>);
        if let Some(of_type) = of_type {
            of_type.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/InvinciblyEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
    }
    /// C#: Effects/InvinciblyEffect.cs:18 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
    }
}
