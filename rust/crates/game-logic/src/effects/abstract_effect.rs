//! C#: Game.Logic/Effects/AbstractEffect.cs (complete).
//!
//! `AbstractEffect` = [`AbstractEffectData`] (embedded as `base` in every effect) + the [`Effect`]
//! trait (its virtual methods) + the `base_*` free functions (the C# base bodies, for `base.X()`).
//! The static `rand` is gone: draws go through `crate::rnd` (FIGHTING_PLAN).

use crate::prelude::*;

/// C#: Effects/AbstractEffect.cs:5 (fields)
pub struct AbstractEffectData {
    /// C#: 7 m_type
    pub type_: EEffectType,
    /// C#: 9 m_living (set by Start; Weak: the living owns its effect list)
    pub living: RefCell<Option<Weak<dyn LivingObj>>>,
    /// C#: 13 IsTrigger
    pub is_trigger: Cell<bool>,
}

impl AbstractEffectData {
    /// C#: Effects/AbstractEffect.cs:15 `AbstractEffect(eEffectType type)`
    pub fn new(type_: EEffectType) -> Self {
        AbstractEffectData { type_, living: RefCell::new(None), is_trigger: Cell::new(false) }
    }
    /// `m_living` (None before Start or once the living is gone).
    pub fn living(&self) -> Option<Rc<dyn LivingObj>> {
        self.living.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: Effects/AbstractEffect.cs:21 property `Type`
    pub fn type_(&self) -> EEffectType {
        self.type_
    }
    /// C#: Effects/AbstractEffect.cs:26 property `TypeValue`
    pub fn type_value(&self) -> i32 {
        self.type_.0
    }
    /// field `IsTrigger`
    pub fn is_trigger(&self) -> bool {
        self.is_trigger.get()
    }
    pub fn set_is_trigger(&self, value: bool) {
        self.is_trigger.set(value)
    }
}

/// The virtual methods of `AbstractEffect`. Every effect implements all four explicitly: its own
/// override or a call to the base (`abstract_effect::base_x` / `base_player_effect::x`).
pub trait Effect: Any {
    fn ae(&self) -> &AbstractEffectData;
    /// `this` as `AbstractEffect`.
    fn me_effect(&self) -> Rc<dyn Effect>;
    /// C#: Effects/AbstractEffect.cs:31 `virtual bool Start(Living living)`
    fn start(&self, living: &Rc<dyn LivingObj>) -> bool;
    /// C#: Effects/AbstractEffect.cs:42 `virtual bool Stop()`
    fn stop(&self) -> bool;
    /// C#: Effects/AbstractEffect.cs:52 `virtual void OnAttached(Living living)`
    fn on_attached(&self, living: &Rc<dyn LivingObj>);
    /// C#: Effects/AbstractEffect.cs:56 `virtual void OnRemoved(Living living)`
    fn on_removed(&self, living: &Rc<dyn LivingObj>);
}

/// `effect as T` (C# downcast of an `AbstractEffect` reference; None when it is another type).
pub fn downcast_effect<T: Effect>(effect: Rc<dyn Effect>) -> Option<Rc<T>> {
    let any: Rc<dyn Any> = effect;
    any.downcast::<T>().ok()
}

/// C#: Effects/AbstractEffect.cs:31
pub fn base_start<T: Effect + ?Sized>(this: &T, living: &Rc<dyn LivingObj>) -> bool {
    *this.ae().living.borrow_mut() = Some(Rc::downgrade(living));
    living.living().effect_list.add(&this.me_effect())
}
/// C#: Effects/AbstractEffect.cs:42
pub fn base_stop<T: Effect + ?Sized>(this: &T) -> bool {
    match this.ae().living() {
        Some(living) => living.living().effect_list.remove(&this.me_effect()),
        None => false,
    }
}
/// C#: Effects/AbstractEffect.cs:52
pub fn base_on_attached<T: Effect + ?Sized>(_this: &T, _living: &Rc<dyn LivingObj>) {}
/// C#: Effects/AbstractEffect.cs:56
pub fn base_on_removed<T: Effect + ?Sized>(_this: &T, _living: &Rc<dyn LivingObj>) {}
