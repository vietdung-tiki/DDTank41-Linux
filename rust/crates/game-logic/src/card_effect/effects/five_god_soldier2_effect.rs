//! C#: Game.Logic/CardEffect/Effects/FiveGodSoldier2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:7 `class FiveGodSoldier2Effect : BaseCardEffect`
pub struct FiveGodSoldier2Effect {
    pub me: Weak<FiveGodSoldier2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0.0)
    pub added: Cell<f64>,
}

impl FiveGodSoldier2Effect {
    pub fn me(&self) -> Rc<FiveGodSoldier2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| FiveGodSoldier2Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::FiveGodSoldier2, info),
            index_value: Cell::new(0),
            value: Cell::new(0),
            added: Cell::new(0.0),
        });
        e.index_value.set(index);
        let values: Vec<&str> = info.value.split('|').collect();
        if e.index_value.get() < values.len() as i32 {
            // int.Parse: FormatException -> panic; a negative index throws IndexOutOfRange in C# too
            e.value.set(values[e.index_value.get() as usize].trim().parse::<i32>().expect("FormatException: int.Parse"));
        }
        e
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:46 (private)
    pub fn player_after_killing_living(&self, player: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        // `player.Game is PVPGame`: always true (Fighting only builds BattleGame).
        // C# quirk: m_added is only set by ChangeProperty, which is never subscribed, so `m_added > 0.0` stays false.
        if player.living().game().is_match_or_freedom() && self.added.get() > 0.0 {
            self.added.set((self.value.get() * damage_amount / 100) as f64);
            player.living().set_sync_at_time(true);
            player.add_blood(crate::cast::to_i32(self.added.get()));
            player.living().set_sync_at_time(false);
        }
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:57 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        // never subscribed in C#
        if self.added.get() != 0.0 {
            player.add_max_blood(-self.value.get());
            self.added.set(0.0);
        }
        // `player.Game is PVPGame`: always true (Fighting only builds BattleGame)
        if player.game().is_match_or_freedom() {
            player.add_max_blood(self.value.get());
            self.added.set(self.value.get() as f64);
        }
    }
}

impl CardEffect for FiveGodSoldier2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::FiveGodSoldier2).and_then(abstract_card_effect::downcast_card_effect::<FiveGodSoldier2Effect>);
        if effect.is_some() {
            return true;
        }
        base_card_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_card_effect::base_stop(self)
    }
    fn pause(&self) -> bool {
        abstract_card_effect::base_pause(self)
    }
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_attached(self, living)
    }
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_removed(self, living)
    }
    fn on_paused(&self, living: &Rc<dyn LivingObj>) {
        base_card_effect::on_paused(self, living)
    }
}

impl PlayerCardEffect for FiveGodSoldier2Effect {
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.after_killing_living.add(HandlerKey::of(&*me, "Player_AfterKillingLiving"), move |a: &KillLivingArgs| m.player_after_killing_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: CardEffect/Effects/FiveGodSoldier2Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.after_killing_living.remove(HandlerKey::of(self, "Player_AfterKillingLiving"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
