//! C#: Game.Logic/Effects/AddDanderEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AddDanderEquipEffect.cs:7 `class AddDanderEquipEffect : BasePlayerEffect`
pub struct AddDanderEquipEffect {
    pub me: Weak<AddDanderEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AddDanderEquipEffect {
    pub fn me(&self) -> Rc<AddDanderEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddDanderEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddDanderEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddDander),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AddDanderEquipEffect.cs:41 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probability.get() && l.defend_gem_limit.get() == 0 {
            l.defend_gem_limit.set(3);
            self.base.set_is_trigger(true);
            if let Some(player) = living.as_player() {
                player.add_dander(self.count.get());
            }
            l.effect_trigger.set(true);
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("DefenceEffect.Success", &[]));
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("AddDanderEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AddDanderEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddDanderEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddDander).and_then(abstract_effect::downcast_effect::<AddDanderEquipEffect>);
        if let Some(effect) = effect {
            // C# quirk: the max goes to this (discarded) instance, the existing effect is unchanged.
            self.probability.set(if self.probability.get() > effect.probability.get() { self.probability.get() } else { effect.probability.get() });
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

impl PlayerEffect for AddDanderEquipEffect {
    /// C#: Effects/AddDanderEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_attacked.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: Effects/AddDanderEquipEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_attacked.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
