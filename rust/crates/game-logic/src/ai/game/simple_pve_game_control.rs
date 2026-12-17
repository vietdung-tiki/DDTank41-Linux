//! C#: Game.Logic/AI/Game/SimplePVEGameControl.cs (complete).

use crate::ai::{APVEGameControl, APVEGameControlData};
use crate::prelude::*;

/// C#: AI/Game/SimplePVEGameControl.cs:3 `class SimplePVEGameControl : APVEGameControl` (no overrides).
#[derive(Default)]
pub struct SimplePVEGameControl {
    pub data: APVEGameControlData,
}

impl APVEGameControl for SimplePVEGameControl {
    fn control(&self) -> &APVEGameControlData {
        &self.data
    }
}

thread_local! {
    static SIMPLE: Rc<SimplePVEGameControl> = Rc::new(SimplePVEGameControl::default());
}

impl SimplePVEGameControl {
    /// C#: SimplePVEGameControl.cs:5 `static readonly SimplePVEGameControl Simple` (shared; per thread here).
    pub fn simple() -> Rc<dyn APVEGameControl> {
        SIMPLE.with(|s| s.clone())
    }
}
