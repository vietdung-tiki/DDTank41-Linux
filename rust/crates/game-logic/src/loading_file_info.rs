//! C#: Game.Logic/LoadingFileInfo.cs (complete).

/// C#: LoadingFileInfo.cs:3 `class LoadingFileInfo` (immutable after construction in practice).
#[derive(Clone, Debug)]
pub struct LoadingFileInfo {
    /// C#: 5 ClassName
    pub class_name: String,
    /// C#: 7 Path
    pub path: String,
    /// C#: 9 Type
    pub type_: i32,
}

impl LoadingFileInfo {
    /// C#: LoadingFileInfo.cs:11
    pub fn new(type_: i32, path: &str, class_name: &str) -> Self {
        LoadingFileInfo { type_, path: path.to_string(), class_name: class_name.to_string() }
    }
}
