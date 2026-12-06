//! C#: Game.Logic/Effects/AtomBombEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AtomBombEquipEffect.cs:7 `class AtomBombEquipEffect : BasePlayerEffect`
pub struct AtomBombEquipEffect {
    pub me: Weak<AtomBombEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AtomBombEquipEffect {
    pub fn me(&self) -> Rc<AtomBombEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AtomBombEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AtomBombEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AtomBomb),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AtomBombEquipEffect.cs:41 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        // two draws in one && chain: the second only if the first three operands pass
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 && crate::rnd::next_max(100) < self.probability.get() {
            player.set_ball(4);
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("AtomBombEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AtomBombEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AtomBombEquipEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AtomBomb).and_then(abstract_effect::downcast_effect::<AtomBombEquipEffect>);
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

impl PlayerEffect for AtomBombEquipEffect {
    /// C#: Effects/AtomBombEquipEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
    }
    /// C#: Effects/AtomBombEquipEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
