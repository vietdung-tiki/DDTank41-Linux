//! C#: Game.Logic/Effects/AddDefenceEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AddDefenceEffect.cs:7 `class AddDefenceEffect : BasePlayerEffect`
pub struct AddDefenceEffect {
    pub me: Weak<AddDefenceEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count
    pub count: Cell<i32>,
    /// C#: 11 m_probability
    pub probability: Cell<i32>,
    /// C#: 13 m_added
    pub added: Cell<i32>,
}

impl AddDefenceEffect {
    pub fn me(&self) -> Rc<AddDefenceEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddDefenceEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddDefenceEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddDefenceEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            added: Cell::new(0),
        })
    }
    /// C#: Effects/AddDefenceEffect.cs:44
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        l.defence.set(l.defence.get() - self.added.get() as f64);
        self.added.set(0);
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            self.base.set_is_trigger(true);
            l.defence.set(l.defence.get() + self.count.get() as f64);
            self.added.set(self.count.get());
            l.effect_trigger.set(true);
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("AddDefenceEffect.msg", &[]), 9, 1000, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AddDefenceEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddDefenceEffect.cs:23 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddDefenceEffect).and_then(abstract_effect::downcast_effect::<AddDefenceEffect>);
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

impl PlayerEffect for AddDefenceEffect {
    /// C#: Effects/AddDefenceEffect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_attacked.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: Effects/AddDefenceEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_attacked.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
