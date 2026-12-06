//! C#: Game.Logic/Effects/ReduceStrengthEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::effects::reduce_strength_effect::ReduceStrengthEffect;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/ReduceStrengthEquipEffect.cs:7 `class ReduceStrengthEquipEffect : BasePlayerEffect`
pub struct ReduceStrengthEquipEffect {
    pub me: Weak<ReduceStrengthEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl ReduceStrengthEquipEffect {
    pub fn me(&self) -> Rc<ReduceStrengthEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ReduceStrengthEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ReduceStrengthEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ReduceStrengthEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/ReduceStrengthEquipEffect.cs:37 (private)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        if self.base.is_trigger() {
            target.add_effect(&(ReduceStrengthEffect::new(2, self.count.get()) as Rc<dyn Effect>), 0);
        }
    }
    /// C#: Effects/ReduceStrengthEquipEffect.cs:51 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        self.base.set_is_trigger(false);
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 {
            player.attack_gem_limit.set(4);
            self.base.set_is_trigger(true);
            player.effect_trigger.set(true);
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("ReduceStrengthEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for ReduceStrengthEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ReduceStrengthEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::ReduceStrengthEquipEffect).and_then(abstract_effect::downcast_effect::<ReduceStrengthEquipEffect>);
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

impl PlayerEffect for ReduceStrengthEquipEffect {
    /// C#: Effects/ReduceStrengthEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        let m = me.clone();
        player.after_killing_living.add(HandlerKey::of(&*me, "player_AfterKillingLiving"), move |a: &KillLivingArgs| m.player_after_killing_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: Effects/ReduceStrengthEquipEffect.cs:45 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
        player.after_killing_living.remove(HandlerKey::of(self, "player_AfterKillingLiving"));
    }
}
