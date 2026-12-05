//! C#: Game.Logic/Actions/ProcessPacketAction.cs (complete skeleton).

use crate::prelude::*;

/// C#: Actions/ProcessPacketAction.cs:10 `class ProcessPacketAction : IAction`
pub struct ProcessPacketAction {
    /// C#: 14 m_packet
    pub packet: RefCell<Packet>,
    /// C#: 16 m_player
    pub player: RefCell<Option<Rc<Player>>>,
}

impl ProcessPacketAction {
    /// C#: Actions/ProcessPacketAction.cs:18 (constructor)
    pub fn new(player: &Rc<Player>, pkg: &mut Packet) -> Rc<Self> {
        todo!("C#: Actions/ProcessPacketAction.cs:18")
    }
}

impl IAction for ProcessPacketAction {
    /// C#: Actions/ProcessPacketAction.cs:24
    fn execute(&self, game: &Rc<BaseGame>, tick: i64) {
        todo!("C#: Actions/ProcessPacketAction.cs:24")
    }
    /// C#: Actions/ProcessPacketAction.cs:52
    fn is_finished(&self, tick: i64) -> bool {
        todo!("C#: Actions/ProcessPacketAction.cs:52")
    }
}

// C#: Actions/ProcessPacketAction.cs:12 static ILog log: not ported (logging / Random -> crate::rnd)
