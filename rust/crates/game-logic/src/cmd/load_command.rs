//! C#: Game.Logic/Cmd/LoadCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/LoadCommand.cs:7 `class LoadCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.LOAD, "游戏加载进度")]
pub struct LoadCommand;

impl ICommandHandler for LoadCommand {
    /// C#: Cmd/LoadCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        player.set_loading_process(packet.read_int().expect("ReadInt past the packet end"));
        let mut pkg = Packet::new(EPackageTypeLogic::GAME_CMD.0 as i16);
        pkg.write_byte(ETankCmdType::LOAD.0 as u8);
        if game.game_state() == EGameState::Loading {
            if player.loading_process() >= 100 {
                game.check_state(0);
            }
            pkg.write_int(player.loading_process());
            pkg.write_int(player.player_detail().zone_id());
            pkg.write_int(player.player_detail().player_character().id.get());
            game.send_to_all(&mut pkg);
        }
    }
}
