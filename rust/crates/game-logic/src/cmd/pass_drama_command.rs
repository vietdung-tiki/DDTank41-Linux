//! C#: Game.Logic/Cmd/PassDramaCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PassDramaCommand.cs:7 `class PassDramaCommand : ICommandHandler` [GameCommand(133, "跳过剧情动画")]
pub struct PassDramaCommand;

impl ICommandHandler for PassDramaCommand {
    /// C#: Cmd/PassDramaCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, _player: &Rc<Player>, packet: &mut Packet) {
        if game.is_pve_game() && game.game_state() != EGameState::Playing {
            game.set_is_pass_drama(packet.read_bool().expect("ReadBoolean past the packet end"));
            game.check_state(0);
        }
    }
}
