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
pub mod mission_info_mgr;
pub mod npc_info_mgr;
pub mod pet_mgr;
pub mod prop_item_mgr;
pub mod pve_info_mgr;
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

/// C# `*Bussiness.GetAllX()` over `db.GetReader(..)`: the rows of `procedure` (no parameters),
/// through the database installed with [`bussiness::set_db`] (one hook for the loaders and the
/// battle's direct DB calls). Like the C# readers (which catch and log every exception and return
/// what was read so far), a failed call or a missing database gives an empty list.
pub fn read_proc(db: ddt_core::DbName, procedure: &str) -> Vec<ddt_core::R> {
    match bussiness::call(db, procedure, &[]) {
        Ok(res) => res.into_rows(),
        Err(e) => {
            tracing::error!("{procedure}: {e:#}");
            Vec::new()
        }
    }
}
