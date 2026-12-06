//! C#: Game.Logic/Effects/ReflexDamageEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ReflexDamageEquipEffect.cs:6 `class ReflexDamageEquipEffect : BasePlayerEffect`
pub struct ReflexDamageEquipEffect {
    pub me: Weak<ReflexDamageEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count
    pub count: Cell<i32>,
    /// C#: 10 m_probability
    pub probability: Cell<i32>,
}

impl ReflexDamageEquipEffect {
    pub fn me(&self) -> Rc<ReflexDamageEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:12 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ReflexDamageEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ReflexDamageEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:19
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            self.base.set_is_trigger(true);
            l.effect_trigger.set(true);
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("ReflexDamageEquipEffect.Success", &[&self.count.get()]));
        }
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:42 (private)
    pub fn player_after_killed_by_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        if self.base.is_trigger() {
            target.add_blood(-self.count.get());
        }
    }
}

impl Effect for ReflexDamageEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:50 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::ReflexDamageEquipEffect).and_then(abstract_effect::downcast_effect::<ReflexDamageEquipEffect>);
        if let Some(of_type) = of_type {
            of_type.probability.set(if self.probability.get() > of_type.probability.get() { self.probability.get() } else { of_type.probability.get() });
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

impl PlayerEffect for ReflexDamageEquipEffect {
    /// C#: Effects/ReflexDamageEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_attacked.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
        let m = me.clone();
        player.after_killed_by_living.add(HandlerKey::of(&*me, "player_AfterKilledByLiving"), move |a: &KillLivingArgs| m.player_after_killed_by_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: Effects/ReflexDamageEquipEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_attacked.remove(HandlerKey::of(self, "ChangeProperty"));
        // C# quirk: AfterKilledByLiving is never unsubscribed.
    }
}
