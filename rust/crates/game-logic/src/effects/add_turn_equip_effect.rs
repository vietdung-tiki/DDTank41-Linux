//! C#: Game.Logic/Effects/AddTurnEquipEffect.cs (complete skeleton).

use crate::prelude::*;
use crate::actions::living_say_action::LivingSayAction;

/// C#: Effects/AddTurnEquipEffect.cs:8 `class AddTurnEquipEffect : BasePlayerEffect`
pub struct AddTurnEquipEffect {
    pub me: Weak<AddTurnEquipEffect>,
    /// `BasePlayerEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 10 m_count (= 0)
    pub count: Cell<i32>,
    /// C#: 12 m_probability (= 0)
    pub probability: Cell<i32>,
    /// C#: 14 m_templateID (= 0)
    pub template_id: Cell<i32>,
}

impl AddTurnEquipEffect {
    pub fn me(&self) -> Rc<AddTurnEquipEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/AddTurnEquipEffect.cs:16 (constructor)
    pub fn new(count: i32, probability: i32, template_id: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| AddTurnEquipEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::AddTurnEquipEffect),
            count: Cell::new(count),
            probability: Cell::new(probability),
            template_id: Cell::new(template_id),
        })
    }
    /// C#: Effects/AddTurnEquipEffect.cs:42 (private)
    pub fn player_after_player_shooted(&self, player: &Rc<Player>) {
        if self.base.is_trigger() {
            player.set_is_add_quip_turn(true);
            player.set_delay(0);
        }
    }
    /// C#: Effects/AddTurnEquipEffect.cs:58
    pub fn player_begin_next_turn(&self, living: &Rc<dyn LivingObj>) {
        if self.base.is_trigger() && living.as_player().is_some() {
            let mut energy = 0;
            match self.template_id.get() {
                311112 => energy = 50,
                311129 => energy = 50,
                311212 => energy = 50,
                311229 => energy = 55,
                311312 => energy = 60,
                311329 => energy = 65,
                311412 => energy = 70,
                311429 => energy = 75,
                311512 => energy = 75,
                311529 => energy = 75,
                _ => {}
            }
            living.living().set_is_add_quip_turn(false);
            let player = living.as_player().expect("null: living as Player");
            player.set_delay(player.delay() + player.delay() * self.count.get() / 100);
            let max_energy = player.energy();
            player.set_energy(max_energy * energy / 100);
            self.base.set_is_trigger(false);
        }
    }
    /// C#: Effects/AddTurnEquipEffect.cs:104 (private)
    pub fn change_property(&self, player: &Rc<Player>) {
        if !player.current_ball().expect("null: CurrentBall").is_special() && crate::rnd::next_max(100) < self.probability.get() && player.attack_gem_limit.get() == 0 {
            player.attack_gem_limit.set(4);
            self.base.set_is_trigger(true);
            player.effect_trigger.set(true);
            player.game().send_equip_effect(&player.me_living(), &LanguageMgr::get_translation("AttackEffect.Success", &[]));
            player.game().add_action(&(LivingSayAction::new(&player.me_living(), &LanguageMgr::get_translation("AddTurnEquipEffect.msg", &[]), 9, 0, 1000) as Rc<dyn IAction>));
        }
    }
}

impl Effect for AddTurnEquipEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/AddTurnEquipEffect.cs:24 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let effect = living.living().effect_list.get_of_type(EEffectType::AddTurnEquipEffect).and_then(abstract_effect::downcast_effect::<AddTurnEquipEffect>);
        if let Some(effect) = effect {
            effect.probability.set(if self.probability.get() > effect.probability.get() { self.probability.get() } else { effect.probability.get() });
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

impl PlayerEffect for AddTurnEquipEffect {
    /// C#: Effects/AddTurnEquipEffect.cs:35 (protected override)
    fn on_attached_to_player(&self, player: &Rc<Player>) {
        let me = self.me();
        let m = me.clone();
        player.player_shoot.add(HandlerKey::of(&*me, "ChangeProperty"), move |p: &Rc<Player>| m.change_property(p));
        let m = me.clone();
        player.after_player_shooted.add(HandlerKey::of(&*me, "Player_AfterPlayerShooted"), move |p: &Rc<Player>| m.player_after_player_shooted(p));
        let m = me.clone();
        player.begin_self_turn.add(HandlerKey::of(&*me, "player_BeginNextTurn"), move |l: &Rc<dyn LivingObj>| m.player_begin_next_turn(l));
    }
    /// C#: Effects/AddTurnEquipEffect.cs:51 (protected override)
    fn on_removed_from_player(&self, player: &Rc<Player>) {
        player.player_shoot.remove(HandlerKey::of(self, "ChangeProperty"));
        player.after_player_shooted.remove(HandlerKey::of(self, "Player_AfterPlayerShooted"));
        player.begin_self_turn.remove(HandlerKey::of(self, "player_BeginNextTurn"));
    }
}
