//! C#: Game.Logic/Cmd/LoadCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/LoadCommand.cs:7 `class LoadCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.LOAD, "游戏加载进度")]
pub struct LoadCommand;

impl ICommandHandler for LoadCommand {
    /// C#: Cmd/LoadCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/LoadCommand.cs:9")
    }
}
