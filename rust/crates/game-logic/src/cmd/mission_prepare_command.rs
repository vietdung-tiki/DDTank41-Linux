//! C#: Game.Logic/Cmd/MissionPrepareCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MissionPrepareCommand.cs:7 `class MissionPrepareCommand : ICommandHandler` [GameCommand(116, "关卡准备")]
pub struct MissionPrepareCommand;

impl ICommandHandler for MissionPrepareCommand {
    /// C#: Cmd/MissionPrepareCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if game.game_state() == EGameState::SessionPrepared || game.game_state() == EGameState::GameOver {
            let flag = packet.read_bool().expect("ReadBoolean past the packet end");
            if player.ready.get() != flag {
                player.ready.set(flag);
                game.send_to_all(packet);
            }
        }
    }
}
