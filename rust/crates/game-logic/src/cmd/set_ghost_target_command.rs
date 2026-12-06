//! C#: Game.Logic/Cmd/SetGhostTargetCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SetGhostTargetCommand.cs:7 `class SetGhostTargetCommand : ICommandHandler` [GameCommand(54, "设置鬼魂目标")]
pub struct SetGhostTargetCommand;

impl ICommandHandler for SetGhostTargetCommand {
    /// C#: Cmd/SetGhostTargetCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if !player.is_living() {
            let mut tp = player.target_point.get();
            tp.x = packet.read_int().expect("ReadInt past the packet end");
            player.target_point.set(tp);
            let mut tp = player.target_point.get();
            tp.y = packet.read_int().expect("ReadInt past the packet end");
            player.target_point.set(tp);
        }
    }
}
