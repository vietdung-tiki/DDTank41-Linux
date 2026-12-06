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
        // C# keeps the same GSPacketIn object; nothing else reads it after it is queued
        Rc::new(ProcessPacketAction { packet: RefCell::new(pkg.clone()), player: RefCell::new(Some(player.clone())) })
    }
}

impl IAction for ProcessPacketAction {
    /// C#: Actions/ProcessPacketAction.cs:24
    fn execute(&self, game: &Rc<BaseGame>, _tick: i64) {
        let player = self.player.borrow().clone().expect("null: m_player");
        if !player.is_active() {
            return;
        }
        let type_ = ETankCmdType(self.packet.borrow_mut().read_byte().expect("ReadByte past the packet end") as i32);
        // try { ... } catch (Exception) { log.Error(...) }
        let _ = try_catch(|| {
            let handler = CommandMgr::load_command_handler(type_.0);
            if let Some(handler) = handler {
                // the borrow is of this action's own packet, which no other code can reach
                let mut pkt = self.packet.borrow_mut();
                handler.handle_command(game, &player, &mut pkt);
            } else {
                // log.Error($"Player Id: {m_player.Id}"): logging not ported
            }
        });
    }
    /// C#: Actions/ProcessPacketAction.cs:52
    fn is_finished(&self, _tick: i64) -> bool {
        true
    }
}

// C#: Actions/ProcessPacketAction.cs:12 static ILog log: not ported (logging / Random -> crate::rnd)
