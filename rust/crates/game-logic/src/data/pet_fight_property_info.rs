//! C#: SqlDataProvider/Data/PetFightPropertyInfo.cs (only the members the battle code uses).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/PetFightPropertyInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct PetFightPropertyInfo {
    /// C#: 19 Agility
    pub agility: i32,
    /// C#: 31 Attack
    pub attack: i32,
    /// C#: 43 Blood
    pub blood: i32,
    /// C#: 55 Defence
    pub defence: i32,
    /// C#: 79 ID
    pub id: i32,
    /// C#: 91 Lucky
    pub lucky: i32,
}
// Not used by the battle code, not ported: Exp
