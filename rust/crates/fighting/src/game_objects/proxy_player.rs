//! C#: Fighting.Server/GameObjects/ProxyPlayer.cs -- the `IGamePlayer` of a Road player: every
//! reward/penalty call becomes a packet to Road on the connection the room came from.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use game_logic::prelude::*;

use super::ProxyPlayerInfo;
use crate::server_client::ServerClient;

/// C#: ProxyPlayer.cs:11. The second constructor (ProxyPlayer.cs:242) and its fields are unused.
pub struct ProxyPlayer {
    /// C#: 13 `Buffers`
    pub buffers: Vec<Rc<BufferInfo>>,
    /// C#: 15 `GPRate`
    gp_rate: f64,
    /// C#: 17 `m_antiAddictionRate`
    pub m_anti_addiction_rate: Cell<f64>,
    #[allow(dead_code)]
    m_base_aglilty: f64,
    m_base_attack: f64,
    m_base_blood: f64,
    m_base_defence: f64,
    m_can_use_prop: Cell<bool>,
    m_can_x2_exp: Cell<bool>,
    m_can_x3_exp: Cell<bool>,
    m_client: Rc<ServerClient>,
    m_current_weapon: Option<Rc<ItemInfo>>,
    m_character: Rc<PlayerInfo>,
    m_equip_effect: Vec<i32>,
    m_fight_buffs: Vec<Rc<BufferInfo>>,
    m_game_player_id: Cell<i32>,
    m_healstone: Option<Rc<ItemInfo>>,
    m_match_info: Rc<UserMatchInfo>,
    m_pet: Option<Rc<UsersPetInfo>>,
    m_second_weapon: Option<Rc<ItemInfo>>,
    m_serverid: Cell<i32>,
    m_zone_id: i32,
    m_zone_name: String,
    /// C#: 59 `OfferRate`
    #[allow(dead_code)]
    offer_rate: f64,
    current_enemy_id: Cell<i32>,
    /// C#: 89 `int_1` (GameId)
    int_1: Cell<i32>,
    /// C#: 91 `CardBuff`
    pub card_buff: RefCell<Vec<i32>>,
    process_labyrinth_award: RefCell<String>,
    gp_add_plus: Cell<f64>,
    offer_add_plus: Cell<f64>,
    gp_apprentice_online: Cell<f64>,
    gp_apprentice_team: Cell<f64>,
    gp_spouse_team: Cell<f64>,
    is_account_limit: Cell<bool>,
    is_viewer: Cell<bool>,
    /// PlayerInfo.RichesRob (not in game-logic's PlayerInfo; only printed by AddRobRiches, never
    /// set by Fighting, so 0)
    riches_rob: i32,
}

impl ProxyPlayer {
    /// C#: ProxyPlayer.cs:218
    #[allow(clippy::too_many_arguments)]
    pub fn new(client: Rc<ServerClient>, character: Rc<PlayerInfo>, pet: Option<Rc<UsersPetInfo>>, buffers: Vec<Rc<BufferInfo>>, equip_effect: Vec<i32>, fight_buffer: Vec<Rc<BufferInfo>>, proxy_player: &ProxyPlayerInfo, match_info: Rc<UserMatchInfo>) -> ProxyPlayer {
        let m_serverid = proxy_player.server_id;
        let m_current_weapon = proxy_player.get_item_template_info();
        let m_second_weapon = proxy_player.get_item_info();
        let m_healstone = proxy_player.get_healstone();
        ProxyPlayer {
            m_client: client,
            m_character: character,
            m_serverid: Cell::new(m_serverid),
            m_base_attack: proxy_player.base_attack,
            m_base_defence: proxy_player.base_defence,
            m_base_aglilty: proxy_player.base_agility,
            m_base_blood: proxy_player.base_blood,
            m_current_weapon,
            m_second_weapon,
            m_healstone,
            m_equip_effect: equip_effect,
            m_fight_buffs: fight_buffer,
            m_match_info: match_info,
            offer_rate: proxy_player.offer_add_plus,
            gp_rate: proxy_player.gp_add_plus,
            buffers,
            m_zone_id: proxy_player.zone_id,
            m_zone_name: proxy_player.zone_name.clone(),
            m_pet: pet,
            m_anti_addiction_rate: Cell::new(proxy_player.anti_addiction_rate),
            m_can_use_prop: Cell::new(false),
            m_can_x2_exp: Cell::new(false),
            m_can_x3_exp: Cell::new(false),
            m_game_player_id: Cell::new(0),
            current_enemy_id: Cell::new(0),
            int_1: Cell::new(0),
            card_buff: RefCell::new(Vec::new()),
            process_labyrinth_award: RefCell::new(String::new()),
            gp_add_plus: Cell::new(0.0),
            offer_add_plus: Cell::new(0.0),
            gp_apprentice_online: Cell::new(0.0),
            gp_apprentice_team: Cell::new(0.0),
            gp_spouse_team: Cell::new(0.0),
            is_account_limit: Cell::new(false),
            is_viewer: Cell::new(false),
            riches_rob: 0,
        }
    }

    pub fn client(&self) -> &Rc<ServerClient> {
        &self.m_client
    }

    fn id(&self) -> i32 {
        self.m_character.id.get()
    }
}

impl GamePlayer for ProxyPlayer {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_viewer(&self) -> bool {
        self.is_viewer.get()
    }
    fn set_is_viewer(&self, value: bool) {
        self.is_viewer.set(value)
    }
    /// C#: ProxyPlayer.cs:120
    fn all_world_dame_boss(&self) -> i64 {
        0
    }
    fn can_use_prop(&self) -> bool {
        self.m_can_use_prop.get()
    }
    fn set_can_use_prop(&self, value: bool) {
        self.m_can_use_prop.set(value)
    }
    fn can_x2_exp(&self) -> bool {
        self.m_can_x2_exp.get()
    }
    fn set_can_x2_exp(&self, value: bool) {
        self.m_can_x2_exp.set(value)
    }
    fn can_x3_exp(&self) -> bool {
        self.m_can_x3_exp.get()
    }
    fn set_can_x3_exp(&self, value: bool) {
        self.m_can_x3_exp.set(value)
    }
    fn equip_effect(&self) -> Vec<i32> {
        self.m_equip_effect.clone()
    }
    fn fight_buffs(&self) -> Vec<Rc<BufferInfo>> {
        self.m_fight_buffs.clone()
    }
    fn card_buff(&self) -> Vec<i32> {
        self.card_buff.borrow().clone()
    }
    fn game_player_id(&self) -> i32 {
        self.m_game_player_id.get()
    }
    /// C#: ProxyPlayer.cs:168 (the setter sends 33)
    fn set_game_player_id(&self, value: i32) {
        self.m_game_player_id.set(value);
        self.m_client.send_game_player_id(self);
    }
    fn healstone(&self) -> Option<Rc<ItemInfo>> {
        self.m_healstone.clone()
    }
    fn main_weapon(&self) -> Option<Rc<ItemInfo>> {
        self.m_current_weapon.clone()
    }
    fn match_info(&self) -> Option<Rc<UserMatchInfo>> {
        Some(self.m_match_info.clone())
    }
    fn pet(&self) -> Option<Rc<UsersPetInfo>> {
        self.m_pet.clone()
    }
    fn player_character(&self) -> Rc<PlayerInfo> {
        self.m_character.clone()
    }
    fn process_labyrinth_award(&self) -> String {
        self.process_labyrinth_award.borrow().clone()
    }
    fn set_process_labyrinth_award(&self, value: &str) {
        *self.process_labyrinth_award.borrow_mut() = value.to_string();
    }
    fn second_weapon(&self) -> Option<Rc<ItemInfo>> {
        self.m_second_weapon.clone()
    }
    fn server_id(&self) -> i32 {
        self.m_serverid.get()
    }
    fn set_server_id(&self, value: i32) {
        self.m_serverid.set(value)
    }
    fn worldboss_bood(&self) -> i64 {
        0
    }
    fn zone_id(&self) -> i32 {
        self.m_zone_id
    }
    fn zone_name(&self) -> String {
        self.m_zone_name.clone()
    }
    fn gp_add_plus(&self) -> f64 {
        self.gp_add_plus.get()
    }
    fn set_gp_add_plus(&self, value: f64) {
        self.gp_add_plus.set(value)
    }
    fn offer_add_plus(&self) -> f64 {
        self.offer_add_plus.get()
    }
    fn set_offer_add_plus(&self, value: f64) {
        self.offer_add_plus.set(value)
    }
    fn gp_apprentice_online(&self) -> f64 {
        self.gp_apprentice_online.get()
    }
    fn set_gp_apprentice_online(&self, value: f64) {
        self.gp_apprentice_online.set(value)
    }
    fn gp_apprentice_team(&self) -> f64 {
        self.gp_apprentice_team.get()
    }
    fn set_gp_apprentice_team(&self, value: f64) {
        self.gp_apprentice_team.set(value)
    }
    fn gp_spouse_team(&self) -> f64 {
        self.gp_spouse_team.get()
    }
    fn set_gp_spouse_team(&self, value: f64) {
        self.gp_spouse_team.set(value)
    }
    fn is_account_limit(&self) -> bool {
        self.is_account_limit.get()
    }
    fn set_is_account_limit(&self, value: bool) {
        self.is_account_limit.set(value)
    }
    fn current_enemy_id(&self) -> i32 {
        self.current_enemy_id.get()
    }
    fn set_current_enemy_id(&self, value: i32) {
        self.current_enemy_id.set(value)
    }
    fn game_id(&self) -> i32 {
        self.int_1.get()
    }
    /// C#: ProxyPlayer.cs:113 (the setter sends 33)
    fn set_game_id(&self, value: i32) {
        self.int_1.set(value);
        self.m_client.send_game_player_id(self);
    }
    /// C#: ProxyPlayer.cs:269
    fn add_gold(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_player_add_gold(self.id(), value);
        }
        value
    }
    /// C#: ProxyPlayer.cs:278 (GPRate is never set: returns 0)
    fn add_gp(&self, gp: i32) -> i32 {
        if gp > 0 {
            self.m_client.send_player_add_gp(self.id(), gp);
        }
        game_logic::cast::to_i32(self.gp_rate * gp as f64)
    }
    /// C#: ProxyPlayer.cs:287
    fn add_gift_token(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_player_add_gift_token(self.id(), value);
        }
        value
    }
    /// C#: ProxyPlayer.cs:315
    fn add_money(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_player_add_money(self.id(), value, true);
        }
        value
    }
    /// C#: ProxyPlayer.cs:324
    fn add_money_igrone_all(&self, value: i32, igrone_all: bool) -> i32 {
        if value > 0 {
            self.m_client.send_player_add_money(self.id(), value, igrone_all);
        }
        value
    }
    /// C#: ProxyPlayer.cs:356
    fn add_offer(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_player_add_offer(self.id(), value);
            return value;
        }
        self.remove_offer(value.wrapping_abs_net());
        value
    }
    /// C#: ProxyPlayer.cs:264
    fn add_riches_offer(&self, value: i32) -> i32 {
        value
    }
    /// C#: ProxyPlayer.cs:529
    fn add_rob_riches(&self, value: i32) -> i32 {
        let mut value = value;
        if value > 0 {
            value = game_logic::cast::to_i32(value as f64);
            if value > 100000 {
                crate::console::console_line(&format!(
                    "ProxyPlayer ====== player.nickname : {}, player.RichesRob : {}, add rob riches: {}",
                    self.m_character.nick_name.borrow(),
                    self.riches_rob,
                    value
                ));
            }
            self.m_client.send_add_rob_riches(self.id(), value);
            return value;
        }
        0
    }
    /// C#: ProxyPlayer.cs:375
    fn add_template(&self, clone_item: &Rc<ItemInfo>, bag_type: EBageType, count: i32, _game_view: EGameView) -> bool {
        self.m_client.send_player_add_template(self.id(), Some(clone_item), bag_type, count);
        true
    }
    fn clear_fight_bag(&self) -> bool {
        true
    }
    fn clear_fight_buff_one_match(&self) {}
    fn clear_temp_bag(&self) -> bool {
        true
    }
    /// C#: ProxyPlayer.cs:395
    fn consortia_fight(&self, consortia_win: i32, consortia_lose: i32, players: &NetDict<i32, Rc<Player>>, room_type: ERoomType, game_class: EGameType, total_kill_health: i32, _count: i32) -> i32 {
        self.m_client.send_player_consortia_fight(self.id(), consortia_win, consortia_lose, players, room_type, game_class, total_kill_health);
        0
    }
    /// C#: ProxyPlayer.cs:401
    fn disconnect(&self) {
        self.m_client.send_disconnect_player(self.id());
    }
    /// C#: ProxyPlayer.cs:476
    fn update_rest_count(&self) {
        self.m_client.send_update_rest_count(self.id());
    }
    fn get_base_attack(&self) -> f64 {
        self.m_base_attack
    }
    fn get_base_blood(&self) -> f64 {
        self.m_base_blood
    }
    fn get_base_defence(&self) -> f64 {
        self.m_base_defence
    }
    fn log_add_money(&self, _master_type: AddMoneyType, _son_type: AddMoneyType, _user_id: i32, _moneys: i32, _spare_money: i32) {}
    /// C#: ProxyPlayer.cs:440
    fn on_game_over(&self, game: &Rc<BaseGame>, is_win: bool, gain_gp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32) {
        self.m_client.send_player_on_game_over(self.id(), game.id(), is_win, gain_gp, is_span_area, is_couple, blood, player_count);
    }
    /// C#: ProxyPlayer.cs:445
    fn on_killing_boss(&self, _game: &Rc<BaseGame>, _npc: &'static NpcInfo, _damage: i32) {
        panic!("NotImplementedException: ProxyPlayer.OnKillingBoss");
    }
    /// C#: ProxyPlayer.cs:450
    fn on_killing_living(&self, _game: &Rc<BaseGame>, type_: i32, _id: i32, is_living: bool, demage: i32) {
        self.m_client.send_player_on_killing_living(self.id(), type_, is_living, demage);
    }
    /// C#: ProxyPlayer.cs:455
    fn on_mission_over(&self, _game: &Rc<BaseGame>, is_win: bool, mission_id: i32, turn_num: i32) {
        self.m_client.send_player_on_mission_over(self.id(), is_win, mission_id, turn_num);
    }
    /// C#: ProxyPlayer.cs:464
    fn remove_gold(&self, value: i32) -> i32 {
        self.m_client.send_player_remove_gold(self.id(), value);
        0
    }
    /// C#: ProxyPlayer.cs:470
    fn remove_gp(&self, gp: i32) -> i32 {
        self.m_client.send_player_remove_gp(self.id(), gp);
        gp
    }
    fn remove_gift_token(&self, _value: i32) -> i32 {
        0
    }
    /// C#: ProxyPlayer.cs:486
    fn remove_healstone(&self) -> bool {
        self.m_client.send_player_remove_healstone(self.id());
        false
    }
    fn remove_medal(&self, _value: i32) -> i32 {
        0
    }
    /// C#: ProxyPlayer.cs:502
    fn remove_money(&self, value: i32) -> i32 {
        self.m_client.send_player_remove_money(self.id(), value);
        0
    }
    /// C#: ProxyPlayer.cs:508
    fn remove_offer(&self, value: i32) -> i32 {
        self.m_client.send_player_remove_offer(self.id(), value);
        value
    }
    /// C#: ProxyPlayer.cs:514
    fn send_consortia_fight(&self, consortia_id: i32, riches: i32, msg: &str) {
        self.m_client.send_player_send_consortia_fight(self.id(), consortia_id, riches, msg);
    }
    fn set_pve_permission(&self, _mission_id: i32, _hard_level: EHardLevel) -> bool {
        true
    }
    fn is_pve_permission(&self, _mission_id: i32, _hard_level: EHardLevel) -> bool {
        true
    }
    /// C#: ProxyPlayer.cs:549
    fn send_hide_message(&self, msg: &str) {
        let mut pkg = Packet::new(3);
        pkg.write_int(3);
        pkg.write_string(msg);
        self.send_tcp(&mut pkg);
    }
    fn send_insufficient_money(&self, _type_: i32) {}
    /// C#: ProxyPlayer.cs:561
    fn send_message(&self, msg: &str) {
        let mut pkg = Packet::new(3);
        pkg.write_int(0);
        pkg.write_string(msg);
        self.send_tcp(&mut pkg);
    }
    /// C#: ProxyPlayer.cs:569
    fn send_tcp(&self, pkg: &mut Packet) {
        self.m_client.send_packet_to_player(self.id(), pkg);
    }
    fn update_barrier(&self, _barrier: i32, _pic: &str) {}
    fn update_pve_result(&self, _type_: &str, _value: i32, _is_win: bool) {}
    /// C#: ProxyPlayer.cs:587
    fn use_prop_item(&self, game: &Rc<BaseGame>, bag: i32, place: i32, template_id: i32, is_living: bool) -> bool {
        self.m_client.send_player_use_prop_in_game(self.id(), bag, place, template_id, is_living);
        game.pause(500);
        false
    }
    /// C#: ProxyPlayer.cs:604
    fn set_fight_lab_permission(&self, _copy_id: i32, _hard_level: EHardLevel, _mission_id: i32) -> bool {
        true
    }
    fn is_fight_lab_permission(&self, _mission_id: i32, _hard_level: EHardLevel) -> bool {
        true
    }
    fn pve_reward_notice(&self, _msg: &str, _item_id: i32, _template_id: i32) {}
    fn add_log(&self, _type_: &str, _content: &str) {}
    fn use_pay_buff(&self, _type_: BuffType) -> bool {
        true
    }
    fn update_labyrinth(&self, _current_floor: i32, _m_mission_info_id: i32, _big_award: bool) {}
    fn out_labyrinth(&self, _is_win: bool) {}
    /// C#: ProxyPlayer.cs:333
    fn add_elite_score(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_add_elite_game_score(self.id(), value);
        }
        value
    }
    /// C#: ProxyPlayer.cs:342
    fn remove_elite_score(&self, value: i32) -> i32 {
        if value > 0 {
            self.m_client.send_remove_elite_game_score(self.id(), value);
        }
        value
    }
    /// C#: ProxyPlayer.cs:351
    fn send_win_elite_champion(&self) {
        self.m_client.send_elite_game_win_update(self.id());
    }
    fn reset_room(&self, _is_win: bool, _parram: &str) {}
    /// C#: ProxyPlayer.cs:615
    fn update_public_player(&self, temp_style: &str) {
        self.m_client.send_update_public_player(self.id(), temp_style);
    }
    fn add_damage_scores(&self, value: i32) -> i32 {
        value
    }
    fn add_honor(&self, value: i32) -> i32 {
        value
    }
    /// C#: ProxyPlayer.cs:620
    fn add_prestige(&self, is_win: bool, room_type: ERoomType) {
        self.m_client.send_player_add_prestige(self.id(), is_win, room_type);
    }
}

/// `Math.Abs(int)`: throws OverflowException for int.MinValue.
trait NetAbs {
    fn wrapping_abs_net(self) -> i32;
}
impl NetAbs for i32 {
    fn wrapping_abs_net(self) -> i32 {
        if self == i32::MIN {
            panic!("OverflowException: Negating the minimum value of a twos complement number is invalid.");
        }
        self.abs()
    }
}
