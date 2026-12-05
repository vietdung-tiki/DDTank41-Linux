//! C#: Game.Logic/Cmd/MissionStartCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MissionStartCommand.cs:6 `class MissionStartCommand : ICommandHandler` 
pub struct MissionStartCommand;

impl ICommandHandler for MissionStartCommand {
    /// C#: Cmd/MissionStartCommand.cs:8
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/MissionStartCommand.cs:8")
    }
}
