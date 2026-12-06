//! C#: Game.Logic/Cmd/SelectObjectCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SelectObjectCommand.cs:7 `class SelectObjectCommand : ICommandHandler` [GameCommand(138, "副武器")]
pub struct SelectObjectCommand;

impl ICommandHandler for SelectObjectCommand {
    /// C#: Cmd/SelectObjectCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, packet: &mut Packet) {
        packet.read_int().expect("ReadInt past the packet end");
        packet.read_int().expect("ReadInt past the packet end");
    }
}
