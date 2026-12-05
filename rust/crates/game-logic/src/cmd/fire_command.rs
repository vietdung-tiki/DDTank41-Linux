//! C#: Game.Logic/Cmd/FireCommand.cs (complete skeleton).

use crate::prelude::*;

/// C#: Cmd/FireCommand.cs:9 `class FireCommand : ICommandHandler` [GameCommand(2, "用户开炮")]
pub struct FireCommand;

impl ICommandHandler for FireCommand {
    /// C#: Cmd/FireCommand.cs:19
    fn handle_command(&self, game: &Rc<BaseGame>, player: &Rc<Player>, packet: &mut Packet) {
        todo!("C#: Cmd/FireCommand.cs:19")
    }
}

// C#: Cmd/FireCommand.cs:11 `public static List<string> aimUsers` (= an empty list: every entry is commented out)
thread_local! {
    pub static AIM_USERS: RefCell<Vec<String>> = RefCell::new(Vec::new());
}
