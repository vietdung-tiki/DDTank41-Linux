//! C#: Game.Logic/Cmd/PetKillCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PetKillCommand.cs:7 `class PetKillCommand : ICommandHandler` [GameCommand(144, "使用道具")]
pub struct PetKillCommand;

impl ICommandHandler for PetKillCommand {
    /// C#: Cmd/PetKillCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if game.game_state() == EGameState::Playing && !player.get_seal_state_pet() {
            let skill_id = packet.read_int().expect("ReadInt past the packet end");
            let type_ = packet.read_int().expect("ReadInt past the packet end");
            player.pet_use_kill(skill_id, type_);
        }
    }
}
