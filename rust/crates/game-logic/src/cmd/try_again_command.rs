//! C#: Game.Logic/Cmd/TryAgainCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/TryAgainCommand.cs:9 `class TryAgainCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.GAME_MISSION_TRY_AGAIN, "关卡失败再试一次")]
pub struct TryAgainCommand;

impl ICommandHandler for TryAgainCommand {
    /// C#: Cmd/TryAgainCommand.cs:11
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/TryAgainCommand.cs:11")
    }
}
