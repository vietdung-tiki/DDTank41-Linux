use std::sync::Arc;

use crate::app::App;
use crate::registry::Registry;

pub fn register(_r: &mut Registry) {}

pub fn start_background(_app: Arc<App>) {}
