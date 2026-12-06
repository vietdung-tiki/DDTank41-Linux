//! C#: Game.Logic/Effects/AddBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddBloodEffect.cs:6 `class AddBloodEffect : BasePlayerEffect`
pub struct AddBloodEffect {
    pub me: Weak<AddBloodEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 10 m_probability (= 0)
    pub probability: Cell<i32>,
}

impl AddBloodEffect {
    pub fn me(&self) -> Rc<AddBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddBloodEffect.cs:12 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddBloodEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddBloodEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
        })
    }
    /// C#: Effects/AddBloodEffect.cs:42
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probability.get() {
            self.base.set_is_trigger(true);
            l.effect_trigger.set(true);
            l.set_blood(l.blood() + self.count.get());
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("AddBloodEffect.Success", &[&self.count.get()]));
        }
    }
}

impl Effect for AddBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddBloodEffect.cs:19 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddBloodEffect).and_then(abstract_effect::downcast_effect::<AddBloodEffect>);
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

impl PlayerEffect for AddBloodEffect {
    /// C#: Effects/AddBloodEffect.cs:30 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(&p.me_living()));
        let m = me.clone();
        player.begin_attacked.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: Effects/AddBloodEffect.cs:36 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
        player.begin_attacked.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
