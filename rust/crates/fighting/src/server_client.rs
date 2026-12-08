//! C#: Fighting.Server/ServerClient.cs -- one Road connection (FightServerConnector or the
//! RingStation connector): framing (Game.Base StreamProcessor), RSA login, the packet handlers and
//! every sender. The socket is abstracted as a [`Transport`]: the TCP layer ([`crate::net`]) and the
//! replay harness ([`crate::replay`]) provide one.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use ddt_core::packet::{Framer, Packet};
use game_logic::prelude::*;
use rsa::traits::PublicKeyParts;
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey};

use crate::game_objects::{ProxyPlayer, ProxyPlayerInfo};
use crate::games::game_mgr;
use crate::rooms::proxy_room::ProxyRoom;
use crate::rooms::proxy_room_mgr;

/// Where the bytes of `SendTCP` go (StreamProcessor.SendTCP: `WriteHeader()` then `[0, Length)`).
pub trait Transport {
    fn send(&self, bytes: Vec<u8>);
    /// BaseClient.Disconnect: close the socket.
    fn disconnect(&self);
    /// BaseClient.TcpEndpoint (for log lines).
    fn endpoint(&self) -> String;
}

/// `GSPacketIn` readers: PacketIn reads zeros past Length inside its 8 KB buffer and throws past
/// it; a throw is a panic, caught where C# catches (StreamProcessor: `HandlePacket(pak)`).
trait Rd {
    fn ri(&mut self) -> i32;
    fn rb(&mut self) -> bool;
    fn ru8(&mut self) -> u8;
    fn rs(&mut self) -> String;
    fn rd(&mut self) -> f64;
    fn rdt(&mut self) -> NaiveDateTime;
}
impl Rd for Packet {
    fn ri(&mut self) -> i32 {
        self.read_int().unwrap_or_else(|e| panic!("{e}"))
    }
    fn rb(&mut self) -> bool {
        self.read_bool().unwrap_or_else(|e| panic!("{e}"))
    }
    fn ru8(&mut self) -> u8 {
        self.read_byte().unwrap_or_else(|e| panic!("{e}"))
    }
    fn rs(&mut self) -> String {
        self.read_string().unwrap_or_else(|e| panic!("{e}"))
    }
    fn rd(&mut self) -> f64 {
        self.read_double().unwrap_or_else(|e| panic!("{e}"))
    }
    fn rdt(&mut self) -> NaiveDateTime {
        self.read_datetime().unwrap_or_else(|e| panic!("ArgumentOutOfRangeException: {e}"))
    }
}

/// `GSPacketIn.WritePacket(pkg)`: the nested packet's header (rewritten) and bytes.
fn write_packet(outer: &mut Packet, inner: &mut Packet) {
    let b = inner.to_bytes();
    outer.write(&b);
}

/// `GSPacketIn.ReadPacket()`: the rest of the packet parsed as a packet.
fn read_packet(pkg: &mut Packet) -> Packet {
    let rest = pkg.read_rest();
    Packet::parse(&rest).unwrap_or_else(|e| panic!("{e}"))
}

/// C#: ServerClient.cs:21 `class ServerClient : BaseClient`
pub struct ServerClient {
    me: Weak<ServerClient>,
    /// Connection index (harness: 0 = Road, 1 = RingStation; TCP: accept order).
    pub conn: i32,
    /// C#: 25 `rsacryptoServiceProvider_0`
    rsa: RefCell<Option<RsaPrivateKey>>,
    /// C#: 29 `m_rooms` (orient room id -> room)
    m_rooms: RefCell<NetDict<i32, Rc<ProxyRoom>>>,
    /// BaseClient.Strict (true until a login)
    strict: Cell<bool>,
    /// BaseClient.m_isConnected
    connected: Cell<bool>,
    /// StreamProcessor receive buffer
    framer: RefCell<Framer>,
    transport: Box<dyn Transport>,
}

impl ServerClient {
    /// C#: ServerClient.cs:718
    pub fn new(conn: i32, transport: Box<dyn Transport>) -> Rc<ServerClient> {
        Rc::new_cyclic(|me| ServerClient {
            me: me.clone(),
            conn,
            rsa: RefCell::new(None),
            m_rooms: RefCell::new(NetDict::new()),
            strict: Cell::new(true),
            connected: Cell::new(false),
            framer: RefCell::new(Framer::default()),
            transport,
        })
    }

    fn me(&self) -> Rc<ServerClient> {
        self.me.upgrade().expect("ServerClient dropped")
    }

    pub fn is_connected(&self) -> bool {
        self.connected.get()
    }

    pub fn room_count(&self) -> usize {
        self.m_rooms.borrow().len()
    }

    /// C#: ServerClient.cs:31 `OnConnect`: the RSA key is created by the caller (a fresh 1024-bit
    /// key in production, the trace's fixed key in the replay).
    pub fn on_connect(&self, key: RsaPrivateKey) {
        self.connected.set(true);
        let m = key.n().to_bytes_be();
        let e = key.e().to_bytes_be();
        *self.rsa.borrow_mut() = Some(key);
        self.send_rsa_key(&m, &e);
    }

    /// C#: ServerClient.cs:39 `OnDisconnect`
    pub fn on_disconnect(&self) {
        self.connected.set(false);
        *self.rsa.borrow_mut() = None;
    }

    /// BaseClient.Disconnect
    pub fn disconnect(&self) {
        if self.connected.get() {
            self.transport.disconnect();
            self.on_disconnect();
        }
    }

    /// BaseClient.OnRecv -> StreamProcessor.ReceiveBytes: frames the bytes and calls
    /// `OnRecvPacket` for each packet; an exception is logged and swallowed. A bad length drops
    /// the buffer and disconnects a strict client.
    pub fn receive(&self, data: &[u8]) {
        let res = self.framer.borrow_mut().push(data);
        match res {
            Ok(pkts) => {
                for p in pkts {
                    if game_logic::try_catch(|| self.on_recv_packet(p)).is_none() {
                        tracing::error!("HandlePacket(pak)");
                    }
                }
            }
            Err(_) => {
                if self.strict.get() {
                    tracing::error!("{} disconnected: bad packet length", self.transport.endpoint());
                    self.disconnect();
                }
            }
        }
    }

    /// C#: ServerClient.cs:45
    pub fn on_recv_packet(&self, mut pkg: Packet) {
        let code = pkg.code;
        match code {
            1 => self.handle_login(&mut pkg),
            2 => self.hanle_send_to_game(&mut pkg),
            3 => self.handle_sys_notice(&mut pkg),
            19 => self.handle_player_message(&mut pkg),
            36 => self.handle_player_using_prop(&mut pkg),
            64 => self.handle_game_room_create(&mut pkg),
            65 => self.handle_game_room_cancel(&mut pkg),
            77 => self.handle_consortia_ally(&mut pkg),
            83 => self.handle_player_exit(&mut pkg),
            _ => {
                // C# prints the eFightPackageType name (the number when the enum has none); stdout only
                crate::console::console_line(&format!("??????????ServerClient: {code}"));
            }
        }
    }

    /// C#: ServerClient.cs:86
    fn handle_player_exit(&self, pkg: &mut Packet) {
        let Some(game) = game_mgr::find_game(pkg.client_id) else { return };
        let player = game.find_player(pkg.param1);
        if let Some(player) = player {
            let mut pkg2 = Packet::with_client(83, player.player_detail().player_character().id.get());
            game.send_to_all(&mut pkg2);
            game.remove_player(&player.player_detail(), false);
            let red_id = game.red().expect("null: (game as BattleGame).Red").room_id();
            let room1 = proxy_room_mgr::get_room_unsafe(red_id);
            if let Some(room1) = room1 {
                if !room1.remove_player(&player.player_detail()) {
                    let blue_id = game.blue().expect("null: (game as BattleGame).Blue").room_id();
                    if let Some(r) = proxy_room_mgr::get_room_unsafe(blue_id) {
                        r.remove_player(&player.player_detail());
                    }
                }
            }
        }
    }

    /// C#: ServerClient.cs:107
    fn handle_player_using_prop(&self, pkg: &mut Packet) {
        let Some(game) = game_mgr::find_game(pkg.client_id) else { return };
        game.resume();
        if pkg.rb() {
            let player = game.find_player(pkg.param1);
            let template = ItemMgr::find_item_template(pkg.param2);
            if let (Some(player), Some(template)) = (player, template) {
                player.use_item(template);
            }
        }
    }

    /// C#: ServerClient.cs:126
    fn handle_sys_notice(&self, pkg: &mut Packet) {
        if let Some(game) = game_mgr::find_game(pkg.client_id) {
            let player = game.find_player(pkg.param1).expect("NullReferenceException: player");
            let detail = player.player_detail();
            let pc = detail.player_character();
            let mut pkg2 = Packet::new(3);
            pkg2.write_int(3);
            pkg2.write_string(&LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg6", &[&(pc.grade.get() * 12), &15]));
            detail.send_tcp(&mut pkg2);
            // pkg2.ClearContext(): the same packet object, emptied
            let mut pkg2 = Packet::new(3);
            pkg2.write_int(3);
            let nick = pc.nick_name.borrow().clone();
            pkg2.write_string(&LanguageMgr::get_translation("AbstractPacketLib.SendGamePlayerLeave.Msg7", &[&nick, &(pc.grade.get() * 12), &15]));
            game.send_to_all_except(&mut pkg2, Some(&detail));
        }
    }

    /// C#: ServerClient.cs:143
    fn handle_player_message(&self, pkg: &mut Packet) {
        let Some(game) = game_mgr::find_game(pkg.client_id) else { return };
        let player = game.find_player(pkg.ri());
        let team = pkg.rb();
        let msg = pkg.rs();
        if let Some(player) = player {
            let detail = player.player_detail();
            let mut pkg2 = Packet::new(19);
            pkg2.client_id = detail.player_character().id.get();
            pkg2.write_int(detail.zone_id());
            pkg2.write_byte(5);
            pkg2.write_bool(team);
            pkg2.write_string(&detail.player_character().nick_name.borrow());
            pkg2.write_string(&msg);
            if team {
                // C# quirk: sends the incoming Road packet, not pkg2 (ServerClient.cs:164)
                game.send_to_team_except(pkg, player.team(), None);
            } else {
                game.send_to_all(&mut pkg2);
            }
        }
    }

    /// C#: ServerClient.cs:173
    fn handle_consortia_ally(&self, pkg: &mut Packet) {
        if let Some(game) = game_mgr::find_game(pkg.client_id) {
            game.consortia_ally.set(pkg.ri());
            game.riches_rate.set(pkg.ri());
        }
    }

    /// C#: ServerClient.cs:183
    fn handle_login(&self, pkg: &mut Packet) {
        let data = pkg.read_rest();
        let plain = {
            let rsa = self.rsa.borrow();
            let key = rsa.as_ref().expect("NullReferenceException: rsacryptoServiceProvider_0");
            key.decrypt(Pkcs1v15Encrypt, &data).unwrap_or_else(|e| panic!("CryptographicException: {e}"))
        };
        let text = String::from_utf8_lossy(&plain).into_owned();
        let str_array: Vec<&str> = text.split(',').collect();
        if str_array.len() == 2 {
            *self.rsa.borrow_mut() = None;
            // int.Parse(strArray[0]) (value discarded; a FormatException leaves Strict on)
            net_int_parse(str_array[0]);
            self.strict.set(false);
        } else {
            tracing::error!("Error Login Packet from {}", self.transport.endpoint());
            self.disconnect();
        }
    }

    /// C#: ServerClient.cs:199
    fn handle_game_room_create(&self, pkg: &mut Packet) {
        let num1 = pkg.ri();
        let num18 = pkg.ri();
        let num19 = pkg.ri();
        let num20 = pkg.ri();
        let npc_id = pkg.ri();
        let pick_up_with_npc = pkg.rb();
        let is_bot = pkg.rb();
        let flag = pkg.rb();
        let bot_count = pkg.ri();
        let length = pkg.ri();
        let mut num21 = 0i32;
        let mut num22 = 0i32;
        let mut zone_id = 0i32;
        let mut num2 = 0i32;
        let mut max_level = 0i32;
        if length < 0 {
            panic!("OverflowException: new IGamePlayer[{length}]");
        }
        let mut players: Vec<Rc<dyn GamePlayer>> = Vec::with_capacity(length as usize);
        for _index1 in 0..length {
            let character = PlayerInfo::default();
            let mut proxy_player = ProxyPlayerInfo::new();
            character.id.set(pkg.ri());
            *character.user_name.borrow_mut() = pkg.rs();
            let is_viewer = pkg.rb();
            proxy_player.zone_id = pkg.ri();
            zone_id = proxy_player.zone_id;
            proxy_player.zone_name = pkg.rs();
            let num3 = pkg.ri();
            *character.nick_name.borrow_mut() = pkg.rs();
            character.sex.set(pkg.rb());
            character.hide.set(pkg.ri());
            *character.style.borrow_mut() = pkg.rs();
            *character.colors.borrow_mut() = pkg.rs();
            *character.skin.borrow_mut() = pkg.rs();
            character.offer.set(pkg.ri());
            character.gp.set(pkg.ri());
            character.grade.set(pkg.ri());
            character.repute.set(pkg.ri());
            character.consortia_id.set(pkg.ri());
            *character.consortia_name.borrow_mut() = pkg.rs();
            character.consortia_level.set(pkg.ri());
            character.consortia_repute.set(pkg.ri());
            character.is_show_consortia.set(pkg.rb());
            character.badge_id.set(pkg.ri());
            *character.honor.borrow_mut() = pkg.rs();
            character.achievement_point.set(pkg.ri());
            let _weakless_guild_progress_str = pkg.rs(); // PlayerInfo.WeaklessGuildProgressStr (not used by the battle)
            let _money_plus = pkg.ri(); // PlayerInfo.MoneyPlus (not used by the battle)
            character.fight_power.set(pkg.ri());
            character.nimbus.set(pkg.ri());
            character.apprenticeship_state.set(pkg.ri());
            character.master_id.set(pkg.ri());
            *character.master_or_apprentices.borrow_mut() = pkg.rs();
            character.win.set(pkg.ri());
            character.total.set(pkg.ri());
            character.is_auto_bot.set(is_bot);
            num2 = num2.wrapping_add(character.fight_power.get());
            character.attack.set(pkg.ri());
            character.defence.set(pkg.ri());
            character.agility.set(pkg.ri());
            character.luck.set(pkg.ri());
            character.hp.set(pkg.ri());
            proxy_player.base_attack = pkg.rd();
            proxy_player.base_defence = pkg.rd();
            proxy_player.base_agility = pkg.rd();
            proxy_player.base_blood = pkg.rd();
            proxy_player.template_id = pkg.ri();
            proxy_player.weapon_strength_level = pkg.ri();
            let num5 = pkg.ri();
            if num5 != 0 {
                proxy_player.gold_template_id = num5;
                proxy_player.gold_begin_time = pkg.rdt();
                proxy_player.gold_valid_date = pkg.ri();
            }
            proxy_player.can_user_prop = pkg.rb();
            proxy_player.second_weapon = pkg.ri();
            proxy_player.strength_level = pkg.ri();
            proxy_player.healstone = pkg.ri();
            proxy_player.healstone_count = pkg.ri();
            let num4 = pkg.rd();
            let num7 = pkg.rd();
            let num8 = pkg.rd();
            let num9 = pkg.rd();
            let num10 = pkg.rd();
            pkg.ri();
            let mut buffers: Vec<Rc<BufferInfo>> = Vec::new();
            let num11 = pkg.ri();
            for _ in 0..num11 {
                let buffer_info = BufferInfo::default();
                buffer_info.type_.set(pkg.ri());
                buffer_info.is_exist.set(pkg.rb());
                buffer_info.begin_date.set(pkg.rdt());
                buffer_info.valid_date.set(pkg.ri());
                buffer_info.value.set(pkg.ri());
                buffers.push(Rc::new(buffer_info));
            }
            let mut equip_effect: Vec<i32> = Vec::new();
            let num13 = pkg.ri();
            for _ in 0..num13 {
                equip_effect.push(pkg.ri());
            }
            let mut fight_buffer: Vec<Rc<BufferInfo>> = Vec::new();
            let num16 = pkg.ri();
            for _ in 0..num16 {
                let num12 = pkg.ri();
                let num17 = pkg.ri();
                let b = BufferInfo::default();
                b.type_.set(num12);
                b.value.set(num17);
                fight_buffer.push(Rc::new(b));
            }
            let match_info = UserMatchInfo::default();
            character.type_vip.set(pkg.ru8());
            character.vip_level.set(pkg.ri());
            let _vip_expire_day = pkg.rdt(); // PlayerInfo.VIPExpireDay (not used by the battle)
            match_info.daily_league_first.set(pkg.rb());
            match_info.daily_league_last_score.set(pkg.ri());
            let num6 = if pkg.rb() { 1 } else { 0 };
            let mut pet: Option<Rc<UsersPetInfo>> = None;
            if num6 != 0 {
                let p = UsersPetInfo::default();
                p.place.set(pkg.ri());
                p.template_id.set(pkg.ri());
                p.id.set(pkg.ri());
                *p.name.borrow_mut() = pkg.rs();
                p.user_id.set(pkg.ri());
                p.level.set(pkg.ri());
                let _skill = pkg.rs(); // UsersPetInfo.Skill (not ported)
                *p.skill_equip.borrow_mut() = pkg.rs();
                pet = Some(Rc::new(p));
            }
            let mut card_buff: Vec<i32> = Vec::new();
            let count_card = pkg.ri();
            for _ in 0..count_card {
                card_buff.push(pkg.ri());
            }
            let character = Rc::new(character);
            let p = ProxyPlayer::new(self.me(), character.clone(), pet, buffers, equip_effect, fight_buffer, &proxy_player, Rc::new(match_info));
            // object initializer, in C# order
            p.set_current_enemy_id(num3);
            p.set_gp_apprentice_online(num8);
            p.set_gp_add_plus(num4);
            p.set_offer_add_plus(num7);
            p.set_gp_apprentice_team(num9);
            p.set_gp_spouse_team(num10);
            *p.card_buff.borrow_mut() = card_buff;
            p.set_is_viewer(is_viewer);
            players.push(Rc::new(p));
            if character.grade.get() > max_level {
                max_level = character.grade.get();
                num22 = character.id.get();
            }
            num21 = num21.wrapping_add(character.grade.get());
        }
        let room = ProxyRoom::new(proxy_room_mgr::next_room_id(), num1, zone_id, players, self.me(), npc_id, pick_up_with_npc, is_bot, false);
        room.guild_id.set(num20);
        room.self_id.set(num22);
        room.avg_level.set(num21);
        room.start_with_npc.set(pick_up_with_npc);
        // Game.Server packs the enemy bots in the low byte and the ally bots (on the room's side) in the next one
        room.bot_count.set(bot_count & 0xFF);
        room.ally_bot_count.set(((bot_count >> 8) & 0xFF).min(0i32.max(4 - room.player_count.get())));
        room.room_type.set(ERoomType(num18));
        room.game_type.set(EGameType(num19));
        room.is_cross_zone.set(flag);
        room.fight_power.set(num2);
        let mut room = Some(room);
        {
            let mut rooms = self.m_rooms.borrow_mut();
            if !rooms.contains_key(&num1) {
                rooms.insert(num1, room.clone().unwrap());
            } else {
                room = None;
            }
        }
        if let Some(room) = room {
            proxy_room_mgr::add_room(room);
            return;
        }
        self.remove_room(num1, None);
        tracing::error!("Room already exists:{num1}.");
    }

    /// C#: ServerClient.cs:395
    fn handle_game_room_cancel(&self, pkg: &mut Packet) {
        let room = self.m_rooms.borrow().get(&pkg.param1).cloned();
        if let Some(room) = room {
            proxy_room_mgr::remove_room(room);
        }
    }

    /// C#: ServerClient.cs:411
    fn hanle_send_to_game(&self, pkg: &mut Packet) {
        if let Some(game) = game_mgr::find_game(pkg.client_id) {
            let mut pkg2 = read_packet(pkg);
            game.process_data(&mut pkg2);
        }
    }

    /// BaseClient.SendTCP -> StreamProcessor.SendTCP
    pub fn send_tcp(&self, pkg: &mut Packet) {
        let bytes = pkg.to_bytes();
        self.transport.send(bytes);
    }

    /// C#: ServerClient.cs:421
    pub fn send_rsa_key(&self, m: &[u8], e: &[u8]) {
        let mut pkg = Packet::new(0);
        pkg.write(m);
        pkg.write(e);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:429
    pub fn send_packet_to_player(&self, player_id: i32, pkg: &mut Packet) {
        let mut p = Packet::with_client(32, player_id);
        write_packet(&mut p, pkg);
        self.send_tcp(&mut p);
    }

    /// C#: ServerClient.cs:436
    pub fn send_remove_room(&self, room_id: i32) {
        let mut pkg = Packet::with_client(65, room_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:442
    pub fn send_to_room(&self, room_id: i32, pkg: &mut Packet, except: Option<&Rc<dyn GamePlayer>>) {
        let mut p = Packet::with_client(67, room_id);
        if let Some(e) = except {
            p.param1 = e.player_character().id.get();
            p.param2 = e.game_player_id();
        } else {
            p.param1 = 0;
            p.param2 = 0;
        }
        write_packet(&mut p, pkg);
        self.send_tcp(&mut p);
    }

    /// C#: ServerClient.cs:459
    pub fn send_start_game(&self, room_id: i32, game: &BaseGame) {
        let mut pkg = Packet::new(66);
        pkg.param1 = room_id;
        pkg.param2 = game.id();
        pkg.write_int(game.room_type().0);
        pkg.write_int(game.game_type().0);
        pkg.write_int(game.time_type());
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:470
    pub fn send_stop_game(&self, room_id: i32, game_id: i32) {
        let mut pkg = Packet::new(68);
        pkg.param1 = room_id;
        pkg.param2 = game_id;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:478
    pub fn send_game_player_id(&self, player: &dyn GamePlayer) {
        let mut pkg = Packet::new(33);
        pkg.param1 = player.player_character().id.get();
        pkg.param2 = player.game_player_id();
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:486
    pub fn send_add_rob_riches(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(52, player_id);
        pkg.param1 = value;
        pkg.write_int(value);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:494
    pub fn send_player_add_offer(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(51, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:501
    pub fn send_disconnect_player(&self, player_id: i32) {
        let mut pkg = Packet::with_client(34, player_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:507
    #[allow(clippy::too_many_arguments)]
    pub fn send_player_on_game_over(&self, player_id: i32, game_id: i32, is_win: bool, gain_xp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32) {
        let mut pkg = Packet::with_client(35, player_id);
        pkg.param1 = game_id;
        pkg.write_bool(is_win);
        pkg.write_int(gain_xp);
        pkg.write_bool(is_span_area);
        pkg.write_bool(is_couple);
        pkg.write_int(blood);
        pkg.write_int(player_count);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:522
    pub fn send_player_use_prop_in_game(&self, player_id: i32, bag: i32, place: i32, template_id: i32, is_living: bool) {
        let mut pkg = Packet::with_client(36, player_id);
        pkg.param1 = bag;
        pkg.param2 = place;
        pkg.write_int(template_id);
        pkg.write_bool(is_living);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:532
    pub fn send_add_elite_game_score(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(204, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:540
    pub fn send_remove_elite_game_score(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(205, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:548
    pub fn send_elite_game_win_update(&self, player_id: i32) {
        let mut pkg = Packet::with_client(206, player_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:553
    pub fn send_player_add_gold(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(38, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:560
    pub fn send_player_add_money(&self, player_id: i32, value: i32, is_all: bool) {
        let mut pkg = Packet::with_client(74, player_id);
        pkg.param1 = value;
        pkg.param2 = if is_all { 1 } else { 0 };
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:568
    pub fn send_player_add_gift_token(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(75, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:575
    pub fn send_player_add_gp(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(39, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:582
    pub fn send_player_remove_gp(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(49, player_id);
        pkg.param1 = value;
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:589
    pub fn send_update_rest_count(&self, player_id: i32) {
        let mut pkg = Packet::with_client(86, player_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:595 (the `id` argument is not sent)
    pub fn send_player_on_killing_living(&self, player_id: i32, type_: i32, is_living: bool, demage: i32) {
        let mut pkg = Packet::with_client(40, player_id);
        pkg.write_int(type_);
        pkg.write_bool(is_living);
        pkg.write_int(demage);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:604
    pub fn send_player_on_mission_over(&self, player_id: i32, is_win: bool, mission_id: i32, turn_num: i32) {
        let mut pkg = Packet::with_client(41, player_id);
        pkg.write_bool(is_win);
        pkg.write_int(mission_id);
        pkg.write_int(turn_num);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:613: `players[i]` indexes the dictionary by key 0..Count-1; a missing
    /// key throws KeyNotFoundException, caught: logged and nothing is sent.
    #[allow(clippy::too_many_arguments)]
    pub fn send_player_consortia_fight(&self, player_id: i32, consortia_win: i32, consortia_lose: i32, players: &NetDict<i32, Rc<Player>>, room_type: ERoomType, game_class: EGameType, total_kill_health: i32) {
        let r = game_logic::try_catch(|| {
            let mut pkg = Packet::with_client(42, player_id);
            pkg.write_int(consortia_win);
            pkg.write_int(consortia_lose);
            pkg.write_int(players.len() as i32);
            for i in 0..players.len() as i32 {
                let p = players.get(&i).unwrap_or_else(|| panic!("KeyNotFoundException: {i}"));
                pkg.write_int(p.player_detail().player_character().id.get());
            }
            pkg.write_byte(room_type.0 as u8);
            pkg.write_byte(game_class.0 as u8);
            pkg.write_int(total_kill_health);
            self.send_tcp(&mut pkg);
        });
        if r.is_none() {
            tracing::error!("SendPlayerConsortiaFight players.Count {}", players.len());
        }
    }

    /// C#: ServerClient.cs:636
    pub fn send_player_send_consortia_fight(&self, player_id: i32, consortia_id: i32, riches: i32, msg: &str) {
        let mut pkg = Packet::with_client(43, player_id);
        pkg.write_int(consortia_id);
        pkg.write_int(riches);
        pkg.write_string(msg);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:645
    pub fn send_player_remove_gold(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(44, player_id);
        pkg.write_int(value);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:652
    pub fn send_player_remove_money(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(45, player_id);
        pkg.write_int(value);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:659
    pub fn send_player_remove_offer(&self, player_id: i32, value: i32) {
        let mut pkg = Packet::with_client(50, player_id);
        pkg.write_int(value);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:666
    pub fn send_player_add_template(&self, player_id: i32, clone_item: Option<&Rc<ItemInfo>>, bag_type: EBageType, count: i32) {
        if let Some(clone_item) = clone_item {
            let mut pkg = Packet::with_client(48, player_id);
            pkg.write_int(clone_item.template_id());
            pkg.write_byte(bag_type.0 as u8);
            pkg.write_int(count);
            pkg.write_int(clone_item.valid_date.get());
            pkg.write_bool(clone_item.is_binds.get());
            pkg.write_bool(false); // ItemInfo.IsUsed: not ported; false for every item the battle creates
            pkg.write_int(clone_item.strengthen_level.get());
            pkg.write_int(clone_item.attack_compose.get());
            pkg.write_int(clone_item.defend_compose.get());
            pkg.write_int(clone_item.agility_compose.get());
            pkg.write_int(clone_item.luck_compose.get());
            let is_gold = clone_item.is_gold();
            pkg.write_bool(is_gold);
            if clone_item.is_gold() {
                pkg.write_datetime(&clone_item.gold_begin_time.get());
                pkg.write_int(clone_item.gold_valid_date.get());
            }
            self.send_tcp(&mut pkg);
        }
    }

    /// C#: ServerClient.cs:692
    pub fn send_consortia_ally(&self, consortia1: i32, consortia2: i32, game_id: i32) {
        let mut pkg = Packet::new(77);
        pkg.write_int(consortia1);
        pkg.write_int(consortia2);
        pkg.write_int(game_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:701
    pub fn send_begin_fight_npc(&self, player_id: i32, room_type: i32, game_type: i32, orient_room_id: i32, count_player: i32) {
        let mut pkg = Packet::new(88);
        pkg.param1 = player_id;
        pkg.write_int(room_type);
        pkg.write_int(game_type);
        pkg.write_int(orient_room_id);
        pkg.write_int(count_player);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:712
    pub fn send_player_remove_healstone(&self, player_id: i32) {
        let mut pkg = Packet::with_client(73, player_id);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:729
    pub fn remove_room(&self, orient_id: i32, room: Option<&Rc<ProxyRoom>>) {
        let mut flag = false;
        {
            let mut rooms = self.m_rooms.borrow_mut();
            let same = match (rooms.get(&orient_id), room) {
                (Some(r), Some(room)) => Rc::ptr_eq(r, room),
                _ => false,
            };
            if same {
                flag = rooms.remove(&orient_id).is_some();
            }
        }
        if flag {
            self.send_remove_room(orient_id);
        }
    }

    /// C#: ServerClient.cs:745
    pub fn send_update_public_player(&self, player_id: i32, temp_style: &str) {
        let mut pkg = Packet::with_client(301, player_id);
        pkg.write_string(temp_style);
        self.send_tcp(&mut pkg);
    }

    /// C#: ServerClient.cs:752
    pub fn send_player_add_prestige(&self, player_id: i32, is_win: bool, room_type: ERoomType) {
        let mut pkg = Packet::with_client(85, player_id);
        pkg.param1 = room_type.0;
        pkg.write_bool(is_win);
        self.send_tcp(&mut pkg);
    }
}

impl std::fmt::Display for ServerClient {
    /// C#: ServerClient.cs:724 (the `{0}` is a literal 0 inside an interpolated string)
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Server Client: 0 IsConnected:{}  RoomCount:{}", if self.connected.get() { "True" } else { "False" }, self.m_rooms.borrow().len())
    }
}

/// .NET `int.Parse(s)`: throws FormatException / OverflowException.
pub fn net_int_parse(s: &str) -> i32 {
    s.trim().parse::<i32>().unwrap_or_else(|_| panic!("FormatException: int.Parse({s:?})"))
}
