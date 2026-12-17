//! C#: SqlDataProvider/Data/NpcInfo.cs (complete). Manager-owned template data, shared as `&'static`.

use std::sync::atomic::{AtomicI32, Ordering};

/// C#: SqlDataProvider/Data/NpcInfo.cs:3. The objects are shared by every game (NPCInfoMgr hands out
/// the same instance); `speed` is the one field a script writes (`item.NpcInfo.speed = 4`,
/// TV*12001.cs:108), which changes it for every later game too, so it is an atomic.
#[derive(Debug, Default)]
pub struct NpcInfo {
    pub agility: i32,
    pub alert: i32,
    pub attack: i32,
    pub base_damage: i32,
    pub base_guard: i32,
    pub blood: i32,
    pub camp: i32,
    pub current_ball_id: i32,
    pub defence: i32,
    pub delay: i32,
    pub drop_id: i32,
    pub drop_rate: String,
    pub experience: i32,
    pub fire_x: i32,
    pub fire_y: i32,
    pub height: i32,
    pub id: i32,
    pub immunity: i32,
    pub level: i32,
    pub lucky: i32,
    pub model_id: String,
    pub move_max: i32,
    pub move_min: i32,
    pub name: String,
    pub preserve: i32,
    /// Never read from the DB: always 0.
    pub probability: i32,
    pub range: i32,
    pub resources_path: String,
    pub script: String,
    pub speed: AtomicI32,
    pub type_: i32,
    pub width: i32,
    pub x: i32,
    pub y: i32,
}

impl NpcInfo {
    pub fn speed(&self) -> i32 {
        self.speed.load(Ordering::Relaxed)
    }
    pub fn set_speed(&self, v: i32) {
        self.speed.store(v, Ordering::Relaxed)
    }
}
