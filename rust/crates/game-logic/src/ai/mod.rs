//! C#: Game.Logic/AI (the script base classes) + the script registry that replaces
//! `ScriptMgr.CreateInstance(fullName)` (Game.Base/ScriptMgr.cs:122).
//!
//! C# scripts (GameServerScript/AI: NPC brains, mission controls, game controls) are classes that
//! derive from `ABrain` / `AMissionControl` / `APVEGameControl` and are created by reflection from a
//! class name stored in the DB (`NpcInfo.Script`, `PveInfo.*GameScript`, `MissionInfo.Script`).
//! In Rust:
//!
//! - each base class is a trait whose provided methods are the C# base bodies (all empty or
//!   constant), so a script overrides only what the C# script overrides. The C# bases are empty, so
//!   a script's `base.OnX()` is a no-op (and `base.CanGameOver()` = `true`, `base.UpdateUIData()` /
//!   `base.CalculateScoreGrade(s)` = `0`).
//! - the two back references of a script (`Game`, `Body`) are `Weak`s in a data struct embedded by
//!   the script ([`ABrainData`], [`AMissionControlData`], [`APVEGameControlData`]): the game owns
//!   its scripts (game AI, mission AI) and every NPC owns its brain, so a strong back reference
//!   would be a cycle.
//! - a script that needs `this` (to queue `LivingCallBack`s, subscribe events, ...) keeps its own
//!   `me: Weak<Self>` and is built with `Rc::new_cyclic` in its factory.
//! - [`script_mgr`] is a global `class full name -> factory` table, filled at startup by the server
//!   (later by a scripts crate) with [`script_mgr::register`].
//! - the `Simple*` defaults (`SimpleBrain.Simple`, ...) are C# static singletons shared by every
//!   game: here one per thread (the game thread), see [`npc::simple_brain`].

pub mod a_brain;
pub mod a_mission_control;
pub mod apve_game_control;
pub mod game;
pub mod mission;
pub mod npc;
pub mod script_mgr;

pub use a_brain::{ABrain, ABrainData};
pub use a_mission_control::{AMissionControl, AMissionControlData};
pub use apve_game_control::{APVEGameControl, APVEGameControlData};
pub use game::simple_pve_game_control::SimplePVEGameControl;
pub use mission::simple_mission_control::SimpleMissionControl;
pub use npc::simple_brain::SimpleBrain;
pub use script_mgr::{ScriptFactory, ScriptInstance};
