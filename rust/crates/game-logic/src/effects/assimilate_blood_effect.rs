//! C#: Game.Logic/Effects/AssimilateBloodEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AssimilateBloodEffect.cs:7 `class AssimilateBloodEffect : BasePlayerEffect`
pub struct AssimilateBloodEffect {
    pub me: Weak<AssimilateBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AssimilateBloodEffect {
    pub fn me(&self) -> Rc<AssimilateBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AssimilateBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AssimilateBloodEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AssimilateBloodEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AssimilateBloodEffect.cs:43 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        let l = living.living();
        if l.is_living() && self.base.is_trigger() {
            l.set_sync_at_time(true);
            living.add_blood(*damage_amount * self.count.get() / 100);
            l.set_sync_at_time(false);
        }
    }
    /// C#: Effects/AssimilateBloodEffect.cs:53 (private)
    pub fn player_player_shoot(&self, player: &Rc<Player>) {
        self.base.set_is_trigger(false);
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 {
            player.attack_gem_limit.set(4);
            self.base.set_is_trigger(true);
            player.effect_trigger.set(true);
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("AssimilateBloodEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AssimilateBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AssimilateBloodEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AssimilateBloodEffect).and_then(abstract_effect::downcast_effect::<AssimilateBloodEffect>);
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

impl PlayerEffect for AssimilateBloodEffect {
    /// C#: Effects/AssimilateBloodEffect.cs:31 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.take_player_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "player_PlayerShoot"), move |p: &Rc<Player>| m.player_player_shoot(p));
    }
    /// C#: Effects/AssimilateBloodEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.take_player_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
        player.player_shoot.remove(HandlerKey::of(self, "player_PlayerShoot"));
    }
}
