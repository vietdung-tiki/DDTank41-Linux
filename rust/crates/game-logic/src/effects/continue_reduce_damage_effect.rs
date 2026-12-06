//! C#: Game.Logic/Effects/ContinueReduceDamageEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceDamageEffect.cs:5 `class ContinueReduceDamageEffect : AbstractEffect`
pub struct ContinueReduceDamageEffect {
    pub me: Weak<ContinueReduceDamageEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
}

impl ContinueReduceDamageEffect {
    pub fn me(&self) -> Rc<ContinueReduceDamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:9 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ContinueReduceDamageEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ContinueReduceDamageEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:46 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() < 0 {
            self.stop();
        }
    }
}

impl Effect for ContinueReduceDamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:15 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::ContinueReduceDamageEffect).and_then(abstract_effect::downcast_effect::<ContinueReduceDamageEffect>);
        if let Some(effect) = effect {
            effect.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:26 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        if let Some(p) = living.as_player() {
            p.base_damage.set(p.base_damage.get() * 5.0 / 100.0);
        }
        living.living().game().send_player_picture(living, 4, true);
    }
    /// C#: Effects/ContinueReduceDamageEffect.cs:36 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        // `living != null` is always true; `(living as Player)` throws NullReferenceException for a non-player.
        let p = living.as_player().expect("null: living as Player");
        p.base_damage.set(p.base_damage.get() * 100.0 / 5.0);
        living.living().game().send_player_picture(living, 4, false);
    }
}
