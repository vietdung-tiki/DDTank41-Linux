//! C#: Game.Logic/AbstractGame.cs -- skeleton (phase 2); see DESIGN.md.

//! AbstractGame's fields live in [`BaseGame`] (one struct for the whole AbstractGame -> BaseGame ->
//! PVPGame -> BattleGame chain). Its methods are here, as `impl BaseGame`. Virtual methods that a
//! subclass overrides carry the `abstract_` prefix (the C# body); the public name is the most-derived one.

use crate::prelude::*;

impl BaseGame {
    /// C#: AbstractGame.cs:21 property `Id`
    pub fn id(&self) -> i32 { self.int_0.get() }
    /// C#: AbstractGame.cs:23 property `RoomType`
    pub fn room_type(&self) -> ERoomType { self.room_type.get() }
    /// C#: AbstractGame.cs:25 property `GameType`
    pub fn game_type(&self) -> EGameType { self.game_type.get() }
    /// C#: AbstractGame.cs:27 property `TimeType`
    pub fn time_type(&self) -> i32 { self.time_type.get() }
    /// C#: AbstractGame.cs:33
    pub fn is_pvp(&self) -> bool {
        todo!("C#: AbstractGame.cs:33")
    }
    /// C#: AbstractGame.cs:46
    pub fn is_match_or_freedom(&self) -> bool {
        todo!("C#: AbstractGame.cs:46")
    }
    /// C#: AbstractGame.cs:77 (virtual)
    pub fn start(&self) {
        todo!("C#: AbstractGame.cs:77")
    }
    /// C#: AbstractGame.cs:82 (virtual)
    pub fn abstract_stop(&self) {
        todo!("C#: AbstractGame.cs:82")
    }
    /// C#: AbstractGame.cs:86 (virtual)
    pub fn stop_time_out(&self) {
        todo!("C#: AbstractGame.cs:86")
    }
    /// C#: AbstractGame.cs:91 (virtual)
    pub fn can_add_player(&self) -> bool {
        todo!("C#: AbstractGame.cs:91")
    }
    /// C#: AbstractGame.cs:96 (virtual)
    pub fn abstract_pause(&self, time: i32) {
        todo!("C#: AbstractGame.cs:96")
    }
    /// C#: AbstractGame.cs:100 (virtual)
    pub fn abstract_resume(&self) {
        todo!("C#: AbstractGame.cs:100")
    }
    /// C#: AbstractGame.cs:104 (virtual)
    pub fn mission_start(&self, host: &Rc<dyn GamePlayer>) {
        todo!("C#: AbstractGame.cs:104")
    }
    /// C#: AbstractGame.cs:108 (virtual)
    pub fn abstract_process_data(&self, pkg: &mut Packet) {
        todo!("C#: AbstractGame.cs:108")
    }
    /// C#: AbstractGame.cs:112 (virtual)
    pub fn add_player(&self, player: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        todo!("C#: AbstractGame.cs:112")
    }
    /// C#: AbstractGame.cs:117 (virtual)
    pub fn abstract_remove_player(&self, player: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        todo!("C#: AbstractGame.cs:117")
    }
    /// C#: AbstractGame.cs:122
    pub fn dispose(&self) {
        todo!("C#: AbstractGame.cs:122")
    }
    /// C#: AbstractGame.cs:130 (protected virtual)
    pub fn dispose_disposing(&self, disposing: bool) {
        todo!("C#: AbstractGame.cs:130")
    }
    /// C#: AbstractGame.cs:134 (protected)
    pub fn on_game_started(&self) {
        todo!("C#: AbstractGame.cs:134")
    }
    /// C#: AbstractGame.cs:142 (protected)
    pub fn on_game_stopped(&self) {
        todo!("C#: AbstractGame.cs:142")
    }
}
