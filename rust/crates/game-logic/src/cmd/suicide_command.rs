//! C#: Game.Logic/Cmd/SuicideCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SuicideCommand.cs:7 `class SuicideCommand : ICommandHandler` [GameCommand(17, "自杀")]
pub struct SuicideCommand;

impl ICommandHandler for SuicideCommand {
    /// C#: Cmd/SuicideCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/SuicideCommand.cs:9")
    }
}
