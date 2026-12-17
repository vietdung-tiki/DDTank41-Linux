//! Road.Service / Game.Server in Rust. Phase 1 (docs/rust/GAMESERVER_PLAN.md): configuration,
//! Game.Base networking with the client cipher, the links to Center (LoginServerConnector) and to
//! the Fighting servers (BattleMgr / FightServerConnector), the LOGIN packet and GamePlayer.Login
//! up to the hall. See docs/rust/ROAD_STATUS.md for what is ported and what is stubbed.

pub mod achievement;
pub mod actives;
pub mod bag;
pub mod buffer;
pub mod card;
pub mod pet;
pub mod farm;
pub mod games;
pub mod little_game;
pub mod net_dict;
pub mod world_boss;
pub mod battle;
pub mod center;
pub mod client;
pub mod config;
pub mod consortia;
pub mod daily;
pub mod drop;
pub mod connector;
pub mod fight;
pub mod handlers;
pub mod item;
pub mod labyrinth;
pub mod itembox;
pub mod mail;
pub mod misc;
pub mod shop;
pub mod store;
pub mod out;
pub mod player;
pub mod props;
pub mod props_default;
pub mod quest;
pub mod ring;
pub mod pve_bot_player;
pub mod road_player;
pub mod rooms;
pub mod save;
pub mod social;
pub mod world;
