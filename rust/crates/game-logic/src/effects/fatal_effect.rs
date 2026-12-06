//! C#: Game.Logic/Effects/FatalEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/FatalEffect.cs:7 `class FatalEffect : BasePlayerEffect`
pub struct FatalEffect {
    pub me: Weak<FatalEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_saycount (= 0)
    pub saycount: Cell<i32>,
}

impl FatalEffect {
    pub fn me(&self) -> Rc<FatalEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/FatalEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| FatalEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::FatalEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            saycount: Cell::new(0),
        })
    }
    /// C#: Effects/FatalEffect.cs:49 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        self.base.set_is_trigger(false);
        player.control_ball.set(false);
        player.effect_trigger.set(false);
    }
    /// C#: Effects/FatalEffect.cs:56 (private)
    pub fn player_begin_next_turn(&self, living: &Rc<dyn LivingObj>) {
        self.saycount.set(0);
    }
    /// C#: Effects/FatalEffect.cs:61 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        if self.base.is_trigger() && living.as_player().is_some() && self.probability.get() != 15112004 {
            *damage_amount = *damage_amount * (100 - self.count.get()) / 100;
        }
    }
    /// C#: Effects/FatalEffect.cs:69 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        self.saycount.set(self.saycount.get() + 1);
        self.base.set_is_trigger(false);
        if self.probability.get() == 15112004 {
            if !player.current_ball().expect("null: CurrentBall").is_special() {
                player.shoot_movie_delay.set(50);
                self.base.set_is_trigger(true);
                if player.current_ball().expect("null: CurrentBall").id != 3 {
                    player.control_ball.set(true);
                }
                if self.saycount.get() == 1 {
                    player.effect_trigger.set(true);
                    player.game().send_equip_effect(&player.me_living(), "Tân thủ nên được quyền lợi hiệu ứng dẫn đường!");
                }
            }
        } else if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 {
            player.attack_gem_limit.set(4);
            player.shoot_movie_delay.set(50);
            self.base.set_is_trigger(true);
            if player.current_ball().expect("null: CurrentBall").id != 3 {
                player.control_ball.set(true);
            }
            if self.saycount.get() == 1 {
                player.effect_trigger.set(true);
                player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
                player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("FatalEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
            }
        }
    }
}

impl Effect for FatalEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/FatalEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::FatalEffect).and_then(abstract_effect::downcast_effect::<FatalEffect>);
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

impl PlayerEffect for FatalEffect {
    /// C#: Effects/FatalEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        let m = me.clone();
        player.take_player_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
        let m = me.clone();
        player.begin_next_turn.add(HandlerKey::of(&*me, "player_BeginNextTurn"), move |l: &Rc<dyn LivingObj>| m.player_begin_next_turn(l));
        let m = me.clone();
        player.after_player_shooted.add(HandlerKey::of(&*me, "player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
    }
    /// C#: Effects/FatalEffect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
        player.take_player_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
        player.begin_next_turn.remove(HandlerKey::of(self, "player_BeginNextTurn"));
        player.after_player_shooted.remove(HandlerKey::of(self, "player_AfterPlayerShooted"));
    }
}
