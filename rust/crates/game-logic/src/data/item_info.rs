//! C#: SqlDataProvider/Data/ItemInfo.cs (only the members the battle code uses).
//! Owned by a game object, mutated during the fight: `Rc<T>` with `Cell`/`RefCell` fields.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/ItemInfo.cs:6
#[derive(Debug, Default)]
pub struct ItemInfo {
    /// C#: 187 Count
    pub count: Cell<i32>,
    /// C#: 374 Blood
    pub blood: Cell<i32>,
    /// C#: 413 IsBinds
    pub is_binds: Cell<bool>,
    /// C#: 454 IsLogs
    pub is_logs: Cell<bool>,
    /// C#: 466 IsTips
    pub is_tips: Cell<bool>,
    /// C#: 545 Place
    pub place: Cell<i32>,
    /// C#: 597 Skin
    pub skin: RefCell<String>,
    /// C#: 610 StrengthenLevel
    pub strengthen_level: Cell<i32>,
    /// C#: 649 Template
    pub template: Cell<Option<&'static ItemTemplateInfo>>,
    /// C#: 668 UserID
    pub user_id: Cell<i32>,
    /// C#: 681 ValidDate
    pub valid_date: Cell<i32>,
}

impl ItemInfo {
    /// C#: SqlDataProvider/Data/ItemInfo.cs:96 property `Agility`
    pub fn agility(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:96")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:122 property `Attack`
    pub fn attack(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:122")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:200 property `Defence`
    pub fn defence(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:200")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:241 property `GoldEquip`
    pub fn gold_equip(&self) -> Option<&'static ItemTemplateInfo> {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:241")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:507 property `Luck`
    pub fn luck(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:507")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:533 property `Pic`
    pub fn pic(&self) -> String {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:533")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:558 property `RefineryLevel`
    pub fn refinery_level(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:558")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:651 property `TemplateID`
    pub fn template_id(&self) -> i32 {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:651")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:731 property `isGold`
    pub fn is_gold(&self) -> bool {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:731")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:1373 property `Name`
    pub fn name(&self) -> String {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:1373")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:767
    pub fn clone_item(&self) -> Rc<ItemInfo> {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:767")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:863
    pub fn copy(&self, item: &Rc<ItemInfo>) {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:863")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:901 (static)
    pub fn create_from_template(goods: &'static ItemTemplateInfo, count: i32, type_: i32) -> Option<Rc<ItemInfo>> {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:901")
    }
    // C#: SqlDataProvider/Data/ItemInfo.cs:956 FindSpecialItemInfo(ItemInfo, SpecialItemDataInfo): not used by the battle code.
    /// C#: SqlDataProvider/Data/ItemInfo.cs:979 (static)
    pub fn find_special_item_info(info: &Rc<ItemInfo>, gold: &mut i32, money: &mut i32, gift_token: &mut i32) -> Option<Rc<ItemInfo>> {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:979")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:985 (static)
    pub fn find_special_item_info_gp(info: &Rc<ItemInfo>, gold: &mut i32, money: &mut i32, gift_token: &mut i32, gp: &mut i32) -> Option<Rc<ItemInfo>> {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:985")
    }
    /// C#: SqlDataProvider/Data/ItemInfo.cs:1181
    pub fn is_valid_gold_item(&self) -> bool {
        todo!("C#: SqlDataProvider/Data/ItemInfo.cs:1181")
    }
}
// Not used by the battle code, not ported: AgilityCompose, AttackCompose, BagType, BeginDate, Color, DefendCompose, GetBagType, goldBeginTime, goldValidDate, Hole1, Hole2, Hole3, Hole4, Hole5, Hole5Exp, Hole5Level, Hole6, Hole6Exp, Hole6Level, IsExist, IsGold, IsJudge, IsUsed, ItemID, LuckCompose, RemoveDate, RemoveType, StrengthenExp, StrengthenTimes, latentEnergyCurStr, latentEnergyNewStr, latentEnergyEndTime
