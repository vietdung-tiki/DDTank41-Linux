//! C#: Game.Logic/Effects/AddGuardEquipEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/AddGuardEquipEffect.cs:5 `class AddGuardEquipEffect : BasePlayerEffect`
pub struct AddGuardEquipEffect {
    pub me: Weak<AddGuardEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
    /// C#: 9 m_probability
    pub probability: Cell<i32>,
    /// C#: 11 m_isArrmor
    pub is_arrmor: Cell<bool>,
}

impl AddGuardEquipEffect {
    pub fn me(&self) -> Rc<AddGuardEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddGuardEquipEffect.cs:13 (constructor)
    pub fn new(count: i32, probability: i32, is_arrmor: bool) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddGuardEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddGuardEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            is_arrmor: Cell::new(is_arrmor),
        })
    }
    /// C#: Effects/AddGuardEquipEffect.cs:37 (private)
    pub fn player_before_take_damage(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        // C# quirk: m_count is subtracted twice.
        *damage_amount -= self.count.get();
        *damage_amount -= self.count.get();
        if *damage_amount <= 0 {
            *damage_amount = 1;
        }
    }
    /// C#: Effects/AddGuardEquipEffect.cs:46 (private)
    pub fn player_self_turn(&self, living: &Rc<dyn LivingObj>) {
        self.probability.set(self.probability.get() - 1);
        if self.probability.get() < 0 {
            self.stop();
        }
    }
}

impl Effect for AddGuardEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddGuardEquipEffect.cs:55 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::AddGuardEquipEffect).and_then(abstract_effect::downcast_effect::<AddGuardEquipEffect>);
        if let Some(of_type) = of_type {
            of_type.probability.set(self.probability.get());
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

impl PlayerEffect for AddGuardEquipEffect {
    /// C#: Effects/AddGuardEquipEffect.cs:21 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        player.add_armor.set(true);
        let me = self.me();
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "player_SelfTurn"), move |l: &Rc<dyn LivingObj>| m.player_self_turn(l));
        let m = me.clone();
        player.before_take_damage.add(HandlerKey::of(&*me, "player_BeforeTakeDamage"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.player_before_take_damage(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
        player.game().send_player_picture(&player.me_living(), 6, true);
    }
    /// C#: Effects/AddGuardEquipEffect.cs:29 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.add_armor.set(false);
        player.begin_self_turn.remove(HandlerKey::of(self, "player_SelfTurn"));
        player.before_take_damage.remove(HandlerKey::of(self, "player_BeforeTakeDamage"));
        player.game().send_player_picture(&player.me_living(), 6, false);
    }
}
