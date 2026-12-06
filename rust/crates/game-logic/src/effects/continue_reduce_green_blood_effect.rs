//! C#: Game.Logic/Effects/ContinueReduceGreenBloodEffect.cs (complete skeleton).

use crate::prelude::*;

/// C#: Effects/ContinueReduceGreenBloodEffect.cs:5 `class ContinueReduceGreenBloodEffect : AbstractEffect`
pub struct ContinueReduceGreenBloodEffect {
    pub me: Weak<ContinueReduceGreenBloodEffect>,
    /// `AbstractEffect` part (type, living, IsTrigger)
    pub base: AbstractEffectData,
    /// C#: 7 int_0
    pub int_0: Cell<i32>,
    /// C#: 9 int_1
    pub int_1: Cell<i32>,
    /// C#: 11 yktowyBbie
    pub yktowy_bbie: RefCell<Option<Rc<dyn LivingObj>>>,
}

impl ContinueReduceGreenBloodEffect {
    pub fn me(&self) -> Rc<ContinueReduceGreenBloodEffect> {
        self.me.upgrade().expect("effect alive")
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:13 (constructor)
    pub fn new(count: i32, blood: i32, liv: &Rc<dyn LivingObj>) -> Rc<Self> {
        // AbstractEffect ctor: `rand = Det.NewRandom()` makes no draw (crate::rnd is the shared stream).
        Rc::new_cyclic(|me| ContinueReduceGreenBloodEffect {
            me: me.clone(),
            base: AbstractEffectData::new(EEffectType::ContinueReduceGreenBloodEffect),
            int_0: Cell::new(count),
            int_1: Cell::new(blood),
            yktowy_bbie: RefCell::new(Some(liv.clone())),
        })
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:21 (private)
    pub fn method_0(&self, living_0: &Rc<dyn LivingObj>) {
        self.int_0.set(self.int_0.get() - 1);
        if self.int_0.get() < 0 {
            self.stop();
            return;
        }
        living_0.add_blood_type(-self.int_1.get(), 1);
        if living_0.living().blood() > 0 {
            return;
        }
        living_0.die();
        let yktowy_bbie = self.yktowy_bbie.borrow().clone();
        if let Some(yktowy_bbie) = yktowy_bbie {
            if let Some(p) = yktowy_bbie.as_player() {
                let mut type_ = 2;
                if living_0.as_player().is_some() {
                    type_ = 1;
                }
                let l = living_0.living();
                p.player_detail().on_killing_living(&yktowy_bbie.living().game(), type_, l.id(), l.is_living(), self.int_1.get());
            }
        }
    }
}

impl Effect for ContinueReduceGreenBloodEffect {
    fn ae(&self) -> &AbstractEffectData {
        &self.base
    }
    fn me_effect(&self) -> Rc<dyn Effect> {
        self.me()
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:58 (override)
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool {
        let of_type = living.living().effect_list.get_of_type(EEffectType::ContinueReduceGreenBloodEffect).and_then(abstract_effect::downcast_effect::<ContinueReduceGreenBloodEffect>);
        if let Some(of_type) = of_type {
            of_type.int_0.set(self.int_0.get());
            return true;
        }
        abstract_effect::base_start(self, living)
    }
    fn stop(&self) -> bool {
        abstract_effect::base_stop(self)
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:46 (override)
    fn on_attached(&self, living: &Rc<dyn LivingObj>) {
        let me = self.me();
        let m = me.clone();
        living.living().begin_self_turn.add(HandlerKey::of(&*me, "method_0"), move |l: &Rc<dyn LivingObj>| m.method_0(l));
        living.living().game().method_47(living, 28, true);
    }
    /// C#: Effects/ContinueReduceGreenBloodEffect.cs:52 (override)
    fn on_removed(&self, living: &Rc<dyn LivingObj>) {
        living.living().begin_self_turn.remove(HandlerKey::of(self, "method_0"));
        living.living().game().method_47(living, 28, false);
    }
}
