//! C#: Game.Logic/Cmd/PassDramaCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PassDramaCommand.cs:7 `class PassDramaCommand : ICommandHandler` [GameCommand(133, "跳过剧情动画")]
pub struct PassDramaCommand;

impl ICommandHandler for PassDramaCommand {
    /// C#: Cmd/PassDramaCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, _packet: &mut Packet) {
        // `game is PVEGame && ...`: false (PVE only)
    }
}
