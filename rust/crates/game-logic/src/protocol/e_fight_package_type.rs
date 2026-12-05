//! C#: Game.Logic/Protocol/eFightPackageType.cs (enum).

#![allow(non_upper_case_globals)]

/// C#: Protocol/eFightPackageType.cs:3
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct EFightPackageType(pub i32);

impl EFightPackageType {
    pub const CHANGE_GAME_TYPE: Self = Self(72);
    pub const CHAT: Self = Self(19);
    pub const DISCONNECT: Self = Self(83);
    pub const DISCONNECT_PLAYER: Self = Self(34);
    pub const FIGHT_NPC: Self = Self(88);
    pub const FIND_CONSORTIA_ALLY: Self = Self(77);
    pub const FOOTBALL_TAKE_OUT: Self = Self(87);
    pub const KIT_OFF_PLAYER: Self = Self(4);
    pub const LOG_FIGHT: Self = Self(5);
    pub const LOGIN: Self = Self(1);
    pub const PLAYER_ADD_ACTIVE_MONEY: Self = Self(89);
    pub const PLAYER_ADD_GOLD: Self = Self(38);
    pub const PLAYER_ADD_GP: Self = Self(39);
    pub const PLAYER_ADD_GIFTTOKEN: Self = Self(75);
    pub const PLAYER_ADD_HEALSTONE: Self = Self(73);
    pub const PLAYER_ADD_ITEM: Self = Self(37);
    pub const PLAYER_ADD_LEAGUEMONEY: Self = Self(84);
    pub const PLAYER_ADD_MEDAL: Self = Self(76);
    pub const PLAYER_ADD_MONEY: Self = Self(74);
    pub const PLAYER_ADD_OFFER: Self = Self(51);
    pub const PLAYER_ADD_PRESTIGE: Self = Self(85);
    pub const PLAYER_ADD_ROBRICHES: Self = Self(52);
    pub const PLAYER_ADD_TEMPLATE: Self = Self(46);
    pub const PLAYER_ADD_TEMPLATE1: Self = Self(48);
    pub const PLAYER_CLEAR_BAG: Self = Self(53);
    pub const PLAYER_CONSORTIAFIGHT: Self = Self(42);
    pub const PLAYER_ON_GAME_OVER: Self = Self(35);
    pub const PLAYER_ONKILLING_LIVING: Self = Self(40);
    pub const PLAYER_ONMISSION_OVER: Self = Self(41);
    pub const PLAYER_REMOVE_GOLD: Self = Self(44);
    pub const PLAYER_REMOVE_GP: Self = Self(49);
    pub const PLAYER_REMOVE_MONEY: Self = Self(45);
    pub const PLAYER_REMOVE_OFFER: Self = Self(50);
    pub const PLAYER_SEND_CONSORTIAFIGHT: Self = Self(43);
    pub const PLAYER_UPDATE_REST_COUNT: Self = Self(86);
    pub const PLAYER_USE_PROP_INGAME: Self = Self(36);
    pub const REMOVE_PLAYER: Self = Self(70);
    pub const ROOM_CREATE: Self = Self(64);
    pub const ROOM_REMOVE: Self = Self(65);
    pub const ROOM_START_GAME: Self = Self(66);
    pub const ROOM_STOP_GAME: Self = Self(68);
    pub const RSAKey: Self = Self(0);
    pub const SEND_GAME_PLAYER_ID: Self = Self(33);
    pub const SEND_TO_GAME: Self = Self(2);
    pub const SEND_TO_GAME_ALL_PLAYER: Self = Self(71);
    pub const SEND_TO_ROOM: Self = Self(67);
    pub const SEND_TO_USER: Self = Self(32);
    pub const SYS_NOTICE: Self = Self(3);
    pub const UPDATE_ROOM_ID: Self = Self(69);
    pub const UpdateRoom: Self = Self(69);
}
