//! C#: Game.Logic/Cmd/BotCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/BotCommand.cs:14 `class BotCommand : ICommandHandler` [GameCommand((byte)eTankCmdType.BOT_COMMAND, "战胜关卡中Boss翻牌")]
pub struct BotCommand;

impl ICommandHandler for BotCommand {
    /// C#: Cmd/BotCommand.cs:16
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/BotCommand.cs:16")
    }
}
