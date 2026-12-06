//! C#: Game.Logic/CardEffect/Effects/RunRunChicken2Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/RunRunChicken2Effect.cs:7 `class RunRunChicken2Effect : BaseCardEffect`
pub struct RunRunChicken2Effect {
    pub me: Weak<RunRunChicken2Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0.0)
    pub added: Cell<f64>,
}

impl RunRunChicken2Effect {
    pub fn me(&self) -> Rc<RunRunChicken2Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/RunRunChicken2Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| RunRunChicken2Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::RunRunChicken2, info),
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
    /// C#: CardEffect/Effects/RunRunChicken2Effect.cs:46 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        if self.added.get() != 0.0 {
            player.base_guard.set(player.base_guard.get() - self.added.get());
            self.added.set(0.0);
        }
        // PVE only: `player.Game is PVEGame && (player.Game as PVEGame).Info.ID == 7` is always false in Fighting (never a PVEGame)
        if false {
            self.added.set(player.base_guard.get() * self.value.get() as f64 / 100.0);
            player.base_guard.set(player.base_guard.get() + self.added.get());
        }
    }
}

impl CardEffect for RunRunChicken2Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/RunRunChicken2Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::RunRunChicken2).and_then(abstract_card_effect::downcast_card_effect::<RunRunChicken2Effect>);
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

impl PlayerCardEffect for RunRunChicken2Effect {
    /// C#: CardEffect/Effects/RunRunChicken2Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_after_reset.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
    }
    /// C#: CardEffect/Effects/RunRunChicken2Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_after_reset.remove(HandlerKey::of(self, "ChangeProperty"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
