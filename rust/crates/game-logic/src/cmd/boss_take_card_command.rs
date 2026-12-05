//! C#: Game.Logic/Cmd/BossTakeCardCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/BossTakeCardCommand.cs:7 `class BossTakeCardCommand : ICommandHandler` [GameCommand(130, "战胜关卡中Boss翻牌")]
pub struct BossTakeCardCommand;

impl ICommandHandler for BossTakeCardCommand {
    /// C#: Cmd/BossTakeCardCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/BossTakeCardCommand.cs:9")
    }
}
