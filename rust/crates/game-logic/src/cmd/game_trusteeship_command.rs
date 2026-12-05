//! C#: Game.Logic/Cmd/GameTrusteeshipCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/GameTrusteeshipCommand.cs:7 `class GameTrusteeshipCommand : ICommandHandler` [GameCommand(149, "使用道具")]
pub struct GameTrusteeshipCommand;

impl ICommandHandler for GameTrusteeshipCommand {
    /// C#: Cmd/GameTrusteeshipCommand.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/GameTrusteeshipCommand.cs:9")
    }
}
