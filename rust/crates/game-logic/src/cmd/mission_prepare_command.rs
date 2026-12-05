//! C#: Game.Logic/Cmd/MissionPrepareCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MissionPrepareCommand.cs:7 `class MissionPrepareCommand : ICommandHandler` [GameCommand(116, "关卡准备")]
pub struct MissionPrepareCommand;

impl ICommandHandler for MissionPrepareCommand {
    /// C#: Cmd/MissionPrepareCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/MissionPrepareCommand.cs:9")
    }
}
