//! C#: Game.Logic/Cmd/DirectionCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/DirectionCommand.cs:7 `class DirectionCommand : ICommandHandler` [GameCommand(7, "改变方向")]
pub struct DirectionCommand;

impl ICommandHandler for DirectionCommand {
    /// C#: Cmd/DirectionCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        player.set_direction(packet.read_int().expect("ReadInt past the packet end"));
        let living: Rc<dyn LivingObj> = player.clone();
        game.send_living_update_direction(&living);
    }
}
