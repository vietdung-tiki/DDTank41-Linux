//! C#: Game.Logic/Cmd/SelectObjectCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SelectObjectCommand.cs:7 `class SelectObjectCommand : ICommandHandler` [GameCommand(138, "副武器")]
pub struct SelectObjectCommand;

impl ICommandHandler for SelectObjectCommand {
    /// C#: Cmd/SelectObjectCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/SelectObjectCommand.cs:9")
    }
}
