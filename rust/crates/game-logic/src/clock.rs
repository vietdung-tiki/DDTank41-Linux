//! `TickHelper.GetTickCount()` and `DateTime.Now`, virtual under the replay harness.

use std::cell::Cell;
use std::time::Instant;

use chrono::{Local, NaiveDateTime};

thread_local! {
    /// Some(ms) while the harness drives the clock.
    static VIRTUAL_TICKS: Cell<Option<i64>> = const { Cell::new(None) };
    static VIRTUAL_EPOCH: Cell<Option<NaiveDateTime>> = const { Cell::new(None) };
}

static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Milliseconds of a monotonic clock (`TickHelper.GetTickCount()`).
pub fn ticks() -> i64 {
    VIRTUAL_TICKS.with(|v| v.get()).unwrap_or_else(|| START.get_or_init(Instant::now).elapsed().as_millis() as i64 + 1_000_000)
}

/// `DateTime.Now`: under the harness, the virtual epoch plus the virtual ticks.
pub fn now() -> NaiveDateTime {
    match (VIRTUAL_EPOCH.with(|e| e.get()), VIRTUAL_TICKS.with(|v| v.get())) {
        (Some(epoch), Some(t)) => epoch + chrono::Duration::milliseconds(t),
        _ => Local::now().naive_local(),
    }
}

/// Switches to the virtual clock (harness): `now()` = epoch + ticks.
pub fn set_virtual(epoch: NaiveDateTime, ticks: i64) {
    VIRTUAL_EPOCH.with(|e| e.set(Some(epoch)));
    VIRTUAL_TICKS.with(|v| v.set(Some(ticks)));
}

pub fn set_virtual_ticks(ticks: i64) {
    VIRTUAL_TICKS.with(|v| v.set(Some(ticks)));
}
