//! C#: Game.Logic/Cmd/WannaLeadCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/WannaLeadCommand.cs:7 `class WannaLeadCommand : ICommandHandler` [GameCommand(97, "希望成为队长")]
pub struct WannaLeadCommand;

impl ICommandHandler for WannaLeadCommand {
    /// C#: Cmd/WannaLeadCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, _packet: &mut Packet) {
        // empty in C#
    }
}
