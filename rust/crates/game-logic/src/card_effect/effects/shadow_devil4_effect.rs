//! C#: Game.Logic/CardEffect/Effects/ShadowDevil4Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/ShadowDevil4Effect.cs:7 `class ShadowDevil4Effect : BaseCardEffect`
pub struct ShadowDevil4Effect {
    pub me: Weak<ShadowDevil4Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl ShadowDevil4Effect {
    pub fn me(&self) -> Rc<ShadowDevil4Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/ShadowDevil4Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| ShadowDevil4Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::ShadowDevil4, info),
            index_value: Cell::new(0),
            value: Cell::new(0),
            added: Cell::new(0),
        });
        e.index_value.set(index);
        let values: Vec<&str> = info.value.split('|').collect();
        if e.index_value.get() < values.len() as i32 {
            // int.Parse: FormatException -> panic; a negative index throws IndexOutOfRange in C# too
            e.value.set(values[e.index_value.get() as usize].trim().parse::<i32>().expect("FormatException: int.Parse"));
        }
        e
    }
    /// C#: CardEffect/Effects/ShadowDevil4Effect.cs:46 (private)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        // PVE only: `living.Game is PVEGame && (living.Game as PVEGame).Info.ID == 4 && criticalAmount > 0` is
        // always false in Fighting. Its body, `criticalAmount += m_value;`, only changes the by-value parameter
        // (C# quirk: no effect either way).
    }
}

impl CardEffect for ShadowDevil4Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/ShadowDevil4Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::ShadowDevil4).and_then(abstract_card_effect::downcast_card_effect::<ShadowDevil4Effect>);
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

impl PlayerCardEffect for ShadowDevil4Effect {
    /// C#: CardEffect/Effects/ShadowDevil4Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.after_killing_living.add(HandlerKey::of(&*me, "Player_AfterKillingLiving"), move |a: &KillLivingArgs| m.player_after_killing_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: CardEffect/Effects/ShadowDevil4Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.after_killing_living.remove(HandlerKey::of(self, "Player_AfterKillingLiving"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
