//! C#: Game.Logic/Effects/EffectList.cs (complete).
//!
//! C# `ArrayList` semantics: insertion order, the same effect may only be removed once (IndexOf by
//! reference), `StopAllEffect` stops a snapshot and then clears. Handlers run outside any borrow,
//! so an effect may add/remove effects from OnAttached/OnRemoved.

use crate::prelude::*;

/// C#: Effects/EffectList.cs:9
pub struct EffectList {
    /// C#: m_changesCount (`volatile sbyte`)
    pub changes_count: Cell<i8>,
    /// C#: m_effects (`ArrayList`)
    pub effects: RefCell<Vec<Rc<dyn Effect>>>,
    /// C#: m_immunity
    pub immunity: Cell<i32>,
    /// C#: m_owner (Weak: the living owns this list)
    pub owner: Weak<dyn LivingObj>,
}

impl EffectList {
    /// C#: `EffectList(Living owner, int immunity)` (ArrayList capacity 3)
    pub fn new(owner: Weak<dyn LivingObj>, immunity: i32) -> Self {
        EffectList { changes_count: Cell::new(0), effects: RefCell::new(Vec::with_capacity(3)), immunity: Cell::new(immunity), owner }
    }
    fn owner(&self) -> Rc<dyn LivingObj> {
        self.owner.upgrade().expect("effect list owner alive")
    }
    /// property `List` (a snapshot; C# hands out the live ArrayList, callers only enumerate it)
    pub fn list(&self) -> Vec<Rc<dyn Effect>> {
        self.effects.borrow().clone()
    }
    /// `CanAddEffect(int id)`: `((1 << id - 1) & m_immunity) == 0` (C# masks the shift count to 5 bits).
    pub fn can_add_effect(&self, id: i32) -> bool {
        if id <= 40 && id >= 0 {
            (1i32.wrapping_shl((id - 1) as u32) & self.immunity.get()) == 0
        } else {
            true
        }
    }
    /// `virtual bool Add(AbstractEffect effect)`
    pub fn add(&self, effect: &Rc<dyn Effect>) -> bool {
        if self.can_add_effect(effect.ae().type_value()) {
            self.effects.borrow_mut().push(effect.clone());
            effect.on_attached(&self.owner());
            self.on_effects_changed(effect);
            return true;
        }
        if effect.ae().type_value() == 9 && self.owner().as_simple_boss().is_some() {
            self.owner().set_state(0);
        }
        false
    }
    /// `virtual bool Remove(AbstractEffect effect)`
    pub fn remove(&self, effect: &Rc<dyn Effect>) -> bool {
        let index = self.effects.borrow().iter().position(|e| std::ptr::addr_eq(Rc::as_ptr(e), Rc::as_ptr(effect)));
        let Some(index) = index else { return false };
        self.effects.borrow_mut().remove(index);
        effect.on_removed(&self.owner());
        self.on_effects_changed(effect);
        true
    }
    /// `virtual void OnEffectsChanged(AbstractEffect changedEffect)`
    pub fn on_effects_changed(&self, _changed_effect: &Rc<dyn Effect>) {
        if self.changes_count.get() <= 0 {
            self.update_changed_effects();
        }
    }
    /// `void BeginChanges()`
    pub fn begin_changes(&self) {
        self.changes_count.set(self.changes_count.get().wrapping_add(1));
    }
    /// `virtual void CommitChanges()` (the C# warning log is dropped)
    pub fn commit_changes(&self) {
        let c = self.changes_count.get().wrapping_sub(1);
        self.changes_count.set(c);
        if c < 0 {
            self.changes_count.set(0);
        }
        if self.changes_count.get() == 0 {
            self.update_changed_effects();
        }
    }
    /// `protected virtual void UpdateChangedEffects()` (empty, never overridden)
    pub fn update_changed_effects(&self) {}
    /// `virtual AbstractEffect GetOfType(EEffectType effectType)`: the first effect of that type.
    pub fn get_of_type(&self, effect_type: EEffectType) -> Option<Rc<dyn Effect>> {
        self.effects.borrow().iter().find(|e| e.ae().type_() == effect_type).cloned()
    }
    /// `virtual IList GetAllOfType(Type effectType)`: exact runtime type match (`GetType().Equals`).
    pub fn get_all_of_type(&self, effect_type: TypeId) -> Vec<Rc<dyn Effect>> {
        self.effects.borrow().iter().filter(|e| Any::type_id(&***e) == effect_type).cloned().collect()
    }
    /// `void StopEffect(Type effectType)`
    pub fn stop_effect(&self, effect_type: TypeId) {
        let all = self.get_all_of_type(effect_type);
        self.begin_changes();
        for e in all {
            e.stop();
        }
        self.commit_changes();
    }
    /// `void StopAllEffect()`
    pub fn stop_all_effect(&self) {
        if !self.effects.borrow().is_empty() {
            let array = self.effects.borrow().clone();
            for e in array {
                e.stop();
            }
            self.effects.borrow_mut().clear();
        }
    }
}
