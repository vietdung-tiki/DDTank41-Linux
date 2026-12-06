//! C#: SqlDataProvider/Data/ItemTemplateInfo.cs (only the members the battle code uses).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/ItemTemplateInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct ItemTemplateInfo {
    /// C#: 7 Agility
    pub agility: i32,
    /// C#: 9 Attack
    pub attack: i32,
    /// C#: 36 BindType (read by ItemInfo.CreateFromTemplate; added in phase 3)
    pub bind_type: i32,
    /// C#: 42 CanDrop
    pub can_drop: bool,
    /// C#: 52 CategoryID
    pub category_id: i32,
    /// C#: 54 Colors
    pub colors: String,
    /// C#: 56 Data
    pub data: String,
    /// C#: 58 Defence
    pub defence: i32,
    /// C#: 60 Description
    pub description: String,
    /// C#: 72 Level
    pub level: i32,
    /// C#: 74 Luck
    pub luck: i32,
    /// C#: 78 Name
    pub name: String,
    /// C#: 84 Pic
    pub pic: String,
    /// C#: 86 Property1
    pub property1: i32,
    /// C#: 88 Property2
    pub property2: i32,
    /// C#: 90 Property3
    pub property3: i32,
    /// C#: 92 Property4
    pub property4: i32,
    /// C#: 94 Property5
    pub property5: i32,
    /// C#: 96 Property6
    pub property6: i32,
    /// C#: 98 Property7
    pub property7: i32,
    /// C#: 100 Property8
    pub property8: i32,
    /// C#: 108 RefineryLevel
    pub refinery_level: i32,
    /// C#: 116 TemplateID
    pub template_id: i32,
}

impl ItemTemplateInfo {
    /// C#: SqlDataProvider/Data/ItemTemplateInfo.cs:148
    pub fn is_special(&self) -> bool {
        matches!(
            self.template_id,
            -2300 | -2200 | -2100 | -2000 | -1900 | -1800 | -1700 | -1600 | -1500 | -1400 | -1300 | -1200 | -1100 | -1000 | -900 | -800 | -400 | -300 | -200 | -100 | 11107
        )
    }
}
// Not used by the battle code, not ported: AddTime, BagType, IsOnly,CanCompose, CanDelete, CanEquip, CanRecycle, CanStrengthen, CanUse, FloorPrice, FusionNeedRate, FusionRate, FusionType, Hole, MaxCount, NeedLevel, NeedSex, Quality, ReclaimType, ReclaimValue, RefineryType, Script, SuitId
