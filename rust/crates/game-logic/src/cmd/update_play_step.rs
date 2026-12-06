//! C#: Game.Logic/Cmd/UpdatePlayStep.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/UpdatePlayStep.cs:9 `class UpdatePlayStep : ICommandHandler` [GameCommand(25, "希望成为队长")]
pub struct UpdatePlayStep;

impl ICommandHandler for UpdatePlayStep {
    /// C#: Cmd/UpdatePlayStep.cs:13
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, packet: &mut Packet) {
        packet.read_int().expect("ReadInt past the packet end");
        packet.read_string().expect("ReadString past the packet end");
    }
}

// C#: Cmd/UpdatePlayStep.cs:11 static ILog log: not ported (logging / Random -> crate::rnd)
