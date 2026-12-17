//! Game.Logic (the DDTank battle engine) in Rust. Porting rules: docs/rust/FIGHTING_PLAN.md;
//! object model and conventions: DESIGN.md; who ports what: PORTING_STATUS.md.

// ---- SKELETON PHASE ------------------------------------------------------------------------
// Phase 2 is a compiling skeleton: most bodies are `todo!("C#: File.cs:LINE")`, so parameters,
// fields and items are unused for now. Remove these allows once the bodies are ported.
#![allow(dead_code, unused_variables, unused_imports, unreachable_code, unused_mut)]
// --------------------------------------------------------------------------------------------
// C# names kept on purpose: enum constants (`ERoomType::Match`), C#-cased statics.
#![allow(non_upper_case_globals, non_snake_case, non_camel_case_types)]
#![allow(clippy::all)]

pub mod cast;
pub mod clock;
pub mod drawing;
pub mod event;
pub mod rnd;

pub mod actions;
pub mod ai;
pub mod card_effect;
pub mod cmd;
pub mod data;
pub mod effects;
pub mod mgr;
pub mod pet_effects;
pub mod phy;
pub mod protocol;
pub mod spells;

pub mod abstract_game;
pub mod add_money_type;
pub mod base_game;
pub mod battle_game;
pub mod drop_inventory;
pub mod e_battle_remove_money_type;
pub mod e_effect_type;
pub mod e_fight_achievement_type;
pub mod e_game_state;
pub mod e_game_type;
pub mod e_hard_level;
pub mod e_living_type;
pub mod e_map_type;
pub mod e_mirari_type;
pub mod e_package_type_logic;
pub mod e_pet_effect_type;
pub mod e_room_type;
pub mod e_tank_cmd_type;
pub mod e_weapon_type;
pub mod fight_buffer_info;
pub mod igame_player;
pub mod living_config;
pub mod loading_file_info;
pub mod macro_drop_info;
pub mod map_point;
pub mod player_config;
pub mod pve_game;
pub mod pvp_game;

/// C# `try { f() } catch { }`: runs `f`, swallowing a panic (= a C# exception) like the empty catch.
/// Returns None when it "threw". State changed before the panic stays changed, as in C#.
pub fn try_catch<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

/// Everything a ported file needs: `use crate::prelude::*;`. Re-exports std/ddt-core basics and
/// every type, trait and enum of the crate. The modules that hold `base_*` functions are exported
/// by name too, so base calls read `living::base_die(self)`, `abstract_effect::base_stop(self)`.
pub mod prelude {
    pub use std::any::{Any, TypeId};
    pub use std::cell::{Cell, Ref, RefCell, RefMut};
    pub use std::rc::{Rc, Weak};

    pub use chrono::NaiveDateTime;
    pub use ddt_core::net::{net_sort_by, NetDict, NetSet};
    pub use ddt_core::packet::Packet;

    pub use crate::drawing::{Point, PointF, Rectangle};
    pub use crate::event::{Event, HandlerKey};
    pub use crate::{cast, clock, rnd, try_catch};

    // enums
    pub use crate::add_money_type::*;
    pub use crate::card_effect::e_card_effect_type::*;
    pub use crate::data::buff_type::*;
    pub use crate::data::e_bage_type::*;
    pub use crate::data::e_drop_type::*;
    pub use crate::data::e_game_view::*;
    pub use crate::e_battle_remove_money_type::*;
    pub use crate::e_effect_type::*;
    pub use crate::e_fight_achievement_type::*;
    pub use crate::e_game_state::*;
    pub use crate::e_game_type::*;
    pub use crate::e_hard_level::*;
    pub use crate::e_living_type::*;
    pub use crate::e_map_type::*;
    pub use crate::e_mirari_type::*;
    pub use crate::e_package_type_logic::*;
    pub use crate::e_pet_effect_type::*;
    pub use crate::e_room_type::*;
    pub use crate::e_tank_cmd_type::*;
    pub use crate::e_weapon_type::*;
    pub use crate::phy::actions::action_type::*;
    pub use crate::phy::actions::pet_action_type::*;
    pub use crate::phy::object::bomb_type::*;
    pub use crate::protocol::e_fight_package_type::*;
    pub use crate::spells::e_spell_type::*;

    // physics / objects
    pub use crate::phy::actions::bomb_action::BombAction;
    pub use crate::phy::maps::map::Map;
    pub use crate::phy::maps::tile::Tile;
    pub use crate::phy::maths::euler_vector::EulerVector;
    pub use crate::phy::object::bomb_object::{self, BombObj, BombObjectData};
    pub use crate::phy::object::delegates::*;
    pub use crate::phy::object::living::{self, LivingData, LivingObj};
    pub use crate::phy::object::physical_obj::{self, PhysicalObj, PhysicalObjData, PhysicalObject};
    pub use crate::phy::object::physics::{self, PhysObj, PhysRef, PhysicsData};
    pub use crate::phy::object::player::Player;
    pub use crate::phy::object::r#box::GameBox;
    pub use crate::phy::object::simple_bomb::SimpleBomb;
    pub use crate::phy::object::ball::Ball;
    pub use crate::phy::object::board::Board;
    pub use crate::phy::object::layer::Layer;
    pub use crate::phy::object::layer_top::LayerTop;
    pub use crate::phy::object::simple_boss::SimpleBoss;
    pub use crate::phy::object::simple_npc::SimpleNpc;
    pub use crate::phy::object::simple_wing_boss::SimpleWingBoss;
    pub use crate::phy::object::transmission_gate::TransmissionGate;
    pub use crate::phy::object::turned_living::{self, TurnedLivingData, TurnedLivingObj};

    // game
    pub use crate::abstract_game;
    pub use crate::base_game::{self, BaseGame};
    pub use crate::battle_game::{BattleRoom, BattleRooms};
    pub use crate::drop_inventory::DropInventory;
    pub use crate::fight_buffer_info::FightBufferInfo;
    pub use crate::igame_player::GamePlayer;
    pub use crate::living_config::{FriendlyLiving, LivingConfig};
    pub use crate::loading_file_info::LoadingFileInfo;
    pub use crate::macro_drop_info::MacroDropInfo;
    pub use crate::map_point::MapPoint;
    pub use crate::player_config::PlayerConfig;
    pub use crate::pve_game::{self, PveGameData};
    pub use crate::pvp_game::{self, PvpGameData};

    // AI (script base classes)
    pub use crate::ai::{script_mgr, ABrain, ABrainData, AMissionControl, AMissionControlData, APVEGameControl, APVEGameControlData};

    // effects
    pub use crate::card_effect::abstract_card_effect::{self, AbstractCardEffectData, CardEffect};
    pub use crate::card_effect::base_card_effect::{self, PlayerCardEffect};
    pub use crate::card_effect::card_effect_info::CardEffectInfo;
    pub use crate::card_effect::card_effect_list::CardEffectList;
    pub use crate::effects::abstract_effect::{self, AbstractEffectData, Effect};
    pub use crate::effects::base_player_effect::{self, PlayerEffect};
    pub use crate::effects::effect_list::EffectList;
    pub use crate::pet_effects::abstract_pet_effect::{self, AbstractPetEffectData, PetEffect};
    pub use crate::pet_effects::pet_effect_info::PetEffectInfo;
    pub use crate::pet_effects::pet_effect_list::PetEffectList;

    // actions, commands, spells
    pub use crate::actions::base_action::{self, BaseAction, BaseActionData};
    pub use crate::actions::i_action::IAction;
    pub use crate::cmd::{CommandMgr, ICommandHandler};
    pub use crate::spells::{ISpellHandler, SpellMgr};

    // data
    pub use crate::data::ball_config_info::BallConfigInfo;
    pub use crate::data::ball_info::BallInfo;
    pub use crate::data::buffer_info::BufferInfo;
    pub use crate::data::card_buff_info::CardBuffInfo;
    pub use crate::data::card_group_info::CardGroupInfo;
    pub use crate::data::card_info::CardInfo;
    pub use crate::data::drop_condiction::DropCondiction;
    pub use crate::data::drop_item::DropItem;
    pub use crate::data::game_need_pet_skill_info::GameNeedPetSkillInfo;
    pub use crate::data::item_info::ItemInfo;
    pub use crate::data::item_template_info::ItemTemplateInfo;
    pub use crate::data::map_info::MapInfo;
    pub use crate::data::mission_info::MissionInfo;
    pub use crate::data::npc_info::NpcInfo;
    pub use crate::data::pet_fight_property_info::PetFightPropertyInfo;
    pub use crate::data::pet_skill_element_info::PetSkillElementInfo;
    pub use crate::data::pet_skill_info::PetSkillInfo;
    pub use crate::data::pet_template_info::PetTemplateInfo;
    pub use crate::data::player_info::PlayerInfo;
    pub use crate::data::pve_info::PveInfo;
    pub use crate::data::server_map_info::ServerMapInfo;
    pub use crate::data::suit_manager::SuitManager;
    pub use crate::data::user_match_info::UserMatchInfo;
    pub use crate::data::users_pet_info::UsersPetInfo;
    pub use crate::data::wind_info::WindInfo;

    // managers
    pub use crate::mgr::ball_config_mgr::BallConfigMgr;
    pub use crate::mgr::ball_mgr::BallMgr;
    pub use crate::mgr::bussiness;
    pub use crate::mgr::card_buff_mgr::CardBuffMgr;
    pub use crate::mgr::drop_info_mgr::DropInfoMgr;
    pub use crate::mgr::drop_mgr::DropMgr;
    pub use crate::mgr::game_properties::GameProperties;
    pub use crate::mgr::item_mgr::ItemMgr;
    pub use crate::mgr::language_mgr::LanguageMgr;
    pub use crate::mgr::map_mgr::MapMgr;
    pub use crate::mgr::mission_info_mgr::MissionInfoMgr;
    pub use crate::mgr::npc_info_mgr::NPCInfoMgr;
    pub use crate::mgr::pet_mgr::PetMgr;
    pub use crate::mgr::prop_item_mgr::PropItemMgr;
    pub use crate::mgr::pve_info_mgr::PveInfoMgr;
    pub use crate::mgr::shop_mgr::ShopMgr;
    pub use crate::mgr::wind_mgr::WindMgr;
}

