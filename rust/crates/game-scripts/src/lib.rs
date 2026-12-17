//! C#: Game.Server/GameServerScript/AI — the dungeon scripts (game controls, mission controls, NPC
//! brains) that C# compiles into a script assembly and creates by reflection from the class names
//! stored in the DB (`pve_info.*GameScript`, `mission_info.Script`, `npc_info.Script`).
//!
//! Each script is registered under its full C# class name with
//! [`game_logic::ai::script_mgr::register`]; [`register_all`] must run before any PvE game is
//! created (Road calls it at startup). Scripts are added dungeon by dungeon (phase 7); a class
//! that is not registered falls back to the `Simple*` default for game / NPC scripts, and a
//! missing mission script panics in PrepareNewSession like C#'s `ScriptMgr.CreateInstance`
//! returning null there.
//!
//! Ported so far: FightLab 1001 "Cách đánh góc 20" (all three hard levels) and the NPC brain it uses.

pub mod ai;

use game_logic::ai::script_mgr::register;

/// Registers every ported script class under its C# full name.
pub fn register_all() {
    // FightLab 1001 "Cách đánh góc 20"
    register("GameServerScript.AI.Game.FightLabTwentySimple", ai::game::fight_lab_twenty::simple);
    register("GameServerScript.AI.Game.FightLabTwentyNormal", ai::game::fight_lab_twenty::normal);
    register("GameServerScript.AI.Game.FightLabTwentyHard", ai::game::fight_lab_twenty::hard);
    register("GameServerScript.AI.Messions.FLSS102", ai::messions::fl_twenty::flss102);
    register("GameServerScript.AI.Messions.FLNS112", ai::messions::fl_twenty::flns112);
    register("GameServerScript.AI.Messions.FLHS122", ai::messions::fl_twenty::flhs122);
    register("GameServerScript.AI.NPC.NullAi", ai::npc::null_ai::create);
}

/// The class names [`register_all`] registers (for tests and startup logs).
pub const REGISTERED: &[&str] = &[
    "GameServerScript.AI.Game.FightLabTwentySimple",
    "GameServerScript.AI.Game.FightLabTwentyNormal",
    "GameServerScript.AI.Game.FightLabTwentyHard",
    "GameServerScript.AI.Messions.FLSS102",
    "GameServerScript.AI.Messions.FLNS112",
    "GameServerScript.AI.Messions.FLHS122",
    "GameServerScript.AI.NPC.NullAi",
];
