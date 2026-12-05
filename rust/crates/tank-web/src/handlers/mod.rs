//! The legacy .ashx handlers, one module per area. Each module has
//! `pub fn register(r: &mut Registry)` mapping URL paths (as the .ashx files sit under
//! Tank.Request -> /Request/..., Tank.Flash -> /...) to handler functions.

use std::sync::Arc;

use crate::app::App;
use crate::registry::Registry;

pub mod auth;
pub mod social;
pub mod user;
pub mod templates_a;
pub mod templates_b;
pub mod admin;

pub fn register(r: &mut Registry) {
    auth::register(r);
    social::register(r);
    user::register(r);
    templates_a::register(r);
    templates_b::register(r);
    admin::register(r);
}

/// Timers the C# code ran (StaticsMgr's daily ranking rebuild...).
pub fn start_background(app: Arc<App>) {
    user::start_background(app);
}
