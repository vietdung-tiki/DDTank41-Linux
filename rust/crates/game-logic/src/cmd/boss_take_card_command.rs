//! C#: Game.Logic/Cmd/BossTakeCardCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/BossTakeCardCommand.cs:7 `class BossTakeCardCommand : ICommandHandler` [GameCommand(130, "战胜关卡中Boss翻牌")]
pub struct BossTakeCardCommand;

impl ICommandHandler for BossTakeCardCommand {
    /// C#: Cmd/BossTakeCardCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if !player.finish_take_card.get() && player.can_take_out.get() > 0 {
            let index = packet.read_byte().expect("ReadByte past the packet end") as i32;
            let cards_len = game.cards.borrow().len() as i32;
            if index < 0 || index > cards_len {
                game.take_card(player);
            } else {
                game.take_card_index(player, index, false);
            }
        }
    }
}
