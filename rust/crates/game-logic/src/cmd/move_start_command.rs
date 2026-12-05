//! C#: Game.Logic/Cmd/MoveStartCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MoveStartCommand.cs:8 `class MoveStartCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.MOVESTART, "开始移动")]
pub struct MoveStartCommand;

impl ICommandHandler for MoveStartCommand {
    /// C#: Cmd/MoveStartCommand.cs:10
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/MoveStartCommand.cs:10")
    }
}
