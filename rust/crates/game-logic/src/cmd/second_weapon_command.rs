//! C#: Game.Logic/Cmd/SecondWeaponCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SecondWeaponCommand.cs:7 `class SecondWeaponCommand : ICommandHandler` [GameCommand(84, "副武器")]
pub struct SecondWeaponCommand;

impl ICommandHandler for SecondWeaponCommand {
    /// C#: Cmd/SecondWeaponCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/SecondWeaponCommand.cs:9")
    }
}
