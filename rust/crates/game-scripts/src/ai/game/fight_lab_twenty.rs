//! C#: GameServerScript/AI/Game/FightLabTwentySimple.cs, FightLabTwentyNormal.cs,
//! FightLabTwentyHard.cs (complete). The three classes are the same code with a different mission
//! id ("102" / "112" / "122"): one struct, three factories.

use game_logic::ai::{APVEGameControl, APVEGameControlData, ScriptInstance};
use game_logic::prelude::*;

/// `class FightLabTwenty{Simple,Normal,Hard} : APVEGameControl`.
pub struct FightLabTwenty {
    data: APVEGameControlData,
    /// The `SetupMissions` argument of the class.
    missions: &'static str,
}

impl FightLabTwenty {
    fn game_(&self) -> Rc<BaseGame> {
        self.game().unwrap_or_else(|| panic!("NullReferenceException: base.Game"))
    }
}

impl APVEGameControl for FightLabTwenty {
    fn control(&self) -> &APVEGameControlData {
        &self.data
    }
    /// C#: FightLabTwentySimple.cs:7
    fn on_created(&self) {
        let game = self.game_();
        game.setup_missions(self.missions);
        game.pve.total_mission_count.set(1);
    }
    /// C#: FightLabTwentySimple.cs:13
    fn on_prepated(&self) {
        self.game_().pve.session_id.set(0);
    }
    /// C#: FightLabTwentySimple.cs:18
    fn calculate_score_grade(&self, score: i32) -> i32 {
        if score > 800 {
            return 3;
        }
        if score > 725 {
            return 2;
        }
        if score > 650 {
            return 1;
        }
        0
    }
    /// C#: FightLabTwentySimple.cs:36
    fn on_game_over_all_session(&self) {}
}

fn make(missions: &'static str) -> ScriptInstance {
    ScriptInstance::GameControl(Rc::new(FightLabTwenty { data: APVEGameControlData::default(), missions }))
}

/// `new FightLabTwentySimple()`.
pub fn simple() -> ScriptInstance {
    make("102")
}

/// `new FightLabTwentyNormal()`.
pub fn normal() -> ScriptInstance {
    make("112")
}

/// `new FightLabTwentyHard()`.
pub fn hard() -> ScriptInstance {
    make("122")
}
