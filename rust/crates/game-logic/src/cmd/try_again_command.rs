//! C#: Game.Logic/Cmd/TryAgainCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/TryAgainCommand.cs:9 `class TryAgainCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.GAME_MISSION_TRY_AGAIN, "关卡失败再试一次")]
pub struct TryAgainCommand;

impl ICommandHandler for TryAgainCommand {
    /// C#: Cmd/TryAgainCommand.cs:11
    fn handle_command(&self, game: &Rc<BaseGame>, _player: &Rc<Player>, packet: &mut Packet) {
        if game.is_pve_game() {
            let _try_again = packet.read_int().expect("ReadInt past the packet end");
            let _is_host = packet.read_bool().expect("ReadBoolean past the packet end");
            game.pve.want_try_again.set(0);
            game.stop_time_out();
            game.send_to_all(packet);
            game.stop();
            game.send_mission_try_again();
        }
    }
}
