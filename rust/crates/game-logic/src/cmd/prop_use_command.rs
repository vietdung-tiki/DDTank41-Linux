//! C#: Game.Logic/Cmd/PropUseCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/PropUseCommand.cs:11 `class PropUseCommand : ICommandHandler` [GameCommand(32, "使用道具")]
pub struct PropUseCommand;

impl ICommandHandler for PropUseCommand {
    /// C#: Cmd/PropUseCommand.cs:13
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        if game.game_state() != EGameState::Playing || player.get_seal_state() {
            return;
        }
        let bag = packet.read_byte().expect("ReadByte past the packet end") as i32;
        let place = packet.read_int().expect("ReadInt past the packet end");
        let template_id = packet.read_int().expect("ReadInt past the packet end");
        let item = ItemMgr::find_item_template(template_id);
        let prop_bag = PropItemMgr::PROP_BAG;
        const BAG2: [&str; 22] = [
            "10001", "10002", "10003", "10004", "10005", "10006", "10007", "10008", "10009", "10010", "10011", "10012", "10013",
            "10014", "10015", "10016", "10017", "10018", "10019", "10020", "10021", "10022",
        ];
        const BAG1: [&str; 8] = ["10001", "10002", "10003", "10004", "10005", "10006", "10007", "10008"];
        if (bag == 2 && !BAG2.contains(&item.expect("null: item").template_id.to_string().as_str()))
            || item.is_none()
            || !player.check_can_use_item(item.unwrap())
            || !player.can_use_item(item.unwrap())
        {
            return;
        }
        let item = item.unwrap();

        if bag == 1 && !BAG1.contains(&item.template_id.to_string().as_str()) {
            return;
        }
        player.on_prop_use_item();
        if template_id == 10001 || template_id == 10002 || template_id == 10003 {
            player.can_fly.set(false);
        }
        if player.player_detail().use_prop_item(game, bag, place, template_id, player.is_living()) {
            if !player.use_item(item) {
                // BaseGame.log.Error("Using prop error"): logging not ported
            }
        } else {
            if bag == 2 && !player.player_detail().use_prop_item(game, bag, place, template_id, player.is_living()) {
                return;
            }
            if prop_bag.contains(&item.template_id) {
                player.use_item_place(item, place);
                player.on_prop_use_item();
                match template_id {
                    10001 => {
                        player.prop1.set(player.prop1.get() + 1);
                        if player.prop() < template_id * 2 {
                            player.set_prop(player.prop() + template_id);
                            return;
                        }
                    }
                    10003 => {
                        player.prop2.set(player.prop2.get() + 1);
                        return;
                    }
                    10002 => {
                        return;
                    }
                    10004 => {
                        if player.prop() < template_id * 2 {
                            player.set_prop(player.prop() + template_id);
                            return;
                        }
                    }
                    _ => {
                        return;
                    }
                }
            } else {
                player.player_detail().send_message("Vật phẩm lỗi hoặc không thể sử dụng.");
            }
        }
        // 10015 = Băng; CategoryID = 17 là thiên sứ; 10016 = bay; 10020 = xuyên; 10022 = hạt nhân
        if template_id == 10015 || template_id == 10016 {
            player.set_shoot_count(1);
            player.set_ball_count(1);
        } else if template_id == 10020 || template_id == 10022 {
            player.set_is_bomb_or_ignore_aemor(if template_id == 10020 { 1 } else { 2 });
        } else if item.category_id == 17 {
            player.set_shoot_count(1);
        }
    }
}
