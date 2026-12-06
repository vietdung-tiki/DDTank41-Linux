//! C#: Game.Logic/CardEffect/Effects/FourArtifacts2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/FourArtifacts2Effect.cs:7 `class FourArtifacts2Effect : BaseCardEffect`
pub struct FourArtifacts2Effect {
    pub me: Weak<FourArtifacts2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
}

impl FourArtifacts2Effect {
    pub fn me(&self) -> Rc<FourArtifacts2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:13 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| FourArtifacts2Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::FourArtifacts2, info),
            index_value: Cell::new(0),
            value: Cell::new(0),
        });
        e.index_value.set(index);
        let values: Vec<&str> = info.value.split('|').collect();
        if e.index_value.get() < values.len() as i32 {
            // int.Parse: FormatException -> panic; a negative index throws IndexOutOfRange in C# too
            e.value.set(values[e.index_value.get() as usize].trim().parse::<i32>().expect("FormatException: int.Parse"));
        }
        e
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:44 (private)
    pub fn player_after_killing_living(&self, living: &Rc<dyn LivingObj>, target: &Rc<dyn LivingObj>, damage_amount: i32, critical_amount: i32) {
        // `living.Game is PVPGame`: always true (Fighting only builds BattleGame)
        if living.living().game().is_match_or_freedom() {
            living.as_player().expect("null: living as Player").add_dander(self.value.get());
        }
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:52 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        // never subscribed in C#
        // `living.Game is PVPGame`: always true (Fighting only builds BattleGame)
        if living.living().game().is_match_or_freedom() {
            living.as_player().expect("null: living as Player").add_dander(self.value.get());
        }
    }
}

impl CardEffect for FourArtifacts2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::FourArtifacts2).and_then(abstract_card_effect::downcast_card_effect::<FourArtifacts2Effect>);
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

impl PlayerCardEffect for FourArtifacts2Effect {
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.after_killing_living.add(HandlerKey::of(&*me, "Player_AfterKillingLiving"), move |a: &KillLivingArgs| m.player_after_killing_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    /// C#: CardEffect/Effects/FourArtifacts2Effect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        // C# quirk: `+=` instead of `-=`: subscribes the handler a second time instead of removing it.
        let me = self.me();
        let m = me.clone();
        player.after_killing_living.add(HandlerKey::of(&*me, "Player_AfterKillingLiving"), move |a: &KillLivingArgs| m.player_after_killing_living(&a.living, &a.target, a.damage_amount, a.critical_amount));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
