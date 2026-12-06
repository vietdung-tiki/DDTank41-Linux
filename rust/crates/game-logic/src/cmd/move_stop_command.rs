//! C#: Game.Logic/Cmd/MoveStopCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MoveStopCommand.cs:7 `class MoveStopCommand : ICommandHandler` [GameCommand(10, "开始移动")]
pub struct MoveStopCommand;

impl ICommandHandler for MoveStopCommand {
    /// C#: Cmd/MoveStopCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, _packet: &mut Packet) {
        // empty in C#
    }
}
