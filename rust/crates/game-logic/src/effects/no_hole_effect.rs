//! C#: Game.Logic/Effects/NoHoleEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/NoHoleEffect.cs:3 `class NoHoleEffect : AbstractEffect`
pub struct NoHoleEffect {
    pub me: Weak<NoHoleEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl NoHoleEffect {
    pub fn me(&self) -> Rc<NoHoleEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/NoHoleEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| NoHoleEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::NoHoleEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/NoHoleEffect.cs:38 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() <= 0 {
            self.stop();
        }
    }
}

impl Effect for NoHoleEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/NoHoleEffect.cs:13 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::NoHoleEffect).and_then(abstract_effect::downcast_effect::<NoHoleEffect>);
        if let Some(effect) = effect {
            effect.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/NoHoleEffect.cs:24 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        living.set_is_no_hole(true);
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.living().game().send_player_picture(living, 5, true);
    }
    /// C#: Effects/NoHoleEffect.cs:31 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.set_is_no_hole(false);
        living.living().game().send_player_picture(living, 5, false);
    }
}
