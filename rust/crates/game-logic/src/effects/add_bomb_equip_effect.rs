//! C#: Game.Logic/Effects/AddBombEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AddBombEquipEffect.cs:7 `class AddBombEquipEffect : BasePlayerEffect`
pub struct AddBombEquipEffect {
    pub me: Weak<AddBombEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 9 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 11 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 13 m_show (= false)
    pub show: Cell<bool>,
}

impl AddBombEquipEffect {
    pub fn me(&self) -> Rc<AddBombEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBombEquipEffect.cs:15 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddBombEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddBombEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            show: Cell::new(false),
        })
    }
    /// C#: Effects/AddBombEquipEffect.cs:45 (private)
    pub fn player_shot(&self, player: &Rc<Player>) {
        if self.base.is_trigger() && self.show.get() {
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("AddBombEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            self.show.set(false);
        }
    }
    /// C#: Effects/AddBombEquipEffect.cs:55 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        self.base.set_is_trigger(false);
        // `(living as Player)`: a null cast throws NullReferenceException.
        let player = living.as_player().expect("null: living as Player");
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && l.attack_gem_limit.get() == 0 {
            self.show.set(true);
            l.attack_gem_limit.set(4);
            self.base.set_is_trigger(true);
            player.set_shoot_count(player.shoot_count() + self.count.get());
            l.effect_trigger.set(true);
        }
    }
}

impl Effect for AddBombEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBombEquipEffect.cs:22 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddBombEquipEffect).and_then(abstract_effect::downcast_effect::<AddBombEquipEffect>);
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

impl PlayerEffect for AddBombEquipEffect {
    /// C#: Effects/AddBombEquipEffect.cs:33 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "playerShot"), move |p: &Rc<Player>| m.player_shot(p));
        let m = me.clone();
        player.begin_attacking.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: Effects/AddBombEquipEffect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "playerShot"));
        player.begin_attacking.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
