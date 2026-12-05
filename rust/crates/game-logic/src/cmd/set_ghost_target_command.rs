//! C#: Game.Logic/Cmd/SetGhostTargetCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SetGhostTargetCommand.cs:7 `class SetGhostTargetCommand : ICommandHandler` [GameCommand(54, "设置鬼魂目标")]
pub struct SetGhostTargetCommand;

impl ICommandHandler for SetGhostTargetCommand {
    /// C#: Cmd/SetGhostTargetCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/SetGhostTargetCommand.cs:9")
    }
}
