//! C#: Game.Logic/CardEffect/Effects/WarriorsArena5Effect.cs (complete skeleton).

use crate::prelude::*;

/// C#: CardEffect/Effects/WarriorsArena5Effect.cs:7 `class WarriorsArena5Effect : BaseCardEffect`
pub struct WarriorsArena5Effect {
    pub me: Weak<WarriorsArena5Effect>,
    /// `BaseCardEffect` part (type, living, IsTrigger, BuffInfo)
    pub base: AbstractCardEffectData,
    /// C#: 9 m_indexValue (= 0)
    pub index_value: Cell<i32>,
    /// C#: 11 m_value (= 0)
    pub value: Cell<i32>,
    /// C#: 13 m_added (= 0)
    pub added: Cell<i32>,
}

impl WarriorsArena5Effect {
    pub fn me(&self) -> Rc<WarriorsArena5Effect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: CardEffect/Effects/WarriorsArena5Effect.cs:15 (constructor)
    pub fn new(index: i32, info: &'static CardBuffInfo) -> Rc<Self> {
        // AbstractCardEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        let e = Rc::new_cyclic(|me| WarriorsArena5Effect {
            me: me.clone(),
            base: AbstractCardEffectData::new(ECardEffectType::WarriorsArena5, info),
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
    /// C#: CardEffect/Effects/WarriorsArena5Effect.cs:46 (private)
    pub fn change_property(&self, living: &Rc<dyn LivingObj>, source: &Rc<dyn LivingObj>, damage_amount: &mut i32, critical_amount: &mut i32) {
        if self.added.get() != 0 {
            self.added.set(0);
        }
        let game = living.living().game();
        if game.is_pve_game() && game.pve_info_id() == 13 {
            if let Some(boss) = living.as_simple_boss() {
                match boss.npc_info().id {
                    13007 | 13107 | 13207 | 13307 | 13407 => {
                        *damage_amount -= self.value.get();
                    }
                    _ => {}
                }
            }
        }
    }
}

impl CardEffect for WarriorsArena5Effect {
    fn ace(&self) -> &AbstractCardEffectData {
        &self.base
    }
    fn me_card_effect(&self) -> Rc<dyn CardEffect> {
        self.me()
    }
    /// C#: CardEffect/Effects/WarriorsArena5Effect.cs:26 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().card_effect_list.get_of_type(ECardEffectType::WarriorsArena5).and_then(abstract_card_effect::downcast_card_effect::<WarriorsArena5Effect>);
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

impl PlayerCardEffect for WarriorsArena5Effect {
    /// C#: CardEffect/Effects/WarriorsArena5Effect.cs:36 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.before_take_damage.add(HandlerKey::of(&*me, "ChangeProperty"), move |a: &LivingTakedDamageArgs| {
            let (mut d, mut c) = (a.damage_amount.get(), a.critical_amount.get());
            m.change_property(&a.living, &a.source, &mut d, &mut c);
            a.damage_amount.set(d);
            a.critical_amount.set(c);
        });
    }
    /// C#: CardEffect/Effects/WarriorsArena5Effect.cs:41 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.before_take_damage.remove(HandlerKey::of(self, "ChangeProperty"));
    }
    fn on_paused_on_player(&self, player: &Rc<Player>) {
        
    }
}
