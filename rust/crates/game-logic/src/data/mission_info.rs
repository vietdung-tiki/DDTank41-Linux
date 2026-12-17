//! C#: SqlDataProvider/Data/MissionInfo.cs (complete). Manager-owned template data, shared as `&'static`.

/// C#: SqlDataProvider/Data/MissionInfo.cs:3
#[derive(Clone, Debug)]
pub struct MissionInfo {
    pub delay: i32,
    pub description: String,
    pub failure: String,
    pub id: i32,
    pub increment_delay: i32,
    pub name: String,
    pub param1: i32,
    pub param2: i32,
    pub param3: i32,
    pub param4: i32,
    pub script: String,
    pub success: String,
    pub title: String,
    pub total_count: i32,
    pub total_turn: i32,
    pub try_again: bool,
    pub try_again_cost: i32,
}

impl Default for MissionInfo {
    /// C#: MissionInfo.cs:231 `MissionInfo()`: the four params start at -1.
    fn default() -> Self {
        MissionInfo {
            delay: 0,
            description: String::new(),
            failure: String::new(),
            id: 0,
            increment_delay: 0,
            name: String::new(),
            param1: -1,
            param2: -1,
            param3: -1,
            param4: -1,
            script: String::new(),
            success: String::new(),
            title: String::new(),
            total_count: 0,
            total_turn: 0,
            try_again: false,
            try_again_cost: 0,
        }
    }
}
