//! C#: Game.Logic/Effects/HideEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/HideEffect.cs:3 `class HideEffect : AbstractEffect`
pub struct HideEffect {
    pub me: Weak<HideEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl HideEffect {
    pub fn me(&self) -> Rc<HideEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/HideEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| HideEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::HideEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/HideEffect.cs:25 (private)
    pub fn player_begin_fitting(&self, player: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() <= 0 {
            self.stop();
        }
    }
}

impl Effect for HideEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/HideEffect.cs:34 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::HideEffect).and_then(abstract_effect::downcast_effect::<HideEffect>);
        if let Some(of_type) = of_type {
            of_type.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/HideEffect.cs:13 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.set_is_hide(true);
    }
    /// C#: Effects/HideEffect.cs:19 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        // C# quirk: `BeginSelfTurn += player_BeginFitting` (not `-=`): subscribes the handler again instead of removing it.
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.set_is_hide(false);
    }
}
