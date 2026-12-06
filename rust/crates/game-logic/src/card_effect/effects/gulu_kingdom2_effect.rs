//! C#: Game.Logic/CardEffect/Effects/GuluKingdom2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/GuluKingdom2Effect.cs:7 `class GuluKingdom2Effect : BaseCardEffect`
pub struct GuluKingdom2Effect {
    pub me: Weak<GuluKingdom2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
}

impl GuluKingdom2Effect {
    pub fn me(&self) -> Rc<GuluKingdom2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:13 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| GuluKingdom2Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::GuluKingdom2, info),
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
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:44 (private)
    pub fn change_property(&self, player: &Rc<dyn LivingObj>) {
        // PVE only: `player.Game is PVEGame && (player.Game as PVEGame).Info.ID == 1` is always false in Fighting (never a PVEGame)
        if false {
            player.as_player().expect("null: player as Player").add_dander(self.value.get() * 2);
        }
    }
}

impl CardEffect for GuluKingdom2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::GuluKingdom2).and_then(abstract_card_effect::downcast_card_effect::<GuluKingdom2Effect>);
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

impl PlayerCardEffect for GuluKingdom2Effect {
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:34 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "ChangeProperty"), move |l: &Rc<dyn LivingObj>| m.change_property(l));
    }
    /// C#: CardEffect/Effects/GuluKingdom2Effect.cs:39 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.begin_self_turn.remove(HandlerKey::of(self, "ChangeProperty"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
