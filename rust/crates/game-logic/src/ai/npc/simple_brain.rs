//! C#: Game.Logic/AI/Npc/SimpleBrain.cs (complete).

use crate::ai::{ABrain, ABrainData};
use crate::prelude::*;

/// C#: AI/Npc/SimpleBrain.cs:3 `class SimpleBrain : ABrain` (no overrides).
#[derive(Default)]
pub struct SimpleBrain {
    pub data: ABrainData,
}

impl ABrain for SimpleBrain {
    fn brain(&self) -> &ABrainData {
        &self.data
    }
}

thread_local! {
    static SIMPLE: Rc<SimpleBrain> = Rc::new(SimpleBrain::default());
}

impl SimpleBrain {
    /// C#: SimpleBrain.cs:5 `static SimpleBrain Simple = new SimpleBrain()`. C# shares one instance
    /// across every game (each NPC that falls back to it overwrites its `Game`/`Body`, which nobody
    /// reads: the bodies are empty); the Rust `Rc` is per thread, i.e. per game thread.
    pub fn simple() -> Rc<dyn ABrain> {
        SIMPLE.with(|s| s.clone())
    }
}
