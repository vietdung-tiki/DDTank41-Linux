//! The battle's random numbers: one shared stream per thread, like the C# harness's
//! `Det.SharedRandom` (every `new Random()` / `ThreadSafeRandom` of the C# code draws from it).
//! Production seeds it from the OS; the replay harness seeds it explicitly.

use std::cell::RefCell;

use ddt_core::net::NetRandom;

thread_local! {
    static RNG: RefCell<NetRandom> = RefCell::new(NetRandom::new(os_seed()));
}

fn os_seed() -> i32 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    (t as u64 ^ (std::process::id() as u64).rotate_left(32)) as i32
}

/// Restarts the stream with `new Random(seed)`.
pub fn seed(seed: i32) {
    RNG.with(|r| *r.borrow_mut() = NetRandom::new(seed));
}

/// `Next()`.
pub fn next() -> i32 {
    RNG.with(|r| r.borrow_mut().next())
}

/// `Next(max)`.
pub fn next_max(max: i32) -> i32 {
    RNG.with(|r| r.borrow_mut().next_max(max))
}

/// `Next(min, max)`.
pub fn next_range(min: i32, max: i32) -> i32 {
    RNG.with(|r| r.borrow_mut().next_range(min, max))
}

/// `NextDouble()`.
pub fn next_double() -> f64 {
    RNG.with(|r| r.borrow_mut().next_double())
}
