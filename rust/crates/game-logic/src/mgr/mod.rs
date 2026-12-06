//! The managers the battle engine reads (C# static classes over DB/XML data).
//!
//! Each manager keeps its data in a [`MgrCell`]: loaded once by `init()`, replaced by `re_load()`.
//! The data is leaked to `&'static`, so the `&'static BallInfo` / `&'static ItemTemplateInfo` ...
//! handed to game objects stay valid across a reload (a reload leaks the old copy, as rare as in C#).
//! Loaders read their stored procedures through [`read_proc`] (hook installed by the server).

use std::sync::RwLock;

pub mod ball_config_mgr;
pub mod ball_mgr;
pub mod bussiness;
pub mod card_buff_mgr;
pub mod drop_info_mgr;
pub mod drop_mgr;
pub mod game_properties;
pub mod item_mgr;
pub mod language_mgr;
pub mod map_mgr;
pub mod pet_mgr;
pub mod prop_item_mgr;
pub mod shop_mgr;
pub mod wind_mgr;

/// Global manager data: `None` until `init()`.
pub struct MgrCell<T: 'static>(RwLock<Option<&'static T>>);

impl<T: Sync + 'static> MgrCell<T> {
    pub const fn new() -> Self {
        MgrCell(RwLock::new(None))
    }
    /// The loaded data (panics when the manager was never initialised, like a C# null dictionary).
    pub fn get(&self) -> &'static T {
        self.0.read().unwrap().expect("manager not initialised")
    }
    pub fn try_get(&self) -> Option<&'static T> {
        *self.0.read().unwrap()
    }
    /// Installs freshly loaded data (Init / ReLoad).
    pub fn set(&self, data: T) {
        *self.0.write().unwrap() = Some(Box::leak(Box::new(data)));
    }
}

/// Leaks a loaded template so it can be shared as `&'static T`.
pub fn leak<T>(v: T) -> &'static T {
    Box::leak(Box::new(v))
}

// ---- DB access for the managers' loaders --------------------------------------------------

/// Runs a stored procedure synchronously and returns its first result set (what a C#
/// `db.GetReader(ref reader, "SP_X")` loop reads). The server installs it over ddt-core's async
/// `Db` (e.g. with `block_on`); a replay harness installs canned rows.
pub type ProcHook = dyn Fn(ddt_core::DbName, &str, &[(&str, ddt_core::P)]) -> anyhow::Result<Vec<ddt_core::R>> + Send + Sync;

static PROC_HOOK: std::sync::OnceLock<Box<ProcHook>> = std::sync::OnceLock::new();

/// Installs the stored-procedure hook (once, at startup, before any manager `init()`).
pub fn set_proc_hook(hook: Box<ProcHook>) {
    let _ = PROC_HOOK.set(hook);
}

/// C# `*Bussiness.GetAllX()` over `db.GetReader(..)`: the rows of `procedure`. Like the C#
/// readers (which catch and log every exception and return what was read so far), a failed call
/// or a missing hook gives an empty list.
pub fn read_proc(db: ddt_core::DbName, procedure: &str) -> Vec<ddt_core::R> {
    match PROC_HOOK.get() {
        Some(h) => match h(db, procedure, &[]) {
            Ok(rows) => rows,
            Err(e) => {
                tracing::error!("{procedure}: {e:#}");
                Vec::new()
            }
        },
        None => {
            tracing::error!("{procedure}: no stored-procedure hook installed");
            Vec::new()
        }
    }
}
