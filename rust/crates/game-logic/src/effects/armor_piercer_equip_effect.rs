//! C#: Game.Logic/Effects/ArmorPiercerEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/ArmorPiercerEquipEffect.cs:7 `class ArmorPiercerEquipEffect : BasePlayerEffect`
pub struct ArmorPiercerEquipEffect {
    pub me: Weak<ArmorPiercerEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl ArmorPiercerEquipEffect {
    pub fn me(&self) -> Rc<ArmorPiercerEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ArmorPiercerEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ArmorPiercer),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        player.flying_partical.set(0);
        player.ignore_armor.set(false);
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:49 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        self.base.set_is_trigger(false);
        // two draws in one && chain: the second only if the first three operands pass
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 && crate::rnd::next_max(100) < self.probability.get() {
            player.attack_gem_limit.set(5);
            player.flying_partical.set(65);
            player.ignore_armor.set(true);
            player.effect_trigger.set(true);
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("ArmorPiercerEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for ArmorPiercerEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::ArmorPiercer).and_then(abstract_effect::downcast_effect::<ArmorPiercerEquipEffect>);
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

impl PlayerEffect for ArmorPiercerEquipEffect {
    /// C#: Effects/ArmorPiercerEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        let m = me.clone();
        player.after_player_shooted.add(HandlerKey::of(&*me, "player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
    }
    /// C#: Effects/ArmorPiercerEquipEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        // C# quirk: `PlayerShoot += ChangeProperty` (not `-=`): subscribes the handler again instead of removing it.
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        player.after_player_shooted.remove(HandlerKey::of(self, "player_AfterPlayerShooted"));
    }
}
