//! C#: Game.Logic/Effects/AvoidDamageEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AvoidDamageEffect.cs:7 `class AvoidDamageEffect : BasePlayerEffect`
pub struct AvoidDamageEffect {
    pub me: Weak<AvoidDamageEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AvoidDamageEffect {
    pub fn me(&self) -> Rc<AvoidDamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AvoidDamageEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AvoidDamageEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AvoidDamageEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AvoidDamageEffect.cs:41 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        let l = living.living();
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            self.base.set_is_trigger(true);
            l.effect_trigger.set(true);
            *damage_amount = *damage_amount * (100 - self.count.get()) / 100;
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("AvoidDamageEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AvoidDamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AvoidDamageEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AvoidDamageEffect).and_then(abstract_effect::downcast_effect::<AvoidDamageEffect>);
        if let Some(effect) = effect {
            effect.probability.set(if self.probability.get() > effect.probability.get() { self.probability.get() } else { effect.probability.get() });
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

impl PlayerEffect for AvoidDamageEffect {
    /// C#: Effects/AvoidDamageEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.before_take_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
    }
    /// C#: Effects/AvoidDamageEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.before_take_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
    }
}
