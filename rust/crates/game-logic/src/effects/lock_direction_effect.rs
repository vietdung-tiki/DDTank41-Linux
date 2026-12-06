//! C#: Game.Logic/Effects/LockDirectionEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/LockDirectionEffect.cs:3 `class LockDirectionEffect : AbstractEffect`
pub struct LockDirectionEffect {
    pub me: Weak<LockDirectionEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 5 m_count
    pub count: Cell<i32>,
}

impl LockDirectionEffect {
    pub fn me(&self) -> Rc<LockDirectionEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/LockDirectionEffect.cs:7 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| LockDirectionEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::LockDirectionEffect),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/LockDirectionEffect.cs:36 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() < 0 {
            self.stop();
        }
    }
}

impl Effect for LockDirectionEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/LockDirectionEffect.cs:13 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::LockDirectionEffect).and_then(abstract_effect::downcast_effect::<LockDirectionEffect>);
        if let Some(effect) = effect {
            effect.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/LockDirectionEffect.cs:24 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.living().game().send_player_picture(living, 3, true);
    }
    /// C#: Effects/LockDirectionEffect.cs:30 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.living().game().send_player_picture(living, 3, false);
    }
}
