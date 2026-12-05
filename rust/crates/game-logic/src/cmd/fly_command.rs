//! C#: Game.Logic/Cmd/FlyCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/FlyCommand.cs:7 `class FlyCommand : ICommandHandler` [GameCommand(40, "使用飞行技能")]
pub struct FlyCommand;

impl ICommandHandler for FlyCommand {
    /// C#: Cmd/FlyCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/FlyCommand.cs:9")
    }
}
