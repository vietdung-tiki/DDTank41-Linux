//! C#: Game.Logic/AbstractGame.cs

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
        let rt = self.room_type.get();
        if rt != ERoomType::Match && rt != ERoomType::Freedom {
            if rt != ERoomType::EliteGameScore {
                return rt == ERoomType::EliteGameChampion;
            }
            return true;
        }
        true
    }
    /// C#: AbstractGame.cs:46
    pub fn is_match_or_freedom(&self) -> bool {
        let rt = self.room_type.get();
        if rt == ERoomType::Match || rt == ERoomType::Freedom {
            return true;
        }
        false
    }
    /// C#: AbstractGame.cs:77 (virtual)
    pub fn start(&self) {
        self.on_game_started();
    }
    /// C#: AbstractGame.cs:82 (virtual)
    pub fn abstract_stop(&self) {
        self.on_game_stopped();
    }
    /// C#: AbstractGame.cs:86 (virtual). A PVEGame runs its override (PVEGame.cs:2184).
    pub fn stop_time_out(&self) {
        if self.is_pve {
            return self.pve_stop_time_out();
        }
        self.on_game_stopped();
    }
    /// C#: AbstractGame.cs:91 (virtual). A PVEGame runs its override (PVEGame.cs:426).
    pub fn can_add_player(&self) -> bool {
        if self.is_pve {
            return self.pve_can_add_player();
        }
        false
    }
    /// C#: AbstractGame.cs:96 (virtual)
    pub fn abstract_pause(&self, _time: i32) {}
    /// C#: AbstractGame.cs:100 (virtual)
    pub fn abstract_resume(&self) {}
    /// C#: AbstractGame.cs:104 (virtual). A PVEGame runs its override (PVEGame.cs:1320).
    pub fn mission_start(&self, host: &Rc<dyn GamePlayer>) {
        if self.is_pve {
            self.pve_mission_start(host);
        }
    }
    /// C#: AbstractGame.cs:108 (virtual)
    pub fn abstract_process_data(&self, _pkg: &mut Packet) {}
    /// C#: AbstractGame.cs:112 (virtual). A PVEGame runs its override (PVEGame.cs:290).
    pub fn add_player(&self, player: &Rc<dyn GamePlayer>) -> Option<Rc<Player>> {
        if self.is_pve {
            return self.pve_add_player(player);
        }
        None
    }
    /// C#: AbstractGame.cs:117 (virtual)
    pub fn abstract_remove_player(&self, _player: &Rc<dyn GamePlayer>, _is_kick: bool) -> Option<Rc<Player>> {
        None
    }
    /// C#: AbstractGame.cs:122
    pub fn dispose(&self) {
        // Interlocked.Exchange(ref int_1, 1) == 0
        if self.int_1.replace(1) == 0 {
            self.dispose_disposing(true);
        }
    }
    /// C#: AbstractGame.cs:130 (protected virtual; not overridden by BaseGame/PVPGame/BattleGame). A PVEGame
    /// runs its override (PVEGame.cs:740).
    pub fn dispose_disposing(&self, disposing: bool) {
        if self.is_pve {
            self.pve_dispose_disposing(disposing);
        }
    }
    /// C#: AbstractGame.cs:134 (protected)
    pub fn on_game_started(&self) {
        if self.game_started.is_set() {
            self.game_started.raise(&self.me());
        }
    }
    /// C#: AbstractGame.cs:142 (protected)
    pub fn on_game_stopped(&self) {
        if self.game_stopped.is_set() {
            self.game_stopped.raise(&self.me());
        }
    }
}
