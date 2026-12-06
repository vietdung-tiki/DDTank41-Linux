//! C#: Game.Logic/Effects/NoHoleEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::effects::no_hole_effect::NoHoleEffect;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/NoHoleEquipEffect.cs:9 `class NoHoleEquipEffect : BasePlayerEffect`
pub struct NoHoleEquipEffect {
    pub me: Weak<NoHoleEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 11 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 13 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl NoHoleEquipEffect {
    pub fn me(&self) -> Rc<NoHoleEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/NoHoleEquipEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| NoHoleEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::NoHoleEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/NoHoleEquipEffect.cs:45 (private)
    pub fn player_after_killed_by_living(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            l.effect_trigger.set(true);
            NoHoleEffect::new(1).start(living);
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("NoHoleEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for NoHoleEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/NoHoleEquipEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::NoHoleEquipEffect).and_then(abstract_effect::downcast_effect::<NoHoleEquipEffect>);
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

impl PlayerEffect for NoHoleEquipEffect {
    /// C#: Effects/NoHoleEquipEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.collid_by_object.add(HandlerKey::of(&*me, "player_AfterKilledByLiving"), move |p: &Rc<Player>| m.player_after_killed_by_living(&p.me_living()));
    }
    /// C#: Effects/NoHoleEquipEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.collid_by_object.remove(HandlerKey::of(self, "player_AfterKilledByLiving"));
    }
}
