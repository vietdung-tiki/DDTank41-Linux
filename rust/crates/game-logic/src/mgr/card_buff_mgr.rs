//! C#: Game.Logic/CardBuffMgr.cs

use crate::prelude::*;
use super::MgrCell;
use super::bussiness::{self, R};

/// C#: CardBuffMgr.cs:12 (static fields)
#[derive(Default)]
pub struct CardBuffMgrData {
    /// C#: 16 m_cards
    pub cards: NetDict<i32, &'static CardInfo>,
    /// C#: 18 m_cardGroups
    pub card_groups: NetDict<i32, Vec<&'static CardGroupInfo>>,
    /// C#: 20 m_cardBuffs
    pub card_buffs: NetDict<i32, Vec<&'static CardBuffInfo>>,
}

/// The three dictionaries; `None` = the C# static initialisers (three empty dictionaries).
pub static CARD_BUFF_MGR: MgrCell<CardBuffMgrData> = MgrCell::new();

static EMPTY: std::sync::OnceLock<CardBuffMgrData> = std::sync::OnceLock::new();

fn data() -> &'static CardBuffMgrData {
    CARD_BUFF_MGR.try_get().unwrap_or_else(|| EMPTY.get_or_init(CardBuffMgrData::default))
}

/// C#: CardBuffMgr.cs:12
pub struct CardBuffMgr;

impl CardBuffMgr {
    /// C#: CardBuffMgr.cs:22
    pub fn re_load() -> bool {
        // Each Interlocked.Exchange publishes one dictionary; the copy below starts from the live ones.
        let cur = data();
        let mut next = CardBuffMgrData { cards: cur.cards.clone(), card_groups: cur.card_groups.clone(), card_buffs: cur.card_buffs.clone() };
        let temp_card_group = Self::load_card_group_db();
        let temp_card_groups = Self::load_card_groups(&temp_card_group);
        if !temp_card_group.is_empty() {
            next.card_groups = temp_card_groups;
            CARD_BUFF_MGR.set(CardBuffMgrData { cards: next.cards.clone(), card_groups: next.card_groups.clone(), card_buffs: next.card_buffs.clone() });
        }
        let temp_cards = Self::load_from_database();
        if temp_cards.len() > 0 {
            next.cards = temp_cards;
            CARD_BUFF_MGR.set(CardBuffMgrData { cards: next.cards.clone(), card_groups: next.card_groups.clone(), card_buffs: next.card_buffs.clone() });
        }
        let temp_card_buff = Self::load_card_buff_db();
        let temp_card_buffs = Self::load_card_buffs(&temp_card_buff);
        if !temp_card_buff.is_empty() {
            next.card_buffs = temp_card_buffs;
            CARD_BUFF_MGR.set(next);
        }
        true
    }
    /// C#: CardBuffMgr.cs:56
    pub fn init() -> bool {
        Self::re_load()
    }
    /// C#: CardBuffMgr.cs:61 -> ProduceBussiness.GetAllCardBuff (ProduceBussiness.cs:89/118)
    pub fn load_card_buff_db() -> Vec<&'static CardBuffInfo> {
        bussiness::read_all(bussiness::CROSS_DB, "SP_Card_Buff_All", &[], |r: &R| CardBuffInfo {
            id: r.i32("ID"),
            card_id: r.i32("CardID"),
            condition: r.i32("condition"),
            properties_dscrip_id: r.i32("PropertiesDscripID"),
            value: r.str("value"),
            description: r.str("Description"),
        })
        .into_iter()
        .map(super::leak)
        .collect()
    }
    /// C#: CardBuffMgr.cs:67
    pub fn load_card_buffs(card_buffs: &[&'static CardBuffInfo]) -> NetDict<i32, Vec<&'static CardBuffInfo>> {
        let mut infos: NetDict<i32, Vec<&'static CardBuffInfo>> = NetDict::new();
        for info in card_buffs.iter() {
            if !infos.contains_key(&info.card_id) {
                let temp: Vec<&'static CardBuffInfo> = card_buffs.iter().copied().filter(|s| s.card_id == info.card_id).collect();
                infos.insert(info.card_id, temp);
            }
        }
        infos
    }
    /// C#: CardBuffMgr.cs:81. C# returns null when `id` is unknown: an empty list here.
    pub fn find_card_buffs(id: i32) -> Vec<&'static CardBuffInfo> {
        let d = data();
        if d.card_buffs.contains_key(&id) {
            let mut items: Vec<&'static CardBuffInfo> = Vec::new();
            for card in d.card_buffs.get(&id).unwrap().iter() {
                if card.condition > 0 {
                    items.push(card);
                }
            }
            // OrderByDescending(a => a.Condition): stable
            items.sort_by(|a, b| b.condition.cmp(&a.condition));
            return items;
        }
        Vec::new()
    }
    /// C#: CardBuffMgr.cs:98 (private) -> ProduceBussiness.GetAllCard (ProduceBussiness.cs:50/79)
    pub fn load_from_database() -> NetDict<i32, &'static CardInfo> {
        let mut list: NetDict<i32, &'static CardInfo> = NetDict::new();
        let card_infos = bussiness::read_all(bussiness::CROSS_DB, "SP_Card_Info_All", &[], |r: &R| CardInfo {
            id: r.i32("ID"),
            suit_id: r.i32("SuitID"),
            name: r.str("Name"),
            description: r.str("Description"),
        });
        for info in card_infos {
            if !list.contains_key(&info.id) {
                let id = info.id;
                list.insert(id, super::leak(info));
            }
        }
        list
    }
    /// C#: CardBuffMgr.cs:116
    pub fn get_all_card() -> &'static NetDict<i32, Vec<&'static CardGroupInfo>> {
        &data().card_groups
    }
    /// C#: CardBuffMgr.cs:121
    pub fn find_card(id: i32) -> Option<&'static CardInfo> {
        if data().cards.len() == 0 {
            Self::init();
        }
        let d = data();
        if d.cards.contains_key(&id) {
            return d.cards.get(&id).copied();
        }
        None
    }
    /// C#: CardBuffMgr.cs:134 -> ProduceBussiness.GetAllCardGroup (ProduceBussiness.cs:12/41)
    pub fn load_card_group_db() -> Vec<&'static CardGroupInfo> {
        bussiness::read_all(bussiness::CROSS_DB, "SP_Card_Group_All", &[], |r: &R| CardGroupInfo {
            id: r.i32("ID"),
            card_id: r.i32("CardID"),
            template_id: r.i32("TemplateID"),
        })
        .into_iter()
        .map(super::leak)
        .collect()
    }
    /// C#: CardBuffMgr.cs:140
    pub fn load_card_groups(card_groups: &[&'static CardGroupInfo]) -> NetDict<i32, Vec<&'static CardGroupInfo>> {
        let mut infos: NetDict<i32, Vec<&'static CardGroupInfo>> = NetDict::new();
        for info in card_groups.iter() {
            if !infos.contains_key(&info.card_id) {
                let temp: Vec<&'static CardGroupInfo> = card_groups.iter().copied().filter(|s| s.card_id == info.card_id).collect();
                infos.insert(info.card_id, temp);
            }
        }
        infos
    }
    /// C#: CardBuffMgr.cs:154. C# returns null when `id` is unknown: an empty list here.
    pub fn find_card_groups(id: i32) -> Vec<&'static CardGroupInfo> {
        let d = data();
        if d.card_groups.contains_key(&id) {
            return d.card_groups.get(&id).unwrap().clone();
        }
        Vec::new()
    }
}
