//! C#: Game.Logic/FightBufferInfo.cs
//! A mutable bag shared as `Rc<FightBufferInfo>`: one `Cell` per C# property/field.

use crate::prelude::*;

/// C#: FightBufferInfo.cs:3
#[derive(Debug, Default)]
pub struct FightBufferInfo {
    /// C#: 43
    pub consortion_add_blood_gun_count: Cell<i32>,
    /// C#: 55
    pub consortion_add_critical: Cell<i32>,
    /// C#: 67
    pub consortion_add_damage: Cell<i32>,
    /// C#: 79
    pub consortion_add_effect_turn: Cell<i32>,
    /// C#: 91
    pub consortion_add_energy: Cell<i32>,
    /// C#: 103
    pub consortion_add_max_blood: Cell<i32>,
    /// C#: 115
    pub consortion_add_offer_rate: Cell<i32>,
    /// C#: 127
    pub consortion_add_percent_gold_or_gp: Cell<i32>,
    /// C#: 139
    pub consortion_add_property: Cell<i32>,
    /// C#: 151
    pub consortion_add_spell_count: Cell<i32>,
    /// C#: 163
    pub consortion_reduce_dander: Cell<i32>,
    /// C#: 175
    pub consortion_reduce_energy_use: Cell<i32>,
    /// C#: 187
    pub world_boss_add_damage: Cell<i32>,
    /// C#: 199
    pub world_boss_ancient_blessings: Cell<i32>,
    /// C#: 211
    pub world_boss_attrack: Cell<i32>,
    /// C#: 223
    pub world_boss_attrack_money_buff: Cell<i32>,
    /// C#: 235
    pub world_boss_hp: Cell<i32>,
    /// C#: 247
    pub world_boss_hp_money_buff: Cell<i32>,
    /// C#: 259
    pub world_boss_metal_slug: Cell<i32>,
}
