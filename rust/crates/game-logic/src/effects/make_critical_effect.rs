//! C#: Game.Logic/Effects/MakeCriticalEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/MakeCriticalEffect.cs:7 `class MakeCriticalEffect : BasePlayerEffect`
pub struct MakeCriticalEffect {
    pub me: Weak<MakeCriticalEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl MakeCriticalEffect {
    pub fn me(&self) -> Rc<MakeCriticalEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/MakeCriticalEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| MakeCriticalEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::MakeCriticalEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/MakeCriticalEffect.cs:43 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        player.flying_partical.set(0);
    }
    /// C#: Effects/MakeCriticalEffect.cs:48 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        let l = living.living();
        self.base.set_is_trigger(false);
        // `(living as Player)`: a null cast throws NullReferenceException.
        if !living.as_player().expect("null: living as Player").current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && l.attack_gem_limit.get() == 0 {
            l.attack_gem_limit.set(4);
            self.base.set_is_trigger(true);
            l.effect_trigger.set(true);
            *critical_amount = crate::cast::to_i32(0.5 + l.lucky.get() * 0.0005 * (*damage_amount as f64));
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            l.flying_partical.set(65);
            l.game().add_action(&(LivingSayAction::new(living, &LanguageMgr::get_translation("MakeCriticalEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for MakeCriticalEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/MakeCriticalEffect.cs:20 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::MakeCriticalEffect).and_then(abstract_effect::downcast_effect::<MakeCriticalEffect>);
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

impl PlayerEffect for MakeCriticalEffect {
    /// C#: Effects/MakeCriticalEffect.cs:31 (protected override)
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
        player.after_player_shooted.add(HandlerKey::of(&*me, "player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
    }
    /// C#: Effects/MakeCriticalEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.take_player_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
        player.after_player_shooted.remove(HandlerKey::of(self, "player_AfterPlayerShooted"));
    }
}
