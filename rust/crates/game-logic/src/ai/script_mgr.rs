//! Replacement for `ScriptMgr.CreateInstance(string name)` (Game.Base/ScriptMgr.cs:122): C# looks the
//! class up by its full name (`"GameServerScript.AI.Game.FightLabTwentySimple"`) in the compiled
//! script assemblies and runs its parameterless constructor (`Activator.CreateInstance`).
//!
//! Rust has no reflection: the server (later a scripts crate) registers one factory per script
//! class at startup with [`register`]; [`create_instance`] looks it up. The table is global (the
//! factories are plain `fn`s, `Send + Sync`); the instances they build are `Rc`s that live on the
//! calling (game) thread.

use crate::ai::{ABrain, AMissionControl, APVEGameControl};
use crate::prelude::*;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// What `Activator.CreateInstance(t)` returns, already typed by the script base class (the callers
/// then do `as ABrain` / `as APVEGameControl` / `as AMissionControl`).
pub enum ScriptInstance {
    Brain(Rc<dyn ABrain>),
    GameControl(Rc<dyn APVEGameControl>),
    MissionControl(Rc<dyn AMissionControl>),
}

impl ScriptInstance {
    /// C# `obj as ABrain` (None when the class is not a brain).
    pub fn as_brain(self) -> Option<Rc<dyn ABrain>> {
        match self {
            ScriptInstance::Brain(b) => Some(b),
            _ => None,
        }
    }
    /// C# `obj as APVEGameControl`.
    pub fn as_game_control(self) -> Option<Rc<dyn APVEGameControl>> {
        match self {
            ScriptInstance::GameControl(g) => Some(g),
            _ => None,
        }
    }
    /// C# `obj as AMissionControl`.
    pub fn as_mission_control(self) -> Option<Rc<dyn AMissionControl>> {
        match self {
            ScriptInstance::MissionControl(m) => Some(m),
            _ => None,
        }
    }
}

/// The parameterless constructor of a script class (it runs the C# field initialisers and ctor body).
pub type ScriptFactory = fn() -> ScriptInstance;

/// Lookup only (never iterated), so a std HashMap is fine here.
fn table() -> &'static RwLock<HashMap<String, ScriptFactory>> {
    static TABLE: OnceLock<RwLock<HashMap<String, ScriptFactory>>> = OnceLock::new();
    TABLE.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Registers the script class `full_name` (namespace + class name, case-sensitive, as C#
/// `Assembly.GetType(name)` matches it). A second registration of the same name replaces the first.
pub fn register(full_name: &str, factory: ScriptFactory) {
    table().write().unwrap().insert(full_name.to_string(), factory);
}

/// True when `full_name` is registered.
pub fn is_registered(full_name: &str) -> bool {
    table().read().unwrap().contains_key(full_name)
}

/// C#: Game.Base/ScriptMgr.cs:122 `static object CreateInstance(string name)`.
///
/// `Assembly.GetType(name)` throws `ArgumentNullException` for a null name and `ArgumentException`
/// for an empty one (checked on .NET: the script assemblies are always loaded in Road, so the loop
/// body runs); an unknown name gives null (`None`), and the callers fall back to the `Simple*`
/// default.
pub fn create_instance(name: Option<&str>) -> Option<ScriptInstance> {
    let name = match name {
        None => panic!("ArgumentNullException: Value cannot be null. (Parameter 'name')"),
        Some(n) => n,
    };
    if name.is_empty() {
        panic!("ArgumentException: The value cannot be an empty string. (Parameter 'name')");
    }
    // Copy the fn pointer out of the lock before running the script's constructor.
    let factory = table().read().unwrap().get(name).copied();
    factory.map(|f| f())
}
