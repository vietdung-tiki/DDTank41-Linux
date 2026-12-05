//! Game.Logic (the DDTank battle engine) in Rust. Porting rules: docs/rust/FIGHTING_PLAN.md.

pub mod cast;
pub mod clock;
pub mod event;
pub mod rnd;

/// C# `try { f() } catch { }`: runs `f`, swallowing a panic (= a C# exception) like the empty catch.
/// Returns None when it "threw". State changed before the panic stays changed, as in C#.
pub fn try_catch<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}
