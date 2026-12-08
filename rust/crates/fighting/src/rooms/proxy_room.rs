//! C#: Fighting.Server/Rooms/ProxyRoom.cs -- a Road room waiting for / playing a battle.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use game_logic::prelude::*;

use super::proxy_room_mgr;
use crate::server_client::ServerClient;

/// C#: ProxyRoom.cs:9
pub struct ProxyRoom {
    me: Weak<ProxyRoom>,
    /// C#: 13 `m_players`
    m_players: RefCell<Vec<Rc<dyn GamePlayer>>>,
    m_room_id: i32,
    m_orient_room_id: i32,
    m_client: Rc<ServerClient>,
    pub pick_up_npc: Cell<bool>,
    pub pick_up_npc_total: Cell<i32>,
    pub pick_up_count: Cell<i32>,
    pub self_id: Cell<i32>,
    pub start_with_npc: Cell<bool>,
    m_npc_id: Cell<i32>,
    m_is_auto_bot: bool,
    m_is_smart_bot: Cell<bool>,
    m_elite_game_type: Cell<i32>,
    m_zone_id: i32,
    pub is_playing: Cell<bool>,
    pub game_type: Cell<EGameType>,
    pub room_type: Cell<ERoomType>,
    pub is_cross_zone: Cell<bool>,
    pub guild_id: Cell<i32>,
    pub guild_name: RefCell<Option<String>>,
    pub avg_level: Cell<i32>,
    pub fight_power: Cell<i32>,
    m_game: RefCell<Option<Rc<BaseGame>>>,
    pub have_newbie: Cell<bool>,
    pub pick_up_rate: Cell<i32>,
    pub pick_up_rate_level: Cell<i32>,
    /// C#: 99 `PlayerCount` (non-viewers at creation; never decremented)
    pub player_count: Cell<i32>,
    /// C#: 102 `BotCount`
    pub bot_count: Cell<i32>,
    /// C#: ProxyRoom.AllyBotCount -- bots asked to play on this room's side (0 = none)
    pub ally_bot_count: Cell<i32>,
}

impl ProxyRoom {
    /// C#: ProxyRoom.cs:109
    #[allow(clippy::too_many_arguments)]
    pub fn new(room_id: i32, orient_room_id: i32, zone_id: i32, players: Vec<Rc<dyn GamePlayer>>, client: Rc<ServerClient>, npc_id: i32, pick_up_with_npc: bool, is_bot: bool, is_smart_bot: bool) -> Rc<ProxyRoom> {
        let mut player_count = 0;
        for p in players.iter() {
            if !p.is_viewer() {
                player_count += 1;
            }
        }
        let room = Rc::new_cyclic(|me| ProxyRoom {
            me: me.clone(),
            m_npc_id: Cell::new(npc_id),
            m_room_id: room_id,
            m_orient_room_id: orient_room_id,
            m_players: RefCell::new(players),
            player_count: Cell::new(player_count),
            m_client: client,
            pick_up_npc: Cell::new(pick_up_with_npc),
            m_is_auto_bot: is_bot,
            m_is_smart_bot: Cell::new(is_smart_bot),
            pick_up_count: Cell::new(0),
            have_newbie: Cell::new(false),
            pick_up_rate: Cell::new(5),
            pick_up_rate_level: Cell::new(1),
            pick_up_npc_total: Cell::new(0),
            m_zone_id: zone_id,
            self_id: Cell::new(0),
            start_with_npc: Cell::new(false),
            m_elite_game_type: Cell::new(0),
            is_playing: Cell::new(false),
            game_type: Cell::new(EGameType(0)),
            room_type: Cell::new(ERoomType(0)),
            is_cross_zone: Cell::new(false),
            guild_id: Cell::new(0),
            guild_name: RefCell::new(None),
            avg_level: Cell::new(0),
            fight_power: Cell::new(0),
            m_game: RefCell::new(None),
            bot_count: Cell::new(0),
            ally_bot_count: Cell::new(0),
        });
        // C#: `if (GameType == eGameType.EliteGameScore) GetEliteGameType();` -- GameType is still
        // its default (Free) inside the constructor, so this never runs.
        if room.game_type.get() == EGameType::EliteGameScore {
            room.get_elite_game_type();
        }
        room
    }

    fn me(&self) -> Rc<ProxyRoom> {
        self.me.upgrade().expect("ProxyRoom dropped")
    }

    /// C#: ProxyRoom.cs:139
    fn get_elite_game_type(&self) {
        if self.m_players.borrow()[0].player_character().grade.get() <= 40 {
            self.m_elite_game_type.set(1);
        } else {
            self.m_elite_game_type.set(2);
        }
    }

    pub fn room_id(&self) -> i32 {
        self.m_room_id
    }
    pub fn orient_room_id(&self) -> i32 {
        self.m_orient_room_id
    }
    pub fn client(&self) -> &Rc<ServerClient> {
        &self.m_client
    }
    pub fn npc_id(&self) -> i32 {
        self.m_npc_id.get()
    }
    pub fn set_npc_id(&self, v: i32) {
        self.m_npc_id.set(v)
    }
    pub fn is_auto_bot(&self) -> bool {
        self.m_is_auto_bot
    }
    pub fn is_bot_snape(&self) -> bool {
        self.m_is_smart_bot.get()
    }
    pub fn elite_game_type(&self) -> i32 {
        self.m_elite_game_type.get()
    }
    pub fn zone_id(&self) -> i32 {
        self.m_zone_id
    }
    /// C#: ProxyRoom.cs `WantedBotCount`: by default one bot per player of its side (players + ally bots), at most 4
    pub fn wanted_bot_count(&self) -> i32 {
        if self.bot_count.get() > 0 {
            self.bot_count.get()
        } else {
            (self.player_count.get() + self.ally_bot_count.get()).min(4)
        }
    }
    /// C#: ProxyRoom.cs `AllyNpcId`: NpcId of the AutoBot room asked for as this room's allies
    pub fn ally_npc_id(&self) -> i32 {
        -self.npc_id()
    }
    /// C#: ProxyRoom.cs:107 `Game`
    pub fn game(&self) -> Option<Rc<BaseGame>> {
        self.m_game.borrow().clone()
    }

    /// C#: ProxyRoom.cs:156
    pub fn send_to_all(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        self.m_client.send_to_room(self.m_orient_room_id, pkg, except);
    }

    /// C#: ProxyRoom.cs:161
    pub fn get_players(&self) -> Vec<Rc<dyn GamePlayer>> {
        self.m_players.borrow().clone()
    }

    /// C#: ProxyRoom.cs:171
    pub fn remove_player(&self, player: &Rc<dyn GamePlayer>) -> bool {
        let mut flag = false;
        {
            let mut players = self.m_players.borrow_mut();
            if let Some(i) = players.iter().position(|p| crate::same_player(p, player)) {
                players.remove(i);
                flag = true;
            }
        }
        if self.player_count.get() == 0 {
            proxy_room_mgr::remove_room(self.me());
        }
        flag
    }

    /// C#: ProxyRoom.cs:188
    pub fn start_game(&self, game: &Rc<BaseGame>) {
        self.is_playing.set(true);
        *self.m_game.borrow_mut() = Some(game.clone());
        let me = self.me();
        game.game_stopped.add(HandlerKey::of(&*me, "method_1"), move |g: &Rc<BaseGame>| me.method_1(g));
        self.m_client.send_start_game(self.m_orient_room_id, game);
    }

    /// C#: ProxyRoom.cs:196
    fn method_1(&self, _abstract_game_0: &Rc<BaseGame>) {
        let game = self.m_game.borrow().clone().expect("null: m_game");
        game.game_stopped.remove(HandlerKey::of(self, "method_1"));
        self.is_playing.set(false);
        self.m_client.send_stop_game(self.m_orient_room_id, game.id());
    }

    /// C#: ProxyRoom.cs:203
    pub fn dispose(&self) {
        self.m_client.remove_room(self.m_orient_room_id, Some(&self.me()));
    }
}

impl std::fmt::Display for ProxyRoom {
    /// C#: ProxyRoom.cs:208
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "RoomId:{} OriendId:{} PlayerCount:{},IsPlaying:{},GuildId:{},GuildName:{}",
            self.m_room_id,
            self.m_orient_room_id,
            self.m_players.borrow().len(),
            if self.is_playing.get() { "True" } else { "False" },
            self.guild_id.get(),
            self.guild_name.borrow().clone().unwrap_or_default()
        )
    }
}

/// BattleGame's view of its two rooms (game-logic's `BattleRoom`).
impl BattleRoom for ProxyRoom {
    fn room_id(&self) -> i32 {
        self.m_room_id
    }
    fn send_to_all(&self, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        ProxyRoom::send_to_all(self, pkg, except)
    }
    fn remove_player(&self, gp: &Rc<dyn GamePlayer>) -> bool {
        ProxyRoom::remove_player(self, gp)
    }
}
