//! Fighting.Server (C#: Fighting.Server/) in Rust: the battle server Road connects to.
//!
//! Structure (docs/rust/FIGHTING_PLAN.md, docs/rust/fighting-protocol.md):
//! - the **core** is the literal port of Fighting.Server: [`server_client::ServerClient`] (one
//!   Road connection: framing, login, packet handlers, senders), [`rooms`] (ProxyRoom,
//!   ProxyRoomMgr and its actions), [`games`] (GameMgr; BattleGame lives in game-logic),
//!   [`game_objects`] (ProxyPlayer = game-logic's `GamePlayer`), [`guild`]. It is a synchronous,
//!   single-threaded state machine: C#'s statics are thread-locals, its inputs are bytes from a
//!   connection plus [`rooms::proxy_room_mgr::room_tick`] / [`games::game_mgr::game_tick`] calls
//!   with a clock (`game_logic::clock`).
//! - [`net`] is the thin production layer around it: a tokio TCP listener whose connections feed
//!   one core thread that also runs the 20 ms room loop and the 40 ms game loop.
//! - [`replay`] drives the same core from a FightHarness trace (docs/rust/fight-harness.md).

pub mod console;
pub mod db;
pub mod fight_server;
pub mod fight_server_config;
pub mod game_objects;
pub mod games;
pub mod guild;
pub mod net;
pub mod replay;
pub mod rooms;
pub mod rsa_xml;
pub mod server_client;
pub mod servers;

use std::rc::Rc;

use game_logic::igame_player::GamePlayer;

/// C# reference equality of two `IGamePlayer`s (ProxyPlayer does not override Equals).
pub fn same_player(a: &Rc<dyn GamePlayer>, b: &Rc<dyn GamePlayer>) -> bool {
    Rc::as_ptr(a) as *const () == Rc::as_ptr(b) as *const ()
}
