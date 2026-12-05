//! C#: SqlDataProvider/Data/PetSkillInfo.cs (only the members the battle code uses).
//! Manager-owned template data: plain fields, shared as `&'static T`.

use crate::prelude::*;

/// C#: SqlDataProvider/Data/PetSkillInfo.cs:3
#[derive(Clone, Debug, Default)]
pub struct PetSkillInfo {
    /// C#: 5 ID
    pub id: i32,
    /// C#: 7 Name
    pub name: String,
    /// C#: 9 ElementIDs
    pub element_i_ds: String,
    /// C#: 11 Description
    pub description: String,
    /// C#: 13 BallType
    pub ball_type: i32,
    /// C#: 15 NewBallID
    pub new_ball_id: i32,
    /// C#: 17 CostMP
    pub cost_mp: i32,
    /// C#: 19 Pic
    pub pic: i32,
    /// C#: 23 EffectPic
    pub effect_pic: String,
    /// C#: 25 Delay
    pub delay: i32,
    /// C#: 27 ColdDown
    pub cold_down: i32,
    /// C#: 29 GameType
    pub game_type: i32,
    /// C#: 31 Probability
    pub probability: i32,
    /// C#: 33 Turn
    pub turn: i32,
    /// C#: 35 Damage
    pub damage: i32,
}

impl PetSkillInfo {
    /// C#: SqlDataProvider/Data/PetSkillInfo.cs:39
    pub fn clone(&self, _clone: &Rc<PetSkillInfo>) {
        todo!("C#: SqlDataProvider/Data/PetSkillInfo.cs:39")
    }
}
// Not used by the battle code, not ported: Action, DamageCrit
