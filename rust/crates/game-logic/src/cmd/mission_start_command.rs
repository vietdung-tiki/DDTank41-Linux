//! C#: Game.Logic/Cmd/MissionStartCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MissionStartCommand.cs:6 `class MissionStartCommand : ICommandHandler` 
pub struct MissionStartCommand;

impl ICommandHandler for MissionStartCommand {
    /// C#: Cmd/MissionStartCommand.cs:8
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if (game.game_state() == EGameState::SessionPrepared || game.game_state() == EGameState::GameOver) && packet.read_bool().expect("ReadBoolean past the packet end") {
            player.ready.set(true);
            game.check_state(0);
        }
    }
}
