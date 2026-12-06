//! C#: Game.Logic/Effects/AddAttackEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AddAttackEffect.cs:7 `class AddAttackEffect : BasePlayerEffect`
pub struct AddAttackEffect {
    pub me: Weak<AddAttackEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl AddAttackEffect {
    pub fn me(&self) -> Rc<AddAttackEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddAttackEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddAttackEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddAttackEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            added: Cell::new(0),
        })
    }
    /// C#: Effects/AddAttackEffect.cs:45 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        player.flying_partical.set(0);
    }
    /// C#: Effects/AddAttackEffect.cs:50 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        player.attack.set(player.attack.get() - self.added.get() as f64);
        self.added.set(0);
        self.base.set_is_trigger(false);
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 {
            player.attack_gem_limit.set(4);
            player.flying_partical.set(65);
            self.base.set_is_trigger(true);
            player.effect_trigger.set(true);
            player.attack.set(player.attack.get() + self.count.get() as f64);
            self.added.set(self.count.get());
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("AddAttackEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AddAttackEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddAttackEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddAttackEffect).and_then(abstract_effect::downcast_effect::<AddAttackEffect>);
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

impl PlayerEffect for AddAttackEffect {
    /// C#: Effects/AddAttackEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        let m = me.clone();
        player.after_player_shooted.add(HandlerKey::of(&*me, "player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
    }
    /// C#: Effects/AddAttackEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
        player.after_player_shooted.remove(HandlerKey::of(self, "player_AfterPlayerShooted"));
    }
}
