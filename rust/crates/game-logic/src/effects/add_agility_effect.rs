//! C#: Game.Logic/Effects/AddAgilityEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddAgilityEffect.cs:6 `class AddAgilityEffect : BasePlayerEffect`
pub struct AddAgilityEffect {
    pub me: Weak<AddAgilityEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 8 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 10 m_probablity (= 0)
    pub probablity: Cell<i32>,
    /// C#: 12 m_added (= 0)
    pub added: Cell<i32>,
}

impl AddAgilityEffect {
    pub fn me(&self) -> Rc<AddAgilityEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddAgilityEffect.cs:14 (constructor)
    pub fn new(count: i32, probability: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddAgilityEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddAgilityEffect),
            count: Cell::new(count),
            probablity: Cell::new(probability),
            added: Cell::new(0),
        })
    }
    /// C#: Effects/AddAgilityEffect.cs:42 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>) {
        let l = living.living();
        l.agility.set(l.agility.get() - self.added.get() as f64);
        self.added.set(0);
        self.base.set_is_trigger(false);
        if crate::rnd::next_max(100) < self.probablity.get() {
            l.effect_trigger.set(true);
            self.base.set_is_trigger(true);
            l.agility.set(l.agility.get() + self.count.get() as f64);
            self.added.set(self.count.get());
            l.game().send_equip_effect(living, &LanguageMgr::get_translation("AddAgilityEffect.Success", &[&self.count.get()]));
        }
    }
}

impl Effect for AddAgilityEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddAgilityEffect.cs:21 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddAgilityEffect).and_then(abstract_effect::downcast_effect::<AddAgilityEffect>);
        if let Some(effect) = effect {
            // C# quirk: the max goes to this (discarded) instance, the existing effect is unchanged.
            self.probablity.set(if self.probablity.get() > effect.probablity.get() { self.probablity.get() } else { effect.probablity.get() });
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

impl PlayerEffect for AddAgilityEffect {
    /// C#: Effects/AddAgilityEffect.cs:32 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_attacking.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: Effects/AddAgilityEffect.cs:37 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_attacking.remove(HandlerKey::of(self, "ChangeProperty"));
    }
}
