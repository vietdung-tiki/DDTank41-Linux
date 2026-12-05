//! C#: Game.Logic/Cmd/GeneralCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/GeneralCommand.cs:7 `class GeneralCommand : ICommandHandler` [GameCommand(99, "使用飞行技能")]
pub struct GeneralCommand;

impl ICommandHandler for GeneralCommand {
    /// C#: Cmd/GeneralCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/GeneralCommand.cs:9")
    }
}
