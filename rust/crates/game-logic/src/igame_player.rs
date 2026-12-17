//! C#: Game.Logic/IGamePlayer.cs -> trait `GamePlayer` (complete signature list).
//!
//! Implemented by the Fighting server's ProxyPlayer and by the replay harness's fake player.
//! Properties become `x()` / `set_x(v)`; implementations use interior mutability.

use crate::prelude::*;

/// C#: IGamePlayer.cs:8
pub trait GamePlayer {
    /// For C# downcasts of an `IGamePlayer` to its concrete class (Fighting's
    /// `(PlayerDetail as ProxyPlayer)`, Fighting.Server/Games/GameMgr.cs:234).
    fn as_any(&self) -> &dyn Any;
    /// C#: IGamePlayer.cs:11 `bool IsViewer`
    fn is_viewer(&self) -> bool;
    fn set_is_viewer(&self, value: bool);
    /// C#: IGamePlayer.cs:13 `long AllWorldDameBoss`
    fn all_world_dame_boss(&self) -> i64;
    /// C#: IGamePlayer.cs:15 `bool CanUseProp`
    fn can_use_prop(&self) -> bool;
    fn set_can_use_prop(&self, value: bool);
    /// C#: IGamePlayer.cs:17 `bool CanX2Exp`
    fn can_x2_exp(&self) -> bool;
    fn set_can_x2_exp(&self, value: bool);
    /// C#: IGamePlayer.cs:19 `bool CanX3Exp`
    fn can_x3_exp(&self) -> bool;
    fn set_can_x3_exp(&self, value: bool);
    /// C#: IGamePlayer.cs:21 `List<int> EquipEffect`
    fn equip_effect(&self) -> Vec<i32>;
    /// C#: IGamePlayer.cs:23 `List<BufferInfo> FightBuffs`
    fn fight_buffs(&self) -> Vec<Rc<BufferInfo>>;
    /// C#: IGamePlayer.cs:25 `List<int> CardBuff`
    fn card_buff(&self) -> Vec<i32>;
    /// C#: IGamePlayer.cs:27 `int GamePlayerId`
    fn game_player_id(&self) -> i32;
    fn set_game_player_id(&self, value: i32);
    /// C#: IGamePlayer.cs:29 `ItemInfo Healstone`
    fn healstone(&self) -> Option<Rc<ItemInfo>>;
    /// C#: IGamePlayer.cs:31 `ItemInfo MainWeapon`
    fn main_weapon(&self) -> Option<Rc<ItemInfo>>;
    /// C#: IGamePlayer.cs:33 `UserMatchInfo MatchInfo`
    fn match_info(&self) -> Option<Rc<UserMatchInfo>>;
    /// C#: IGamePlayer.cs:35 `UsersPetInfo Pet`
    fn pet(&self) -> Option<Rc<UsersPetInfo>>;
    /// C#: IGamePlayer.cs:37 `PlayerInfo PlayerCharacter`
    fn player_character(&self) -> Rc<PlayerInfo>;
    /// C#: IGamePlayer.cs:39 `string ProcessLabyrinthAward`
    fn process_labyrinth_award(&self) -> String;
    fn set_process_labyrinth_award(&self, value: &str);
    /// C#: IGamePlayer.cs:41 `ItemInfo SecondWeapon`
    fn second_weapon(&self) -> Option<Rc<ItemInfo>>;
    /// C#: IGamePlayer.cs:43 `int ServerID`
    fn server_id(&self) -> i32;
    fn set_server_id(&self, value: i32);
    /// C#: IGamePlayer.cs:45 `long WorldbossBood`
    fn worldboss_bood(&self) -> i64;
    /// C#: IGamePlayer.cs:47 `int ZoneId`
    fn zone_id(&self) -> i32;
    /// C#: IGamePlayer.cs:49 `string ZoneName`
    fn zone_name(&self) -> String;
    /// C#: IGamePlayer.cs:51 `double GPAddPlus`
    fn gp_add_plus(&self) -> f64;
    fn set_gp_add_plus(&self, value: f64);
    /// C#: IGamePlayer.cs:53 `double OfferAddPlus`
    fn offer_add_plus(&self) -> f64;
    fn set_offer_add_plus(&self, value: f64);
    /// C#: IGamePlayer.cs:55 `double GPApprenticeOnline`
    fn gp_apprentice_online(&self) -> f64;
    fn set_gp_apprentice_online(&self, value: f64);
    /// C#: IGamePlayer.cs:57 `double GPApprenticeTeam`
    fn gp_apprentice_team(&self) -> f64;
    fn set_gp_apprentice_team(&self, value: f64);
    /// C#: IGamePlayer.cs:59 `double GPSpouseTeam`
    fn gp_spouse_team(&self) -> f64;
    fn set_gp_spouse_team(&self, value: f64);
    /// C#: IGamePlayer.cs:61 `bool IsAccountLimit`
    fn is_account_limit(&self) -> bool;
    fn set_is_account_limit(&self, value: bool);
    /// C#: IGamePlayer.cs:63 `int CurrentEnemyId`
    fn current_enemy_id(&self) -> i32;
    fn set_current_enemy_id(&self, value: i32);
    /// C#: IGamePlayer.cs:65 `int GameId`
    fn game_id(&self) -> i32;
    fn set_game_id(&self, value: i32);
    /// C#: IGamePlayer.cs:67
    fn add_gold(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:69
    fn add_gp(&self, gp: i32) -> i32;
    /// C#: IGamePlayer.cs:71
    fn add_gift_token(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:73
    fn add_money(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:75
    fn add_money_igrone_all(&self, value: i32, igrone_all: bool) -> i32;
    /// C#: IGamePlayer.cs:77
    fn add_offer(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:79
    fn add_riches_offer(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:81
    fn add_rob_riches(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:83
    fn add_template(&self, clone_item: &Rc<ItemInfo>, bag_type: EBageType, count: i32, game_view: EGameView) -> bool;
    /// C#: IGamePlayer.cs:85
    fn clear_fight_bag(&self) -> bool;
    /// C#: IGamePlayer.cs:87
    fn clear_fight_buff_one_match(&self);
    /// C#: IGamePlayer.cs:89
    fn clear_temp_bag(&self) -> bool;
    /// C#: IGamePlayer.cs:91
    fn consortia_fight(&self, consortia_win: i32, consortia_lose: i32, players: &NetDict<i32, Rc<Player>>, room_type: ERoomType, game_class: EGameType, total_kill_health: i32, count: i32) -> i32;
    /// C#: IGamePlayer.cs:93
    fn disconnect(&self);
    /// C#: IGamePlayer.cs:95
    fn update_rest_count(&self);
    /// C#: IGamePlayer.cs:97
    fn get_base_attack(&self) -> f64;
    /// C#: IGamePlayer.cs:99
    fn get_base_blood(&self) -> f64;
    /// C#: IGamePlayer.cs:101
    fn get_base_defence(&self) -> f64;
    /// C#: IGamePlayer.cs:103
    fn log_add_money(&self, master_type: AddMoneyType, son_type: AddMoneyType, user_id: i32, moneys: i32, spare_money: i32);
    /// C#: IGamePlayer.cs:105
    fn on_game_over(&self, game: &Rc<BaseGame>, is_win: bool, gain_gp: i32, is_span_area: bool, is_couple: bool, blood: i32, player_count: i32);
    /// C#: IGamePlayer.cs:107 `OnKillingBoss(AbstractGame game, NpcInfo npc, int damage)`
    fn on_killing_boss(&self, game: &Rc<BaseGame>, npc: &'static NpcInfo, damage: i32);
    /// C#: IGamePlayer.cs:109
    fn on_killing_living(&self, game: &Rc<BaseGame>, type_: i32, id: i32, is_living: bool, demage: i32);
    /// C#: IGamePlayer.cs:111
    fn on_mission_over(&self, game: &Rc<BaseGame>, is_win: bool, mission_id: i32, turn_num: i32);
    /// C#: IGamePlayer.cs:113
    fn remove_gold(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:115
    fn remove_gp(&self, gp: i32) -> i32;
    /// C#: IGamePlayer.cs:117
    fn remove_gift_token(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:119
    fn remove_healstone(&self) -> bool;
    /// C#: IGamePlayer.cs:121
    fn remove_medal(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:123
    fn remove_money(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:125
    fn remove_offer(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:127
    fn send_consortia_fight(&self, consortia_id: i32, riches: i32, msg: &str);
    /// C#: IGamePlayer.cs:129
    fn set_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool;
    /// C#: IGamePlayer.cs:131
    fn is_pve_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool;
    /// C#: IGamePlayer.cs:133
    fn send_hide_message(&self, msg: &str);
    /// C#: IGamePlayer.cs:135
    fn send_insufficient_money(&self, type_: i32);
    /// C#: IGamePlayer.cs:137
    fn send_message(&self, msg: &str);
    /// C#: IGamePlayer.cs:139
    fn send_tcp(&self, pkg: &mut Packet);
    /// C#: IGamePlayer.cs:141
    fn update_barrier(&self, barrier: i32, pic: &str);
    /// C#: IGamePlayer.cs:143
    fn update_pve_result(&self, type_: &str, value: i32, is_win: bool);
    /// C#: IGamePlayer.cs:145
    fn use_prop_item(&self, game: &Rc<BaseGame>, bag: i32, place: i32, template_id: i32, is_living: bool) -> bool;
    /// C#: IGamePlayer.cs:147
    fn set_fight_lab_permission(&self, copy_id: i32, hard_level: EHardLevel, mission_id: i32) -> bool;
    /// C#: IGamePlayer.cs:149
    fn is_fight_lab_permission(&self, mission_id: i32, hard_level: EHardLevel) -> bool;
    /// C#: IGamePlayer.cs:151
    fn pve_reward_notice(&self, msg: &str, item_id: i32, template_id: i32);
    /// C#: IGamePlayer.cs:153
    fn add_log(&self, type_: &str, content: &str);
    /// C#: IGamePlayer.cs:155
    fn use_pay_buff(&self, type_: BuffType) -> bool;
    /// C#: IGamePlayer.cs:157
    fn update_labyrinth(&self, current_floor: i32, m_mission_info_id: i32, big_award: bool);
    /// C#: IGamePlayer.cs:159
    fn out_labyrinth(&self, is_win: bool);
    /// C#: IGamePlayer.cs:161
    fn add_elite_score(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:163
    fn remove_elite_score(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:165
    fn send_win_elite_champion(&self);
    /// C#: IGamePlayer.cs:167
    fn reset_room(&self, is_win: bool, parram: &str);
    /// C#: IGamePlayer.cs:169 (default arg: tempStyle="")
    fn update_public_player(&self, temp_style: &str);
    /// C#: IGamePlayer.cs:171
    fn add_damage_scores(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:173
    fn add_honor(&self, value: i32) -> i32;
    /// C#: IGamePlayer.cs:175
    fn add_prestige(&self, is_win: bool, room_type: ERoomType);
}
