//! C#: SqlDataProvider/Data/PetTemplateInfo.cs (only the members the battle code uses).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/PetTemplateInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct PetTemplateInfo {
    /// C#: 5 Description
    pub description: String,
    /// C#: 39 ID
    pub id: i32,
    /// C#: 45 Name
    pub name: String,
    /// C#: 47 Pic
    pub pic: String,
    /// C#: 53 TemplateID
    pub template_id: i32,
}
// Not used by the battle code, not ported: EvolutionID, GameAssetUrl, HighAgility, HighAgilityGrow, HighAttack, HighAttackGrow, HighBlood, HighBloodGrow, HighDamage, HighDamageGrow, HighDefence, HighDefenceGrow, HighGuard, HighGuardGrow, HighLuck, HighLuckGrow, KindID, MP, RareLevel, StarLevel, WashGetCount
