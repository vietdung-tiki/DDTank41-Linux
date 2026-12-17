//! C#: Game.Logic/AI/AMissionControl.cs (complete).

use crate::prelude::*;

/// C#: AI/AMissionControl.cs:5 fields of `abstract class AMissionControl`.
#[derive(Default)]
pub struct AMissionControlData {
    /// C#: AMissionControl.cs:7 m_game (a PVEGame; `Weak`: the game owns its mission AI)
    pub game: RefCell<Option<Weak<BaseGame>>>,
}

impl AMissionControlData {
    /// C#: AMissionControl.cs:9 property `Game` (get). None = C# null.
    pub fn game(&self) -> Option<Rc<BaseGame>> {
        self.game.borrow().as_ref().and_then(|w| w.upgrade())
    }
    /// C#: AMissionControl.cs:9 property `Game` (set)
    pub fn set_game(&self, value: Option<&Rc<BaseGame>>) {
        *self.game.borrow_mut() = value.map(Rc::downgrade);
    }
}

/// C#: AI/AMissionControl.cs:5 `abstract class AMissionControl`. Provided methods = C# base bodies.
pub trait AMissionControl: Any {
    fn mission(&self) -> &AMissionControlData;

    /// `Game` (get).
    fn game(&self) -> Option<Rc<BaseGame>> {
        self.mission().game()
    }

    /// C#: AMissionControl.cs:21
    fn calculate_score_grade(&self, score: i32) -> i32 {
        0
    }
    /// C#: AMissionControl.cs:26
    fn can_game_over(&self) -> bool {
        true
    }
    /// C#: AMissionControl.cs:31
    fn dispose(&self) {}
    /// C#: AMissionControl.cs:35
    fn do_other(&self) {}
    /// C#: AMissionControl.cs:39
    fn game_over_all_session(&self) {}
    /// C#: AMissionControl.cs:43
    fn on_begin_new_turn(&self) {}
    /// C#: AMissionControl.cs:47
    fn on_died(&self) {}
    /// C#: AMissionControl.cs:51
    fn on_game_over(&self) {}
    /// C#: AMissionControl.cs:55
    fn on_game_over_movie(&self) {}
    /// C#: AMissionControl.cs:59
    fn on_new_turn_started(&self) {}
    /// C#: AMissionControl.cs:63
    fn on_prepare_new_game(&self) {}
    /// C#: AMissionControl.cs:67
    fn on_prepare_new_session(&self) {}
    /// C#: AMissionControl.cs:71
    fn on_shooted(&self) {}
    /// C#: AMissionControl.cs:75
    fn on_start_game(&self) {}
    /// C#: AMissionControl.cs:79
    fn on_start_movie(&self) {}
    /// C#: AMissionControl.cs:83
    fn on_mission_event(&self, packet: &mut Packet) {}
    /// C#: AMissionControl.cs:87
    fn on_prepare_game_over(&self) {}
    /// C#: AMissionControl.cs:90
    fn on_waiting_game_state(&self) {}
    /// C#: AMissionControl.cs:94
    fn update_ui_data(&self) -> i32 {
        0
    }
    /// C#: AMissionControl.cs:99
    fn on_prepare_start_game(&self) {}
    /// C#: AMissionControl.cs:103
    fn on_general_command(&self, packet: &mut Packet) {}
    /// C#: AMissionControl.cs:107
    fn on_calculate_point(&self, point: i32, isdouble: bool) {}
    /// C#: AMissionControl.cs:112
    fn on_take_damage(&self) {}
    /// C#: AMissionControl.cs:114
    fn on_moving(&self) {}
}
