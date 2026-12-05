//! C#: Game.Logic/Cmd/WannaLeadCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/WannaLeadCommand.cs:7 `class WannaLeadCommand : ICommandHandler` [GameCommand(97, "希望成为队长")]
pub struct WannaLeadCommand;

impl ICommandHandler for WannaLeadCommand {
    /// C#: Cmd/WannaLeadCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/WannaLeadCommand.cs:9")
    }
}
