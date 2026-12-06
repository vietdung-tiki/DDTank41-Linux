//! C#: Game.Logic/Cmd/PaymentTakeCardCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PaymentTakeCardCommand.cs:8 `class PaymentTakeCardCommand : ICommandHandler` [GameCommand(114, "付费翻牌")]
pub struct PaymentTakeCardCommand;

impl ICommandHandler for PaymentTakeCardCommand {
    /// C#: Cmd/PaymentTakeCardCommand.cs:10
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if player.has_payment_take_card.get() {
            return;
        }
        let flag: bool;
        if player.get_fight_buff_by_type(BuffType::Card_Get).is_some() && !game.is_special_pve() && player.player_detail().use_pay_buff(BuffType::Card_Get) {
            flag = true;
        } else {
            let num = if player.player_detail().player_character().type_vip.get() > 0 { 437 } else { 486 };
            flag = player.player_detail().remove_money(num) > 0;
        }
        if flag {
            let index = packet.read_byte().expect("ReadByte past the packet end") as i32;
            player.can_take_out.set(player.can_take_out.get() + 1);
            player.finish_take_card.set(false);
            player.has_payment_take_card.set(true);
            let cards_len = game.cards.borrow().len() as i32;
            if index >= 0 && index < cards_len {
                game.take_card_index(player, index, false);
            } else {
                game.take_card(player);
            }
        } else {
            player.player_detail().send_insufficient_money(1);
        }
    }
}
