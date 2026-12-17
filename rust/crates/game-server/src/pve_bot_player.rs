//! Game.Server/RingStation/PveBotPlayer.cs (complete) and RingStationMgr.CreatePveAllyBots
//! (RingStationMgr.cs:1146): the ally bots of a dungeon room ("Đồng đội: N bot"). A bot is an
//! `IGamePlayer` on the players' side of the Road's PVEGame (PlayerCharacter.IsAutoBot; the engine
//! plays its turns with BotCommand.PlayPveTurn). Nothing is sent to it and every reward, quest,
//! permission or database call on it does nothing.
//!
//! C# builds the bots on the room thread from the room host's live GamePlayer; here they are built
//! on the game thread from the host's [`crate::road_player::RoadPlayer`] snapshot (the same
//! PlayerCharacter, main weapon, base attack/defence/blood and zone).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use game_logic::data::item_info::ItemInfo as EItem;
use game_logic::prelude::*;
use rand::Rng;

/// RingStationMgr.PveBotFallbackWeapon: "Sấm sét", the plain shop weapon.
const PVE_BOT_FALLBACK_WEAPON: i32 = 7106;

/// C#: PveBotPlayer.cs:16 `class PveBotPlayer : IGamePlayer`.
pub struct PveBotPlayer {
    character: Rc<PlayerInfo>,
    weapon: Option<Rc<EItem>>,
    base_attack: f64,
    base_defence: f64,
    base_blood: f64,
    zone_id: i32,
    zone_name: String,
    is_viewer: Cell<bool>,
    can_use_prop: Cell<bool>,
    can_x2_exp: Cell<bool>,
    can_x3_exp: Cell<bool>,
    game_player_id: Cell<i32>,
    match_info: Rc<UserMatchInfo>,
    process_labyrinth_award: RefCell<String>,
    server_id: Cell<i32>,
    gp_add_plus: Cell<f64>,
    offer_add_plus: Cell<f64>,
    gp_apprentice_online: Cell<f64>,
    gp_apprentice_team: Cell<f64>,
    gp_spouse_team: Cell<f64>,
    is_account_limit: Cell<bool>,
    current_enemy_id: Cell<i32>,
    game_id: Cell<i32>,
}

impl PveBotPlayer {
    /// C#: PveBotPlayer.cs:24 (constructor)
    pub fn new(character: PlayerInfo, weapon: Option<Rc<EItem>>, base_attack: f64, base_defence: f64, base_blood: f64, zone_id: i32, zone_name: String) -> PveBotPlayer {
        PveBotPlayer {
            character: Rc::new(character),
            weapon,
            base_attack,
            base_defence,
            base_blood,
            zone_id,
            zone_name,
            is_viewer: Cell::new(false),
            can_use_prop: Cell::new(true),
            can_x2_exp: Cell::new(false),
            can_x3_exp: Cell::new(false),
            game_player_id: Cell::new(0),
            match_info: Rc::new(UserMatchInfo::default()),
            process_labyrinth_award: RefCell::new(String::new()),
            server_id: Cell::new(0),
            gp_add_plus: Cell::new(1.0),
            offer_add_plus: Cell::new(1.0),
            gp_apprentice_online: Cell::new(0.0),
            gp_apprentice_team: Cell::new(0.0),
            gp_spouse_team: Cell::new(0.0),
            is_account_limit: Cell::new(false),
            current_enemy_id: Cell::new(0),
            game_id: Cell::new(0),
        }
    }
}

/// RingStationMgr.FiresNormalBombs (RingStationMgr.cs:990): every ball of the weapon is a plain
/// damage bomb.
fn fires_normal_bombs(weapon_id: i32) -> bool {
    let Some(config) = BallConfigMgr::find_ball(weapon_id) else { return false };
    for ball_id in [config.common, config.special, config.common_add_wound, config.common_multi_ball] {
        if BallMgr::find_ball(ball_id).is_none() || BallMgr::get_ball_type(ball_id) != BombType::Normal {
            return false;
        }
    }
    true
}

/// What CreatePveAllyBots reads from the room owner (GamePlayer `owner`).
pub struct Owner<'a> {
    pub info: &'a PlayerInfo,
    pub main_weapon: Option<Rc<EItem>>,
    pub base_attack: f64,
    pub base_defence: f64,
    pub base_blood: f64,
    pub zone_id: i32,
    pub zone_name: String,
}

/// RingStationMgr.CreatePveAllyBots(owner, count) (RingStationMgr.cs:1146). `names` is
/// RingStationMgr._names (None while RingStationMgr.Init has not run: the bots keep "Bot N").
pub fn create_pve_ally_bots(owner: &Owner<'_>, count: i32, names: Option<&[String]>) -> Vec<Rc<PveBotPlayer>> {
    let mut bots = Vec::new();
    let info = owner.info;
    let mut weapon_template = owner.main_weapon.as_ref().and_then(|w| w.template.get());
    let mut style = info.style.borrow().clone();
    if weapon_template.is_none() || !fires_normal_bombs(weapon_template.unwrap().template_id) {
        weapon_template = ItemMgr::find_item_template(PVE_BOT_FALLBACK_WEAPON).or(weapon_template);
        let Some(t) = weapon_template else { return bots };
        let mut slots: Vec<String> = style.split(',').map(str::to_string).collect();
        if slots.len() > 6 {
            slots[6] = format!("{}|{}", t.template_id, t.pic);
            style = slots.join(",");
        }
    }
    let weapon_template = weapon_template.expect("checked above");
    let mut used: HashSet<String> = HashSet::new();
    let mut rng = rand::thread_rng();
    for x in 0..count {
        let weapon = EItem::create_from_template(weapon_template, 1, 1);
        if let Some(w) = &weapon {
            w.strengthen_level.set(owner.main_weapon.as_ref().map(|m| m.strengthen_level.get()).unwrap_or(0));
        }
        let mut name = format!("Bot {}", x + 1);
        // a different name for each bot of the game
        if let Some(names) = names.filter(|n| !n.is_empty()) {
            for _ in 0..10 {
                let pick = &names[rng.gen_range(0..names.len())];
                if !used.contains(pick) {
                    name = pick.clone();
                    break;
                }
            }
        }
        used.insert(name.clone());
        let c = PlayerInfo::default();
        c.id.set(crate::ring::next_player_id());
        *c.user_name.borrow_mut() = String::new();
        *c.nick_name.borrow_mut() = format!("{name} (bot)");
        c.is_auto_bot.set(true);
        c.sex.set(info.sex.get());
        *c.style.borrow_mut() = style.clone();
        *c.colors.borrow_mut() = info.colors.borrow().clone();
        *c.skin.borrow_mut() = info.skin.borrow().clone();
        c.hide.set(info.hide.get());
        c.gp.set(info.gp.get());
        c.grade.set(info.grade.get());
        c.attack.set(info.attack.get());
        c.defence.set(info.defence.get());
        c.agility.set(info.agility.get());
        c.luck.set(info.luck.get());
        c.hp.set(info.hp.get());
        c.fight_power.set(info.fight_power.get());
        *c.consortia_name.borrow_mut() = String::new();
        *c.honor.borrow_mut() = String::new();
        *c.master_or_apprentices.borrow_mut() = String::new();
        tracing::info!(
            "PvE ally bot {} for {}: weapon {} {} +{}",
            c.nick_name.borrow(),
            info.nick_name.borrow(),
            weapon_template.template_id,
            weapon_template.name,
            weapon.as_ref().map(|w| w.strengthen_level.get()).unwrap_or(0)
        );
        bots.push(Rc::new(PveBotPlayer::new(c, weapon, owner.base_attack, owner.base_defence, owner.base_blood, owner.zone_id, owner.zone_name.clone())));
    }
    bots
}

#[allow(unused_variables)]
impl GamePlayer for PveBotPlayer {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn is_viewer(&self) -> bool {
        self.is_viewer.get()
    }
    fn set_is_viewer(&self, value: bool) {
        self.is_viewer.set(value)
    }
    fn all_world_dame_boss(&self) -> i64 {
        0
    }
    fn can_use_prop(&self) -> bool {
        self.can_use_prop.get()
    }
    fn set_can_use_prop(&self, value: bool) {
        self.can_use_prop.set(value)
    }
    fn can_x2_exp(&self) -> bool {
        self.can_x2_exp.get()
    }
    fn set_can_x2_exp(&self, value: bool) {
        self.can_x2_exp.set(value)
    }
    fn can_x3_exp(&self) -> bool {
        self.can_x3_exp.get()
    }
    fn set_can_x3_exp(&self, value: bool) {
        self.can_x3_exp.set(value)
    }
    fn equip_effect(&self) -> Vec<i32> {
        Vec::new()
    }
    fn fight_buffs(&self) -> Vec<Rc<BufferInfo>> {
        Vec::new()
    }
    fn card_buff(&self) -> Vec<i32> {
        Vec::new()
    }
    fn game_player_id(&self) -> i32 {
        self.game_player_id.get()
    }
    fn set_game_player_id(&self, value: i32) {
        self.game_player_id.set(value)
    }
    fn healstone(&self) -> Option<Rc<EItem>> {
        None
    }
    fn main_weapon(&self) -> Option<Rc<EItem>> {
        self.weapon.clone()
    }
    fn match_info(&self) -> Option<Rc<UserMatchInfo>> {
        Some(self.match_info.clone())
    }
    fn pet(&self) -> Option<Rc<UsersPetInfo>> {
        None
    }
    fn player_character(&self) -> Rc<PlayerInfo> {
        self.character.clone()
    }
    fn process_labyrinth_award(&self) -> String {
        self.process_labyrinth_award.borrow().clone()
    }
    fn set_process_labyrinth_award(&self, value: &str) {
        *self.process_labyrinth_award.borrow_mut() = value.to_string();
    }
    fn second_weapon(&self) -> Option<Rc<EItem>> {
        None
    }
    fn server_id(&self) -> i32 {
        self.server_id.get()
    }
    fn set_server_id(&self, value: i32) {
        self.server_id.set(value)
    }
    fn worldboss_bood(&self) -> i64 {
        0
    }
    fn zone_id(&self) -> i32 {
        self.zone_id
    }
    fn zone_name(&self) -> String {
        self.zone_name.clone()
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
        self.game_id.get()
    }
    fn set_game_id(&self, value: i32) {
        self.game_id.set(value)
    }
    fn get_base_attack(&self) -> f64 {
        self.base_attack
    }
    fn get_base_blood(&self) -> f64 {
        self.base_blood
    }
    fn get_base_defence(&self) -> f64 {
        self.base_defence
    }
    // no rewards: gold, GP, items, offer ... are dropped
    fn add_gold(&self, value: i32) -> i32 {
        0
    }
    fn add_gp(&self, gp: i32) -> i32 {
        0
    }
    fn add_gift_token(&self, value: i32) -> i32 {
        0
    }
    fn add_money(&self, value: i32) -> i32 {
        0
    }
    fn add_money_igrone_all(&self, value: i32, igrone_all: bool) -> i32 {
        0
    }
    fn add_offer(&self, value: i32) -> i32 {
        0
    }
    fn add_riches_offer(&self, value: i32) -> i32 {
        0
    }
    fn add_rob_riches(&self, value: i32) -> i32 {
        0
    }
    fn add_template(&self, clone_item: &Rc<EItem>, bag_type: EBageType, count: i32, game_view: EGameView) -> bool {
        true
    }
    fn add_elite_score(&self, value: i32) -> i32 {
        0
    }
    fn remove_elite_score(&self, value: i32) -> i32 {
        0
    }
    fn add_damage_scores(&self, value: i32) -> i32 {
        0
    }
    fn add_honor(&self, value: i32) -> i32 {
        0
    }
    fn add_prestige(&self, is_win: bool, room_type: ERoomType) {}
    fn remove_gold(&self, value: i32) -> i32 {
        0
    }
    fn remove_gp(&self, gp: i32) -> i32 {
        0
    }
    fn remove_gift_token(&self, value: i32) -> i32 {
        0
    }
    fn remove_healstone(&self) -> bool {
        false
    }
    fn remove_medal(&self, value: i32) -> i32 {
        0
    }
    fn remove_money(&self, value: i32) -> i32 {
        0
    }
    fn remove_offer(&self, value: i32) -> i32 {
        0
    }
    fn clear_fight_bag(&self) -> bool {
        true
    }
    fn clear_fight_buff_one_match(&self) {}
    fn clear_temp_bag(&self) -> bool {
        true
    }
    fn consortia_fight(&self, consortia_win: i32, consortia_lose: i32, players: &NetDict<i32, Rc<Player>>, room_type: ERoomType, game_class: EGameType, total_kill_health: i32, count: i32) -> i32 {
        0
    }
    fn disconnect(&self) {}
    fn update_rest_count(&self) {}
    fn log_add_money(&self, master_type: AddMoneyType, son_type: AddMoneyType, user_id: i32, moneys: i32, spare_money: i32) {}
    // no quests, achievements or saves
    fn on_game_over(&self, game: &Rc<BaseGame>, is_win: bool, gain_gp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32) {}
    fn on_killing_boss(&self, game: &Rc<BaseGame>, npc: &'static NpcInfo, damage: i32) {}
    fn on_killing_living(&self, game: &Rc<BaseGame>, type_: i32, id: i32, is_living: bool, demage: i32) {}
    fn on_mission_over(&self, game: &Rc<BaseGame>, is_win: bool, mission_id: i32, turn_num: i32) {}
    fn send_consortia_fight(&self, consortia_id: i32, riches: i32, msg: &str) {}
    fn set_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool {
        true
    }
    fn is_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool {
        true
    }
    fn set_fight_lab_permission(&self, copy_id: i32, hard_level: EHardLevel, mission_id: i32) -> bool {
        true
    }
    fn is_fight_lab_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool {
        true
    }
    fn update_barrier(&self, barrier: i32, pic: &str) {}
    fn update_pve_result(&self, type_: &str, value: i32, is_win: bool) {}
    fn pve_reward_notice(&self, msg: &str, item_id: i32, template_id: i32) {}
    fn add_log(&self, type_: &str, content: &str) {}
    fn use_pay_buff(&self, type_: BuffType) -> bool {
        false
    }
    fn update_labyrinth(&self, current_floor: i32, m_mission_info_id: i32, big_award: bool) {}
    fn out_labyrinth(&self, is_win: bool) {}
    fn send_win_elite_champion(&self) {}
    fn reset_room(&self, is_win: bool, parram: &str) {}
    fn update_public_player(&self, temp_style: &str) {}
    // in-game items are used through Player.UseItem (the fight bag of a real player is not there)
    fn use_prop_item(&self, game: &Rc<BaseGame>, bag: i32, place: i32, template_id: i32, is_living: bool) -> bool {
        false
    }
    // nobody to send to
    fn send_hide_message(&self, msg: &str) {}
    fn send_insufficient_money(&self, type_: i32) {}
    fn send_message(&self, msg: &str) {}
    fn send_tcp(&self, pkg: &mut Packet) {}
}
