//! C#: Game.Logic/Cmd/SkipNextCommandP.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/SkipNextCommandP.cs:7 `class SkipNextCommandP : ICommandHandler` [GameCommand(12, "跳过")]
pub struct SkipNextCommandP;

impl ICommandHandler for SkipNextCommandP {
    /// C#: Cmd/SkipNextCommandP.cs:9
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/SkipNextCommandP.cs:9")
    }
}
