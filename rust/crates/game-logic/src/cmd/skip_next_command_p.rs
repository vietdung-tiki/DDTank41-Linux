//! C#: Game.Logic/Cmd/SkipNextCommandP.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SkipNextCommandP.cs:7 `class SkipNextCommandP : ICommandHandler` [GameCommand(12, "跳过")]
pub struct SkipNextCommandP;

impl ICommandHandler for SkipNextCommandP {
    /// C#: Cmd/SkipNextCommandP.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if player.is_attacking() {
            player.skip(packet.read_byte().expect("ReadByte past the packet end") as i32);
            player.pet_effects().crit_rate.set(0);
        }
    }
}
