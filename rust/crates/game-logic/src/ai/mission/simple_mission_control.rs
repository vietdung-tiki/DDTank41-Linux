//! C#: Game.Logic/AI/Mission/SimpleMissionControl.cs (complete).

use crate::ai::{AMissionControl, AMissionControlData};
use crate::prelude::*;

/// C#: AI/Mission/SimpleMissionControl.cs:3 `class SimpleMissionControl : AMissionControl` (no overrides).
#[derive(Default)]
pub struct SimpleMissionControl {
    pub data: AMissionControlData,
}

impl AMissionControl for SimpleMissionControl {
    fn mission(&self) -> &AMissionControlData {
        &self.data
    }
}

thread_local! {
    static SIMPLE: Rc<SimpleMissionControl> = Rc::new(SimpleMissionControl::default());
}

impl SimpleMissionControl {
    /// C#: SimpleMissionControl.cs:5 `static readonly SimpleMissionControl Simple` (shared; per thread here).
    pub fn simple() -> Rc<dyn AMissionControl> {
        SIMPLE.with(|s| s.clone())
    }
}
