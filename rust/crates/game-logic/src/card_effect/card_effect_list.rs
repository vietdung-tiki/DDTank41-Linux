//! C#: Game.Logic/CardEffect/CardEffectList.cs (complete).
//!
//! C# `ArrayList` semantics: insertion order, the same effect may only be removed once (IndexOf by
//! reference), `StopAllEffect` stops a snapshot and then clears. Handlers run outside any borrow,
//! so an effect may add/remove effects from OnAttached/OnRemoved.

use crate::prelude::*;

/// C#: CardEffect/CardEffectList.cs:9
pub struct CardEffectList {
    /// C#: m_changesCount (`volatile sbyte`)
    pub changes_count: Cell<i8>,
    /// C#: m_effects (`ArrayList`)
    pub effects: RefCell<Vec<Rc<dyn CardEffect>>>,
    /// C#: m_immunity
    pub immunity: Cell<i32>,
    /// C#: m_owner (Weak: the living owns this list)
    pub owner: Weak<dyn LivingObj>,
}

impl CardEffectList {
    /// C#: `CardEffectList(Living owner, int immunity)` (ArrayList capacity 5)
    pub fn new(owner: Weak<dyn LivingObj>, immunity: i32) -> Self {
        CardEffectList { changes_count: Cell::new(0), effects: RefCell::new(Vec::with_capacity(5)), immunity: Cell::new(immunity), owner }
    }
    fn owner(&self) -> Rc<dyn LivingObj> {
        self.owner.upgrade().expect("effect list owner alive")
    }
    /// property `List` (a snapshot; C# hands out the live ArrayList, callers only enumerate it)
    pub fn list(&self) -> Vec<Rc<dyn CardEffect>> {
        self.effects.borrow().clone()
    }
    /// `CanAddEffect(int id)`: `((1 << id - 1) & m_immunity) == 0` (C# masks the shift count to 5 bits).
    pub fn can_add_effect(&self, id: i32) -> bool {
        if id > 999 || id < 0 {
            true
        } else {
            (1i32.wrapping_shl((id - 1) as u32) & self.immunity.get()) == 0
        }
    }
    /// `virtual bool Add(AbstractCardEffect effect)`
    pub fn add(&self, effect: &Rc<dyn CardEffect>) -> bool {
        if self.can_add_effect(effect.ace().type_value()) {
            self.effects.borrow_mut().push(effect.clone());
            effect.on_attached(&self.owner());
            self.on_effects_changed(effect);
            return true;
        }
        false
    }
    /// `virtual bool Pause(AbstractCardEffect effect)`: OnPaused without removing it.
    pub fn pause(&self, effect: &Rc<dyn CardEffect>) -> bool {
        let found = self.effects.borrow().iter().any(|e| std::ptr::addr_eq(Rc::as_ptr(e), Rc::as_ptr(effect)));
        if !found {
            return false;
        }
        effect.on_paused(&self.owner());
        self.on_effects_changed(effect);
        true
    }
    /// `virtual bool Remove(AbstractCardEffect effect)`
    pub fn remove(&self, effect: &Rc<dyn CardEffect>) -> bool {
        let index = self.effects.borrow().iter().position(|e| std::ptr::addr_eq(Rc::as_ptr(e), Rc::as_ptr(effect)));
        let Some(index) = index else { return false };
        self.effects.borrow_mut().remove(index);
        effect.on_removed(&self.owner());
        self.on_effects_changed(effect);
        true
    }
    /// `virtual void OnEffectsChanged(AbstractCardEffect changedEffect)`
    pub fn on_effects_changed(&self, _changed_effect: &Rc<dyn CardEffect>) {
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
    /// `virtual AbstractCardEffect GetOfType(ECardEffectType effectType)`: the first effect of that type.
    pub fn get_of_type(&self, effect_type: ECardEffectType) -> Option<Rc<dyn CardEffect>> {
        self.effects.borrow().iter().find(|e| e.ace().type_() == effect_type).cloned()
    }
    /// `virtual IList GetAllOfType(Type effectType)`: exact runtime type match (`GetType().Equals`).
    pub fn get_all_of_type(&self, effect_type: TypeId) -> Vec<Rc<dyn CardEffect>> {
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
