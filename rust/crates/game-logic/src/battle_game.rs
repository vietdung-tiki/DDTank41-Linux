//! C#: Fighting.Server/Games/BattleGame.cs (class BattleGame : PVPGame) -- complete.
//!
//! BattleGame only reroutes packets to its two ProxyRooms and removes leavers from them. The room side
//! is the [`BattleRoom`] trait, implemented by the Fighting server's ProxyRoom (and by the harness).
//! The public `send_to_all_except` / `send_to_team_except` / `remove_player` here are the virtual
//! dispatchers: BattleGame's override when `battle` is set, else the BaseGame/PVPGame body.

use crate::prelude::*;

/// The ProxyRoom members BattleGame uses.
pub trait BattleRoom {
    /// ProxyRoom.RoomId
    fn room_id(&self) -> i32;
    /// ProxyRoom.SendToAll(GSPacketIn pkg, IGamePlayer except)
    fn send_to_all(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>);
    /// ProxyRoom.RemovePlayer(IGamePlayer): false when the player was not in the room
    fn remove_player(&self, gp: &Rc<dyn GamePlayer>) -> bool;
}

/// C#: BattleGame.cs:13-15 `m_roomBlue`, `m_roomRed` (both set by the ctor; C# null-checks them in SendToAll),
/// and `m_roomRedAllies` (the AutoBot room whose bots play on the red side, or null).
pub struct BattleRooms {
    pub room_red: Option<Rc<dyn BattleRoom>>,
    pub room_blue: Option<Rc<dyn BattleRoom>>,
    pub room_red_allies: Option<Rc<dyn BattleRoom>>,
}

/// C#: BattleGame.cs:21 `BattleGame(id, red, roomRed, blue, roomBlue, map, roomType, gameType, timeType)`:
/// `base(id, roomBlue.RoomId, red, blue, map, ...)`, then the rooms are set (after the PVPGame ctor, as in C#).
/// The ctor with `roomRedAllies` (BattleGame.cs:24) sets it after that one.
#[allow(clippy::too_many_arguments)]
pub fn new_battle_game(id: i32, red: &[Rc<dyn GamePlayer>], room_red: Rc<dyn BattleRoom>, room_red_allies: Option<Rc<dyn BattleRoom>>, blue: &[Rc<dyn GamePlayer>], room_blue: Rc<dyn BattleRoom>, map: Rc<Map>, room_type: ERoomType, game_type: EGameType, time_type: i32) -> Rc<BaseGame> {
    let game = BaseGame::new_pvp(id, room_blue.room_id(), red, blue, map, room_type, game_type, time_type);
    *game.battle.borrow_mut() = Some(BattleRooms { room_red: Some(room_red), room_blue: Some(room_blue), room_red_allies });
    game
}

impl BaseGame {
    /// C#: BattleGame.cs:17 `Blue`
    pub fn blue(&self) -> Option<Rc<dyn BattleRoom>> {
        self.battle.borrow().as_ref().and_then(|b| b.room_blue.clone())
    }

    /// C#: BattleGame.cs:19 `Red`
    pub fn red(&self) -> Option<Rc<dyn BattleRoom>> {
        self.battle.borrow().as_ref().and_then(|b| b.room_red.clone())
    }

    /// Virtual `SendToAll(GSPacketIn, IGamePlayer)`: BattleGame.cs:28 or BaseGame.cs:2980.
    pub fn send_to_all_except(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        let rooms = self.battle.borrow().as_ref().map(|b| (b.room_red.clone(), b.room_blue.clone(), b.room_red_allies.clone()));
        match rooms {
            Some((red, blue, allies)) => {
                if let Some(r) = red {
                    r.send_to_all(pkg, except);
                }
                if let Some(b) = blue {
                    b.send_to_all(pkg, except);
                }
                if let Some(a) = allies {
                    a.send_to_all(pkg, except);
                }
            }
            None => self.base_send_to_all_except(pkg, except),
        }
    }

    /// Virtual `SendToTeam(GSPacketIn, int, IGamePlayer)`: BattleGame.cs:40 or BaseGame.cs:3000.
    pub fn send_to_team_except(&self, pkg: &mut Packet, team: i32, except: Option<&Rc<dyn GamePlayer>>) {
        let rooms = self.battle.borrow().as_ref().map(|b| (b.room_red.clone(), b.room_blue.clone(), b.room_red_allies.clone()));
        match rooms {
            Some((red, blue, allies)) => {
                if team == 1 {
                    red.expect("null: m_roomRed").send_to_all(pkg, except);
                    if let Some(a) = allies {
                        a.send_to_all(pkg, except);
                    }
                } else {
                    blue.expect("null: m_roomBlue").send_to_all(pkg, except);
                }
            }
            None => self.base_send_to_team_except(pkg, team, except),
        }
    }

    /// Virtual `RemovePlayer(IGamePlayer, bool)`: BattleGame.cs:52, else PVPGame.cs:673; PVEGame.cs:1697 for a
    /// PVEGame.
    pub fn remove_player(&self, gp: &Rc<dyn GamePlayer>, is_kick: bool) -> Option<Rc<Player>> {
        if self.is_pve {
            return self.pve_remove_player(gp, is_kick);
        }
        let rooms = self.battle.borrow().as_ref().map(|b| (b.room_red.clone(), b.room_blue.clone(), b.room_red_allies.clone()));
        let player = self.pvp_remove_player(gp, is_kick);
        if let (Some((red, blue, allies)), Some(p)) = (rooms, player.as_ref()) {
            match p.team() {
                1 | 3 | 5 | 7 => {
                    if !red.expect("null: m_roomRed").remove_player(gp) {
                        if let Some(a) = allies {
                            a.remove_player(gp);
                        }
                    }
                }
                2 | 4 | 6 | 8 => {
                    blue.expect("null: m_roomBlue").remove_player(gp);
                }
                _ => {}
            }
        }
        player
    }
}
