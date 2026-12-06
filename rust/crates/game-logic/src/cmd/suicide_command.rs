//! C#: Game.Logic/Cmd/SuicideCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SuicideCommand.cs:7 `class SuicideCommand : ICommandHandler` [GameCommand(17, "自杀")]
pub struct SuicideCommand;

impl ICommandHandler for SuicideCommand {
    /// C#: Cmd/SuicideCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if player.is_living() && game.game_state() == EGameState::Playing {
            packet.param1 = player.id();
            game.send_to_all(packet);
            player.die();
            game.check_state(0);
        }
    }
}
