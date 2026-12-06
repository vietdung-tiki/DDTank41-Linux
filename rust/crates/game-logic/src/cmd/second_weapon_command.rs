//! C#: Game.Logic/Cmd/SecondWeaponCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SecondWeaponCommand.cs:7 `class SecondWeaponCommand : ICommandHandler` [GameCommand(84, "副武器")]
pub struct SecondWeaponCommand;

impl ICommandHandler for SecondWeaponCommand {
    /// C#: Cmd/SecondWeaponCommand.cs:9
    fn handle_command(&self, _game: &Rc<BaseGame>, player: &Rc<Player>, _packet: &mut Packet) {
        player.use_second_weapon();
        let mut pkg = Packet::new(91);
        pkg.write_byte(84);
        pkg.write_int(player.deputy_weapon_count());
        player.player_detail().send_tcp(&mut pkg);
    }
}
