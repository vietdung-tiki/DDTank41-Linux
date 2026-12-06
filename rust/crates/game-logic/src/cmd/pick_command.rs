//! C#: Game.Logic/Cmd/PickCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PickCommand.cs:7 `class PickCommand : ICommandHandler` [GameCommand(49, "战斗中拾取箱子")]
pub struct PickCommand;

impl ICommandHandler for PickCommand {
    /// C#: Cmd/PickCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        player.open_box(packet.read_int().expect("ReadInt past the packet end"));
    }
}
