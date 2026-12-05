//! C#: Game.Logic/CardEffect/AbstractCardEffect.cs (complete).
//!
//! Same pattern as `effects::abstract_effect`, plus `Pause`/`OnPaused`. The per-instance `rand` is
//! gone: draws go through `crate::rnd`.

use crate::prelude::*;

/// C#: CardEffect/AbstractCardEffect.cs:7 (fields)
pub struct AbstractCardEffectData {
    /// m_type
    pub type_: ECardEffectType,
    /// m_living (Weak: the living owns its card effect list)
    pub living: RefCell<Option<Weak<dyn LivingObj>>>,
    /// IsTrigger
    pub is_trigger: Cell<bool>,
    /// m_buffInfo
    pub buff_info: &'static CardBuffInfo,
}

impl AbstractCardEffectData {
    /// C#: CardEffect/AbstractCardEffect.cs:25
    pub fn new(type_: ECardEffectType, buff: &'static CardBuffInfo) -> Self {
        AbstractCardEffectData { type_, living: RefCell::new(None), is_trigger: Cell::new(false), buff_info: buff }
    }
    pub fn living(&self) -> Option<Rc<dyn LivingObj>> {
        self.living.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// property `BuffInfo`
    pub fn buff_info(&self) -> &'static CardBuffInfo {
        self.buff_info
    }
    /// property `Type`
    pub fn type_(&self) -> ECardEffectType {
        self.type_
    }
    /// property `TypeValue`
    pub fn type_value(&self) -> i32 {
        self.type_.0
    }
    pub fn is_trigger(&self) -> bool {
        self.is_trigger.get()
    }
    pub fn set_is_trigger(&self, value: bool) {
        self.is_trigger.set(value)
    }
}

/// The virtual methods of `AbstractCardEffect`.
pub trait CardEffect: Any {
    fn ace(&self) -> &AbstractCardEffectData;
    fn me_card_effect(&self) -> Rc<dyn CardEffect>;
    /// C#: CardEffect/AbstractCardEffect.cs:32
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool;
    /// C#: CardEffect/AbstractCardEffect.cs:42
    fn stop(&self) -> bool;
    /// C#: CardEffect/AbstractCardEffect.cs:51
    fn pause(&self) -> bool;
    /// C#: CardEffect/AbstractCardEffect.cs:60
    fn on_attached(&self, living: &Rc<dyn LivingObj>);
    /// C#: CardEffect/AbstractCardEffect.cs:64
    fn on_removed(&self, living: &Rc<dyn LivingObj>);
    /// C#: CardEffect/AbstractCardEffect.cs:68
    fn on_paused(&self, living: &Rc<dyn LivingObj>);
}

pub fn downcast_card_effect<T: CardEffect>(effect: Rc<dyn CardEffect>) -> Option<Rc<T>> {
    let any: Rc<dyn Any> = effect;
    any.downcast::<T>().ok()
}

pub fn base_start<T: CardEffect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) -> bool {
    *this.ace().living.borrow_mut() = Some(Rc::downgrade(living));
    living.living().card_effect_list.add(&this.me_card_effect())
}
pub fn base_stop<T: CardEffect + ?Sized>(this: &T) -> bool {
    match this.ace().living() {
        Some(living) => living.living().card_effect_list.remove(&this.me_card_effect()),
        None => false,
    }
}
pub fn base_pause<T: CardEffect + ?Sized>(this: &T) -> bool {
    match this.ace().living() {
        Some(living) => living.living().card_effect_list.pause(&this.me_card_effect()),
        None => false,
    }
}
pub fn base_on_attached<T: CardEffect + ?Sized>(_this: &T, _living: &Rc<dyn LivingObj>) {}
pub fn base_on_removed<T: CardEffect + ?Sized>(_this: &T, _living: &Rc<dyn LivingObj>) {}
pub fn base_on_paused<T: CardEffect + ?Sized>(_this: &T, _living: &Rc<dyn LivingObj>) {}
