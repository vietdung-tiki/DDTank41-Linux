//! C#: Game.Logic/Cmd/MoveStartCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/MoveStartCommand.cs:8 `class MoveStartCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.MOVESTART, "开始移动")]
pub struct MoveStartCommand;

impl ICommandHandler for MoveStartCommand {
    /// C#: Cmd/MoveStartCommand.cs:10
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if !player.is_attacking() {
            return;
        }
        let _recording = packet.read_bool().expect("ReadBoolean past the packet end");
        let type_ = packet.read_byte().expect("ReadByte past the packet end");
        let x = packet.read_int().expect("ReadInt past the packet end");
        let y = packet.read_int().expect("ReadInt past the packet end");
        let dir = packet.read_byte().expect("ReadByte past the packet end");
        let is_living = packet.read_bool().expect("ReadBoolean past the packet end");
        let map_current_turn = packet.read_short().expect("ReadShort past the packet end");
        if game.turn_index() == map_current_turn as i32 {
        }
        game.send_player_move(player, type_ as i32, x, y, dir);
        let b: u8 = type_;
        let b2: u8 = b;
        if (b2 as u32) <= 1u32 {
            player.set_xy(x, y);
            player.start_moving();
            if player.y() - y > 1 || player.is_living() != is_living {
                game.send_player_move6(player, 3, player.x(), player.y(), dir, is_living);
            }
        }
    }
}
