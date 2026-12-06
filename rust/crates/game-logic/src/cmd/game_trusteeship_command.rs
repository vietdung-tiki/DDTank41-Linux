//! C#: Game.Logic/Cmd/GameTrusteeshipCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/GameTrusteeshipCommand.cs:7 `class GameTrusteeshipCommand : ICommandHandler` [GameCommand(149, "使用道具")]
pub struct GameTrusteeshipCommand;

impl ICommandHandler for GameTrusteeshipCommand {
    /// C#: Cmd/GameTrusteeshipCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        let _trusteeship_state = packet.read_bool().expect("ReadBoolean past the packet end");
        let mut pkg = Packet::new(91);
        pkg.write_byte(149);
        pkg.param2 = player.id();
        pkg.write_int(game.player_count());
        let all_players = game.get_all_players();
        for p in all_players.iter() {
            pkg.write_int(p.id());
            pkg.write_bool(false);
        }
        player.player_detail().send_tcp(&mut pkg);
    }
}
