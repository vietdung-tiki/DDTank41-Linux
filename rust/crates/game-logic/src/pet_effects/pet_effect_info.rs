//! C#: Game.Logic/PetEffects/PetEffectInfo.cs
//! A mutable bag shared as `Rc<PetEffectInfo>`: one `Cell` per C# property/field.

use crate::prelude::*;

/// C#: PetEffects/PetEffectInfo.cs:3
#[derive(Debug, Default)]
pub struct PetEffectInfo {
    /// C#: 51
    pub add_blood_percent: Cell<i32>,
    /// C#: 55
    pub active_effect: Cell<bool>,
    /// C#: 57
    pub reduce_crit_value: Cell<i32>,
    /// C#: 59
    pub increase_angelic_point: Cell<i32>,
    /// C#: 61
    pub delay: Cell<i32>,
    /// C#: 63
    pub disible_active_skill: Cell<bool>,
    /// C#: 65
    pub add_max_blood_value: Cell<i32>,
    /// C#: 67
    pub rebound_damage: Cell<i32>,
    /// C#: 69
    pub reduce_armor_value: Cell<f64>,
    /// C#: 71
    pub damage_percent: Cell<i32>,
    /// C#: 83
    pub active_guard: Cell<bool>,
    /// C#: 95
    pub active_pet_hit: Cell<bool>,
    /// C#: 107
    pub add_attack_value: Cell<i32>,
    /// C#: 119
    pub add_dame_value: Cell<i32>,
    /// C#: 131
    pub add_guard_value: Cell<i32>,
    /// C#: 143
    pub add_luck_value: Cell<i32>,
    /// C#: 155
    pub bonus_agility: Cell<i32>,
    /// C#: 167
    pub bonus_attack: Cell<i32>,
    /// C#: 179
    pub bonus_base_damage: Cell<i32>,
    /// C#: 191
    pub bonus_defend: Cell<i32>,
    /// C#: 203
    pub bonus_guard: Cell<i32>,
    /// C#: 215
    pub bonus_lucky: Cell<i32>,
    /// C#: 227
    pub bonus_point: Cell<i32>,
    /// C#: 239
    pub crit_active: Cell<bool>,
    /// C#: 251
    pub crit_rate: Cell<i32>,
    /// C#: 263
    pub current_use_skill: Cell<i32>,
    /// C#: 275
    pub ball_type: Cell<i32>,
    /// C#: 287
    pub is_pet_use_skill: Cell<bool>,
    /// C#: 299
    pub max_blood: Cell<i32>,
    /// C#: 311
    pub pet_base_att: Cell<i32>,
    /// C#: 323
    pub pet_delay: Cell<i32>,
    /// C#: 335
    pub reduce_defend_value: Cell<i32>,
    /// C#: 347
    pub stop_moving: Cell<bool>,
}
