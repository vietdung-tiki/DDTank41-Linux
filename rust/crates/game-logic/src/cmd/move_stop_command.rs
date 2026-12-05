//! C#: Game.Logic/Cmd/MoveStopCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MoveStopCommand.cs:7 `class MoveStopCommand : ICommandHandler` [GameCommand(10, "开始移动")]
pub struct MoveStopCommand;

impl ICommandHandler for MoveStopCommand {
    /// C#: Cmd/MoveStopCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/MoveStopCommand.cs:9")
    }
}
