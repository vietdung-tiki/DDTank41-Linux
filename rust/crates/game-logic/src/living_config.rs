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
        self.is_helper.set(clone.is_helper.get());
        self.can_take_damage.set(clone.can_take_damage.get());
        self.have_shield.set(clone.have_shield.get());
        self.is_botom.set(clone.is_botom.get());
        self.is_consortia_boss.set(clone.is_consortia_boss.get());
        self.is_fly.set(clone.is_fly.get());
        self.is_show_blood.set(clone.is_show_blood.get());
        self.is_show_small_map_point.set(clone.is_show_small_map_point.get());
        self.is_turn.set(clone.is_turn.get());
        self.reduce_blood_start.set(clone.reduce_blood_start.get());
        self.damage_forzen.set(clone.damage_forzen.get());
        self.complete_step.set(clone.complete_step.get());
        self.max_step_move.set(clone.max_step_move.get());
        self.first_step_move.set(clone.first_step_move.get());
        self.min_blood.set(clone.min_blood.get());
        self.can_frost.set(clone.can_frost.get());
        self.ball_can_damage.set(clone.ball_can_damage.get());
        self.cancel_guard.set(clone.cancel_guard.get());
        self.can_count_kill.set(clone.can_count_kill.get());
        self.can_heal.set(clone.can_heal.get());
        self.can_collied.set(clone.can_collied.get());
        self.is_complete.set(clone.is_complete.get());
        self.is_world_boss.set(clone.is_world_boss.get());
    }
}
