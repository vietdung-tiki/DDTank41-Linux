//! C# events (multicast delegates) as the battle code uses them.
//!
//! * `+=` appends a handler; the same handler may be added twice and then runs twice.
//! * `-=` removes the LAST occurrence of an equal handler (same target object + same method);
//!   removing one that is not subscribed does nothing.
//! * Raising the event calls the handlers subscribed at that moment, in order. A handler that
//!   subscribes or unsubscribes while the event runs only affects later raises.
//!
//! A handler is identified by a [`HandlerKey`]: the address of its target object (e.g. the effect)
//! plus a method name, which is exactly what C# delegate equality compares.

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HandlerKey {
    pub target: usize,
    pub method: &'static str,
}

impl HandlerKey {
    /// Key for `method` of the object behind `target` (any Rc, or a plain reference).
    pub fn of<T: ?Sized>(target: &T, method: &'static str) -> Self {
        HandlerKey { target: target as *const T as *const () as usize, method }
    }
}

pub struct Event<A: ?Sized> {
    handlers: RefCell<Vec<(HandlerKey, Rc<dyn Fn(&A)>)>>,
}

impl<A: ?Sized> Default for Event<A> {
    fn default() -> Self {
        Event { handlers: RefCell::new(Vec::new()) }
    }
}

impl<A: ?Sized> Event<A> {
    /// `event += handler`.
    pub fn add(&self, key: HandlerKey, f: impl Fn(&A) + 'static) {
        self.handlers.borrow_mut().push((key, Rc::new(f)));
    }

    /// `event -= handler`.
    pub fn remove(&self, key: HandlerKey) {
        let mut h = self.handlers.borrow_mut();
        if let Some(i) = h.iter().rposition(|(k, _)| *k == key) {
            h.remove(i);
        }
    }

    /// `event != null`.
    pub fn is_set(&self) -> bool {
        !self.handlers.borrow().is_empty()
    }

    /// `event?.Invoke(args)`.
    pub fn raise(&self, args: &A) {
        let snapshot: Vec<Rc<dyn Fn(&A)>> = self.handlers.borrow().iter().map(|(_, f)| f.clone()).collect();
        for f in snapshot {
            f(args);
        }
    }

    pub fn clear(&self) {
        self.handlers.borrow_mut().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn removes_last_occurrence_and_uses_snapshot() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let ev: Rc<Event<i32>> = Rc::new(Event::default());
        let a = HandlerKey { target: 1, method: "a" };
        let b = HandlerKey { target: 2, method: "b" };
        let (l1, l2) = (log.clone(), log.clone());
        ev.add(a, move |x| l1.borrow_mut().push(format!("a{x}")));
        let ev2 = ev.clone();
        let removed = Rc::new(Cell::new(false));
        let r = removed.clone();
        ev.add(b, move |x| {
            l2.borrow_mut().push(format!("b{x}"));
            if !r.get() {
                r.set(true);
                ev2.remove(a); // affects the next raise only
            }
        });
        ev.raise(&1);
        ev.raise(&2);
        assert_eq!(*log.borrow(), vec!["a1", "b1", "b2"]);
    }
}
