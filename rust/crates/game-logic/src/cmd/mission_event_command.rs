//! C#: Game.Logic/Cmd/MissionEventCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MissionEventCommand.cs:7 `class MissionEventCommand : ICommandHandler` [GameCommand(23, "触发关卡事件")]
pub struct MissionEventCommand;

impl ICommandHandler for MissionEventCommand {
    /// C#: Cmd/MissionEventCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, _player: &Rc<Player>, packet: &mut Packet) {
        if game.is_pve_game() {
            game.general_command(packet);
        }
    }
}
