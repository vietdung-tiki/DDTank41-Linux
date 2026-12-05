//! C#: Game.Logic/MacroDropInfo.cs (complete).

/// C#: MacroDropInfo.cs:3. Lives in the global `DropInfoMgr` table (behind its lock), so it is a
/// plain value type here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MacroDropInfo {
    /// C#: 5 auto-property DropCount
    pub drop_count: i32,
    /// C#: 7 auto-property MaxDropCount
    pub max_drop_count: i32,
    /// C#: 9 auto-property SelfDropCount
    pub self_drop_count: i32,
}

impl MacroDropInfo {
    /// C#: MacroDropInfo.cs:11
    pub fn new(drop_count: i32, max_drop_count: i32) -> Self {
        MacroDropInfo { drop_count, max_drop_count, self_drop_count: 0 }
    }
}
