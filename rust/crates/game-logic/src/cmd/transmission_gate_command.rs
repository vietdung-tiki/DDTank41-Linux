//! C#: Game.Logic/Cmd/TransmissionGateCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/TransmissionGateCommand.cs:7 `class TransmissionGateCommand : ICommandHandler` [GameCommand(137, "Transmission Gate")]
pub struct TransmissionGateCommand;

impl ICommandHandler for TransmissionGateCommand {
    /// C#: Cmd/TransmissionGateCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if (game.game_state() == EGameState::SessionPrepared || game.game_state() == EGameState::GameOver) && packet.read_bool().expect("ReadBoolean past the packet end") {
            player.ready.set(true);
            game.check_state(0);
        }
    }
}
