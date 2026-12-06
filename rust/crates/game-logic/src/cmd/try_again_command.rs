//! C#: Game.Logic/Cmd/TryAgainCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/TryAgainCommand.cs:9 `class TryAgainCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.GAME_MISSION_TRY_AGAIN, "关卡失败再试一次")]
pub struct TryAgainCommand;

impl ICommandHandler for TryAgainCommand {
    /// C#: Cmd/TryAgainCommand.cs:11
    fn handle_command(&self, _game: &Rc<BaseGame>, _player: &Rc<Player>, _packet: &mut Packet) {
        // `game is PVEGame`: false (PVE only)
    }
}
