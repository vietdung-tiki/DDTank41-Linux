//! C#: Game.Logic/Effects/ContinueReduceBlood.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceBlood.cs:5 `class ContinueReduceBlood : AbstractEffect`
pub struct ContinueReduceBlood {
    pub me: Weak<ContinueReduceBlood>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 m_blood
    pub blood: Cell<i32>,
    /// C#: 9 m_count
    pub count: Cell<i32>,
    /// C#: 11 m_liv
    pub liv: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl ContinueReduceBlood {
    pub fn me(&self) -> Rc<ContinueReduceBlood> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceBlood.cs:13 (constructor)
    pub fn new(count: i32, blood: i32, liv: &Rc<dyn LivingObj>) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ContinueReduceBlood {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ContinueReduceBlood),
            blood: Cell::new(blood),
            count: Cell::new(count),
            liv: RefCell::new(Some(liv.clone())),
        })
    }
    /// C#: Effects/ContinueReduceBlood.cs:33 (private)
    pub fn player_begin_fitting(&self, living: &Rc<dyn LivingObj>) {
        self.count.set(self.count.get() - 1);
        if self.count.get() < 0 {
            self.stop();
            return;
        }
        living.add_blood_type(-self.blood.get(), 1);
        if living.living().blood() <= 0 {
            living.die();
            let liv = self.liv.borrow().clone();
            if let Some(liv) = liv {
                if let Some(p) = liv.as_player() {
                    let l = living.living();
                    p.player_detail().on_killing_living(&liv.living().game(), 2, l.id(), l.is_living(), self.blood.get());
                }
            }
        }
    }
}

impl Effect for ContinueReduceBlood {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceBlood.cs:52 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::ContinueReduceBlood).and_then(abstract_effect::downcast_effect::<ContinueReduceBlood>);
        if let Some(of_type) = of_type {
            of_type.count.set(self.count.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceBlood.cs:21 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "player_BeginFitting"), move |l: &Rc<dyn LivingObj>| m.player_begin_fitting(l));
        living.living().game().send_player_picture(living, 28, true);
    }
    /// C#: Effects/ContinueReduceBlood.cs:27 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "player_BeginFitting"));
        living.living().game().send_player_picture(living, 28, false);
    }
}
