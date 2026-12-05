//! C#: Game.Logic/Cmd/PaymentTakeCardCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PaymentTakeCardCommand.cs:8 `class PaymentTakeCardCommand : ICommandHandler` [GameCommand(114, "付费翻牌")]
pub struct PaymentTakeCardCommand;

impl ICommandHandler for PaymentTakeCardCommand {
    /// C#: Cmd/PaymentTakeCardCommand.cs:10
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/PaymentTakeCardCommand.cs:10")
    }
}
