//! C#: Game.Logic/Cmd/StuntCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/StuntCommand.cs:7 `class StuntCommand : ICommandHandler` [GameCommand(15, "使用必杀技能")]
pub struct StuntCommand;

impl ICommandHandler for StuntCommand {
    /// C#: Cmd/StuntCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/StuntCommand.cs:9")
    }
}
