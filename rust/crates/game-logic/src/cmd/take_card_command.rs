//! C#: Game.Logic/Cmd/TakeCardCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/TakeCardCommand.cs:7 `class TakeCardCommand : ICommandHandler` [GameCommand(98, "翻牌")]
pub struct TakeCardCommand;

impl ICommandHandler for TakeCardCommand {
    /// C#: Cmd/TakeCardCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/TakeCardCommand.cs:9")
    }
}
