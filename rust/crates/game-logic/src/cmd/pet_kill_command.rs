//! C#: Game.Logic/Cmd/PetKillCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PetKillCommand.cs:7 `class PetKillCommand : ICommandHandler` [GameCommand(144, "使用道具")]
pub struct PetKillCommand;

impl ICommandHandler for PetKillCommand {
    /// C#: Cmd/PetKillCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/PetKillCommand.cs:9")
    }
}
