//! C#: Game.Logic/Cmd/PropUseCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PropUseCommand.cs:11 `class PropUseCommand : ICommandHandler` [GameCommand(32, "使用道具")]
pub struct PropUseCommand;

impl ICommandHandler for PropUseCommand {
    /// C#: Cmd/PropUseCommand.cs:13
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/PropUseCommand.cs:13")
    }
}
