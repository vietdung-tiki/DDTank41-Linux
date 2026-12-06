//! C#: Game.Logic/Cmd/FireTagCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/FireTagCommand.cs:7 `class FireTagCommand : ICommandHandler` [GameCommand(96, "准备开炮")]
pub struct FireTagCommand;

impl ICommandHandler for FireTagCommand {
    /// C#: Cmd/FireTagCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if player.is_attacking() {
            packet.param1 = player.id();
            game.send_to_all(packet);
            game.send_sync_life_time();
            if packet.read_bool().expect("ReadBoolean past the packet end") {
                let speed_time = packet.read_byte().expect("ReadByte past the packet end");
                player.prepare_shoot(speed_time);
            }
        }
    }
}
