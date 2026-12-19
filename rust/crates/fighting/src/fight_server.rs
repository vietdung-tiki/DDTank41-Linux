//! C#: Fighting.Server/FightServer.cs `Start()`: the managers, in FightServer.Start's order.
//! The socket, the threads and the console are in [`crate::net`] / `bin/fighting.rs`.

use std::path::Path;

use ddt_core::lang::Language;
use game_logic::mgr::bussiness;
use game_logic::prelude::*;
use game_logic::pvp_game::{PvpStatics, PVP_STATICS};

use crate::games::game_mgr;
use crate::rooms::proxy_room_mgr;

/// C#: FightServer.cs:80 `InitComponent`: logs `<text>: True|False`.
pub fn init_component(ok: bool, text: &str) -> anyhow::Result<()> {
    tracing::info!("{text}: {}", if ok { "True" } else { "False" });
    if !ok {
        anyhow::bail!("{text}: False");
    }
    Ok(())
}

/// C#: Bussiness/LanguageMgr.cs:27 `Setup("")` -> `Load(path)`: true with >= 1 entry.
pub fn language_setup(path: &str) -> bool {
    let lang = Language::load(Path::new(path));
    if lang.is_empty() {
        return false;
    }
    LanguageMgr::setup(lang);
    true
}

/// C#: Game.Logic/NPCInfoMgr.cs:30 `Init`. NPCs are PVE only (not ported); the loader's query is
/// still made, and C# returns true even when empty.
fn npc_info_mgr_init() -> bool {
    let _ = game_logic::mgr::read_proc(bussiness::CROSS_DB, "SP_NPC_Info_All");
    true
}

/// `int.Parse(AppSettings[key])` of PVPGame's static readonly fields.
fn app_int(key: &str) -> i32 {
    let v = bussiness::app_setting(key).unwrap_or_else(|| panic!("TypeInitializationException: PVPGame: appSettings \"{key}\" missing"));
    v.trim().parse::<i32>().unwrap_or_else(|_| panic!("TypeInitializationException: PVPGame: appSettings \"{key}\" = {v:?}"))
}

/// C#: Game.Logic/PVPGame.cs:24-52, the type initializer (two draws for LeagueMoney_*: they
/// consume the stream before the replay's seeding point, like the C# harness forces them).
pub fn pvp_game_type_init() {
    let s = PvpStatics {
        MONEY_MIN_RATE_LOSE: app_int("MONEY_MIN_RATE_LOSE"),
        MONEY_MAX_RATE_LOSE: app_int("MONEY_MAX_RATE_LOSE"),
        MONEY_MIN_RATE_WIN: app_int("MONEY_MIN_RATE_WIN"),
        MONEY_MAX_RATE_WIN: app_int("MONEY_MAX_RATE_WIN"),
        EXP_MIN_RATE_LOSE: app_int("EXP_MIN_RATE_LOSE"),
        EXP_MAX_RATE_LOSE: app_int("EXP_MAX_RATE_LOSE"),
        EXP_MIN_RATE_WIN: app_int("EXP_MIN_RATE_WIN"),
        EXP_MAX_RATE_WIN: app_int("EXP_MAX_RATE_WIN"),
        GIFT_MIN_RATE_LOSE: app_int("GIFT_MIN_RATE_LOSE"),
        GIFT_MAX_RATE_LOSE: app_int("GIFT_MAX_RATE_LOSE"),
        GIFT_MIN_RATE_WIN: app_int("GIFT_MIN_RATE_WIN"),
        GIFT_MAX_RATE_WIN: app_int("GIFT_MAX_RATE_WIN"),
        GP_RATE: app_int("GP_RATE") as f64,
        LeagueMoney_Lose: rnd::next_range(1, app_int("LeagueMoney_Lose")),
        LeagueMoney_Win: rnd::next_range(3, app_int("LeagueMoney_Win")),
    };
    let _ = PVP_STATICS.set(s);
}

/// C#: FightServer.cs:147-195, from StartScriptComponents to `GameEventMgr.Notify(ScriptEvent.Loaded)`.
/// The database and AppSettings must be installed (`crate::db::install`) and the working
/// directory must hold `map/`, `bomb/` and the language file.
pub fn init_managers() -> anyhow::Result<()> {
    // StartScriptComponents: registers the global event handlers; the only ones that matter
    // (CommandMgr/SpellMgr on ScriptLoaded) are static tables in game-logic.
    tracing::info!("Registering global event handlers: true");
    init_component(true, "Script components")?;
    init_component(proxy_room_mgr::setup(), "RoomMgr.Setup")?;
    init_component(game_mgr::setup(0, 4), "GameMgr.Setup")?;
    init_component(MapMgr::init(), "MapMgr Init")?;
    init_component(ItemMgr::init(), "ItemMgr Init")?;
    init_component(PropItemMgr::init(), "PropItemMgr Init")?;
    init_component(BallMgr::init(), "BallMgr Init")?;
    init_component(BallConfigMgr::init(), "BallConfigMgr Init")?;
    init_component(DropMgr::init(), "DropMgr Init")?;
    init_component(npc_info_mgr_init(), "NPCInfoMgr Init")?;
    init_component(WindMgr::init(), "WindMgr Init")?;
    // Not loaded (as in C# Fighting): with the 51 pet skill effects of PetMgr::init_game_need_pet_skill in
    // START_LOADING the phone client never finished loading a battle (19/12); kept empty until that is understood.
    let lang_path = bussiness::app_setting("LanguagePath").unwrap_or_default();
    init_component(language_setup(&lang_path), "LanguageMgr Init")?;
    // GameEventMgr.Notify(ScriptEvent.Loaded): CommandMgr / SpellMgr tables are static.
    Ok(())
}

/// The type initializers the C# harness forces before the seeding point (fight-harness.md 3.3):
/// PVPGame's statics and ProxyRoomMgr.AUTO_BOT_WAIT_TICKS. Production runs them lazily in C#;
/// running them at startup is equivalent (they only read AppSettings and draw two numbers).
pub fn run_type_initializers() {
    if game_logic::try_catch(pvp_game_type_init).is_none() {
        tracing::error!("PVPGame type initializer failed (missing appSettings): every battle will fail");
    }
    let _ = proxy_room_mgr::auto_bot_wait_ticks();
}
