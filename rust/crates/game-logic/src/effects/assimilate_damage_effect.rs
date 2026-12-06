//! C#: Game.Logic/Effects/AssimilateDamageEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AssimilateDamageEffect.cs:7 `class AssimilateDamageEffect : BasePlayerEffect`
pub struct AssimilateDamageEffect {
    pub me: Weak<AssimilateDamageEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AssimilateDamageEffect {
    pub fn me(&self) -> Rc<AssimilateDamageEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AssimilateDamageEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AssimilateDamageEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AssimilateDamageEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AssimilateDamageEffect.cs:41 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        // unconditional draw
        let rnd = crate::rnd::next_max(100);
        let l = living.living();
        self.base.set_is_trigger(false);
        if rnd < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            self.base.set_is_trigger(true);
            l.effect_trigger.set(true);
            l.set_sync_at_time(true);
            if *damage_amount > self.count.get() {
                living.add_blood(self.count.get());
            } else {
                living.add_blood(*damage_amount);
            }
            l.set_sync_at_time(false);
            *damage_amount -= *damage_amount;
            *critical_amount -= *critical_amount;
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("AssimilateDamageEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
        }
    }
}

impl Effect for AssimilateDamageEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AssimilateDamageEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AssimilateDamageEffect).and_then(abstract_effect::downcast_effect::<AssimilateDamageEffect>);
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

impl PlayerEffect for AssimilateDamageEffect {
    /// C#: Effects/AssimilateDamageEffect.cs:31 (protected override)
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
    /// C#: Effects/AssimilateDamageEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.before_take_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
    }
}
