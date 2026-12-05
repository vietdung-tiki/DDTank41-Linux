//! C#: Game.Logic/LivingConfig.cs
//! A mutable bag shared as `Rc<LivingConfig>`: one `Cell` per C# property/field.

use crate::prelude::*;

/// C#: LivingConfig.cs:5
#[derive(Debug, Default)]
pub struct LivingConfig {
    /// C#: 7
    pub have_shield: Cell<bool>,
    /// C#: 15
    pub is_christmas_boss: Cell<bool>,
    /// C#: 53
    pub is_show_blood_bar: Cell<bool>,
    /// C#: 59
    pub is_world_boss: Cell<bool>,
    /// C#: 65
    pub ball_can_damage: Cell<i32>,
    /// C#: 77
    pub min_blood: Cell<i32>,
    /// C#: 89
    pub keep_life: Cell<bool>,
    /// C#: 91
    pub first_step_move: Cell<i32>,
    /// C#: 103
    pub max_step_move: Cell<i32>,
    /// C#: 115
    pub complete_step: Cell<bool>,
    /// C#: 127
    pub can_heal: Cell<bool>,
    /// C#: 139
    pub can_take_damage: Cell<bool>,
    /// C#: 151
    pub damage_forzen: Cell<bool>,
    /// C#: 163
    pub is_botom: Cell<u8>,
    /// C#: 175
    pub is_consortia_boss: Cell<bool>,
    /// C#: 187
    pub is_fly: Cell<bool>,
    /// C#: 199
    pub is_helper: Cell<bool>,
    /// C#: 211
    pub is_show_blood: Cell<bool>,
    /// C#: 223
    pub is_show_small_map_point: Cell<bool>,
    /// C#: 235
    pub is_turn: Cell<bool>,
    /// C#: 247
    pub reduce_blood_start: Cell<i32>,
    /// C#: 259
    pub can_frost: Cell<bool>,
    /// C#: 271
    pub can_count_kill: Cell<bool>,
    /// C#: 283
    pub can_collied: Cell<bool>,
    /// C#: 295
    pub cancel_guard: Cell<bool>,
    /// C#: 299
    pub is_complete: Cell<bool>,
}

// C#: LivingConfig.cs:305 struct FriendlyLiving + field FriendlyBoss (LivingConfig.cs:323): PVE only
// (references SimpleBoss), not ported.

impl LivingConfig {
    /// C#: LivingConfig.cs:324 `Clone(LivingConfig _clone)` (copies the listed fields from `_clone`)
    pub fn clone_from_config(&self, clone: &LivingConfig) {
        todo!("C#: LivingConfig.cs:324")
    }
}
