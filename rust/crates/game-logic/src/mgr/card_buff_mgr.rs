//! C#: Game.Logic/CardBuffMgr.cs

use crate::prelude::*;
use super::MgrCell;

/// C#: CardBuffMgr.cs:12 (static fields)
pub struct CardBuffMgrData {
    /// C#: 16 m_cards
    pub cards: NetDict<i32, &'static CardInfo>,
    /// C#: 18 m_cardGroups
    pub card_groups: NetDict<i32, Vec<&'static CardGroupInfo>>,
    /// C#: 20 m_cardBuffs
    pub card_buffs: NetDict<i32, Vec<&'static CardBuffInfo>>,
}

pub static CARD_BUFF_MGR: MgrCell<CardBuffMgrData> = MgrCell::new();

/// C#: CardBuffMgr.cs:12
pub struct CardBuffMgr;

impl CardBuffMgr {
    /// C#: CardBuffMgr.cs:22
    pub fn re_load() -> bool {
        todo!("C#: CardBuffMgr.cs:22")
    }
    /// C#: CardBuffMgr.cs:56
    pub fn init() -> bool {
        todo!("C#: CardBuffMgr.cs:56")
    }
    /// C#: CardBuffMgr.cs:61
    pub fn load_card_buff_db() -> Vec<&'static CardBuffInfo> {
        todo!("C#: CardBuffMgr.cs:61")
    }
    /// C#: CardBuffMgr.cs:67
    pub fn load_card_buffs(card_buffs: &[&'static CardBuffInfo]) -> NetDict<i32, Vec<&'static CardBuffInfo>> {
        todo!("C#: CardBuffMgr.cs:67")
    }
    /// C#: CardBuffMgr.cs:81
    pub fn find_card_buffs(id: i32) -> Vec<&'static CardBuffInfo> {
        todo!("C#: CardBuffMgr.cs:81")
    }
    /// C#: CardBuffMgr.cs:98 (private)
    pub fn load_from_database() -> NetDict<i32, &'static CardInfo> {
        todo!("C#: CardBuffMgr.cs:98")
    }
    /// C#: CardBuffMgr.cs:116
    pub fn get_all_card() -> &'static NetDict<i32, Vec<&'static CardGroupInfo>> {
        todo!("C#: CardBuffMgr.cs:116")
    }
    /// C#: CardBuffMgr.cs:121
    pub fn find_card(id: i32) -> Option<&'static CardInfo> {
        todo!("C#: CardBuffMgr.cs:121")
    }
    /// C#: CardBuffMgr.cs:134
    pub fn load_card_group_db() -> Vec<&'static CardGroupInfo> {
        todo!("C#: CardBuffMgr.cs:134")
    }
    /// C#: CardBuffMgr.cs:140
    pub fn load_card_groups(card_groups: &[&'static CardGroupInfo]) -> NetDict<i32, Vec<&'static CardGroupInfo>> {
        todo!("C#: CardBuffMgr.cs:140")
    }
    /// C#: CardBuffMgr.cs:154
    pub fn find_card_groups(id: i32) -> Vec<&'static CardGroupInfo> {
        todo!("C#: CardBuffMgr.cs:154")
    }
}
