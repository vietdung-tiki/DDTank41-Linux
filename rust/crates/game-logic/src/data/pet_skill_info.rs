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
    pub turn: Cell<i32>, // Cell: Player mutates the shared PetMgr object (_petSkillCd[id].Turn--)
    /// C#: 35 Damage
    pub damage: i32,
}

impl PetSkillInfo {
    /// C#: SqlDataProvider/Data/PetSkillInfo.cs:39
    /// `&mut self`: it assigns every field (no caller in the battle code). Action is not ported;
    /// Damage is not copied (as in C#).
    pub fn clone(&mut self, _clone: &Rc<PetSkillInfo>) {
        self.id = _clone.id;
        self.name = _clone.name.clone();
        self.element_i_ds = _clone.element_i_ds.clone();
        self.description = _clone.description.clone();
        self.ball_type = _clone.ball_type;
        self.new_ball_id = _clone.new_ball_id;
        self.cost_mp = _clone.cost_mp;
        self.pic = _clone.pic;
        self.effect_pic = _clone.effect_pic.clone();
        self.delay = _clone.delay;
        self.cold_down = _clone.cold_down;
        self.game_type = _clone.game_type;
        self.probability = _clone.probability;
        self.turn.set(_clone.turn.get());
    }
}
// Not used by the battle code, not ported: Action, DamageCrit
