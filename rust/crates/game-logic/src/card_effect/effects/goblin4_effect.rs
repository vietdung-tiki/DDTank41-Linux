//! C#: Game.Logic/CardEffect/Effects/Goblin4Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/Goblin4Effect.cs:7 `class Goblin4Effect : BaseCardEffect`
pub struct Goblin4Effect {
    pub me: Weak<Goblin4Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl Goblin4Effect {
    pub fn me(&self) -> Rc<Goblin4Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/Goblin4Effect.cs:15 property `ReduceValue`
    pub fn reduce_value(&self) -> i32 { self.added.get() }
    /// C#: CardEffect/Effects/Goblin4Effect.cs:17 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| Goblin4Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::Goblin4, info),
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
    /// C#: CardEffect/Effects/Goblin4Effect.cs:48 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        if self.added.get() != 0 {
            self.added.set(0);
        }
        // PVE only: `player.Game is PVEGame && (player.Game as PVEGame).Info.ID == 5` is always false in Fighting (never a PVEGame)
        if false {
            self.added.set(self.value.get());
        }
    }
}

impl CardEffect for Goblin4Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/Goblin4Effect.cs:28 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::Goblin4).and_then(abstract_card_effect::downcast_card_effect::<Goblin4Effect>);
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

impl PlayerCardEffect for Goblin4Effect {
    /// C#: CardEffect/Effects/Goblin4Effect.cs:38 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_after_reset.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
    }
    /// C#: CardEffect/Effects/Goblin4Effect.cs:43 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_after_reset.remove(HandlerKey::of(self, "ChangeProperty"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
