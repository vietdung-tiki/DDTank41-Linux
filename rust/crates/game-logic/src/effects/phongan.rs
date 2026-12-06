//! C#: Game.Logic/Effects/Phongan.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/Phongan.cs:5 `class Phongan : AbstractEffect`
pub struct Phongan {
    pub me: Weak<Phongan>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_count
    pub count: Cell<i32>,
}

impl Phongan {
    pub fn me(&self) -> Rc<Phongan> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/Phongan.cs:9 (constructor)
    pub fn new(count: i32) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| Phongan {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::PhongAn),
            count: Cell::new(count),
        })
    }
    /// C#: Effects/Phongan.cs:27 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        let mut player: Option<Rc<Player>> = None;
        self.count.set(self.count.get() - 1);
        if let Some(p) = living.as_player() {
            player = Some(p.clone());
            p.capnhatstate("silencedSpecial", "true");
            p.icon_picture(EMirariType::Lockstate, true);
            p.set_state(9);
        }
        if self.count.get() < 0 {
            if let Some(p) = &player {
                p.capnhatstate("silencedSpecial", "false");
                p.icon_picture(EMirariType::ReversePlayer, true);
                p.set_state(0);
            }
            self.stop();
        }
    }
}

impl Effect for Phongan {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/Phongan.cs:50 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::PhongAn).and_then(abstract_effect::downcast_effect::<Phongan>);
        if let Some(of_type) = of_type {
            of_type.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/Phongan.cs:15 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.living().game().send_player_picture(living, 2, true);
    }
    /// C#: Effects/Phongan.cs:21 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.living().game().send_player_picture(living, 2, false);
    }
}
