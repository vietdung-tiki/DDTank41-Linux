//! C#: Game.Logic/Effects/RecoverBloodEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/RecoverBloodEffect.cs:7 `class RecoverBloodEffect : BasePlayerEffect`
pub struct RecoverBloodEffect {
    pub me: Weak<RecoverBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl RecoverBloodEffect {
    pub fn me(&self) -> Rc<RecoverBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/RecoverBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| RecoverBloodEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::RecoverBloodEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/RecoverBloodEffect.cs:41
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        let l = living.living();
        if l.is_living() {
            self.base.set_is_trigger(false);
            if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
                l.defend_gem_limit.set(3);
                self.base.set_is_trigger(true);
                l.effect_trigger.set(true);
                l.set_sync_at_time(true);
                living.add_blood(self.count.get());
                l.set_sync_at_time(false);
                l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
                l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("RecoverBloodEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
            }
        }
    }
}

impl Effect for RecoverBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/RecoverBloodEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let recover_blood_effect = living.living().effect_list.get_of_type(EEffectType::RecoverBloodEffect).and_then(abstract_effect::downcast_effect::<RecoverBloodEffect>);
        let recover_blood_effect = match recover_blood_effect {
            None => return base_player_effect::base_start(self, living),
            Some(e) => e,
        };
        // C# quirk: the max goes to this (discarded) instance, the existing effect is unchanged.
        self.probability.set(if self.probability.get() > recover_blood_effect.probability.get() { self.probability.get() } else { recover_blood_effect.probability.get() });
        true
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

impl PlayerEffect for RecoverBloodEffect {
    /// C#: Effects/RecoverBloodEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.after_killed_by_living.add(HandlerKey::of(&*me, "ChangeProperty"), move |a: &KillLivingArgs| m.change_property(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: Effects/RecoverBloodEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.after_killed_by_living.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
