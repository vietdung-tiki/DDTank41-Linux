//! C#: GameServerScript/AI/NPC/NullAi.cs (complete).

use game_logic::ai::{ABrain, ABrainData, ScriptInstance};
use game_logic::prelude::*;

/// C#: NullAi.cs:6 `class NullAi : ABrain`. Its two private fields (`int_0`, `physicalObj_0`) are
/// never used.
#[derive(Default)]
pub struct NullAi {
    data: ABrainData,
}

impl ABrain for NullAi {
    fn brain(&self) -> &ABrainData {
        &self.data
    }
    /// C#: NullAi.cs:12 (`base.OnBeginSelfTurn()` only)
    fn on_begin_self_turn(&self) {}
    /// C#: NullAi.cs:17
    fn on_begin_new_turn(&self) {
        let body = self.body().unwrap_or_else(|| panic!("NullReferenceException: base.Body"));
        body.living().current_damage_plus.set(1.0);
        body.living().current_shoot_minus.set(1.0);
    }
    /// C#: NullAi.cs:24 (`base.OnCreated()` only)
    fn on_created(&self) {}
    /// C#: NullAi.cs:29 (`base.OnStartAttacking()` only)
    fn on_start_attacking(&self) {}
    /// C#: NullAi.cs:34 (`base.OnStopAttacking()` only)
    fn on_stop_attacking(&self) {}
}

/// `new NullAi()`.
pub fn create() -> ScriptInstance {
    ScriptInstance::Brain(Rc::new(NullAi::default()))
}
