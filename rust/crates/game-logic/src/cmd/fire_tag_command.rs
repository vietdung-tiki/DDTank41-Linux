//! C#: Game.Logic/Cmd/FireTagCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/FireTagCommand.cs:7 `class FireTagCommand : ICommandHandler` [GameCommand(96, "准备开炮")]
pub struct FireTagCommand;

impl ICommandHandler for FireTagCommand {
    /// C#: Cmd/FireTagCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/FireTagCommand.cs:9")
    }
}
