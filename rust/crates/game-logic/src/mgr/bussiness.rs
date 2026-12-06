//! The few DB calls the battle code makes directly (C# `new PlayerBussiness()` etc.), plus the
//! stored-procedure access the managers load through.
//!
//! game-logic is synchronous and has no runtime: the server installs a [`BattleDb`] (ddt-core's
//! async `Db` behind a `block_on`) with [`set_db`] and the AppSettings with [`set_app_settings`];
//! a replay harness installs its own frozen snapshot. Every C# `*Bussiness` method catches its
//! exceptions and returns what it read so far: [`call`] returns `Err` for those cases.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub use ddt_core::db::{DbName, ProcResult, P, R};

use crate::prelude::*;

/// Stored-procedure access (C# `Sql_DbObject.GetReader` / `RunProcedure`).
pub trait BattleDb: Send + Sync {
    /// Runs `procedure` on `db` with (C# parameter name, value) pairs, like ddt-core's `Db::call`.
    fn call(&self, db: DbName, procedure: &str, params: &[(&str, P)]) -> anyhow::Result<ProcResult>;
}

static DB: RwLock<Option<Arc<dyn BattleDb>>> = RwLock::new(None);
static APP_SETTINGS: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);

/// Installs the database the managers and the battle's direct DB calls use.
pub fn set_db(db: Arc<dyn BattleDb>) {
    *DB.write().unwrap() = Some(db);
}

/// Installs `ConfigurationManager.AppSettings` (key -> value). Keys are matched
/// case-insensitively, like .NET's AppSettings.
pub fn set_app_settings(settings: HashMap<String, String>) {
    let lower = settings.into_iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
    *APP_SETTINGS.write().unwrap() = Some(lower);
}

/// Runs a stored procedure (Err when it fails or no database is installed: the C# caller's catch).
pub fn call(db: DbName, procedure: &str, params: &[(&str, P)]) -> anyhow::Result<ProcResult> {
    let d = DB.read().unwrap().clone();
    match d {
        Some(d) => d.call(db, procedure, params),
        None => Err(anyhow::anyhow!("no database installed (bussiness::set_db)")),
    }
}

/// `BaseBussiness` connection (conString: the player database).
pub const PLAYER_DB: DbName = DbName::Player;
/// `BaseCrossBussiness` connection (crosszoneString: ProduceBussiness and the other template data).
pub const CROSS_DB: DbName = DbName::Game;

/// The rows of a reader loop `while (reader.Read()) list.Add(Init(reader));` inside a
/// try/catch that logs and keeps the rows read so far.
pub fn read_all<T>(db: DbName, procedure: &str, params: &[(&str, P)], init: impl Fn(&R) -> T) -> Vec<T> {
    match call(db, procedure, params) {
        Ok(res) => res.rows().iter().map(init).collect(),
        Err(e) => {
            tracing::error!("{procedure}: {e:#}");
            Vec::new()
        }
    }
}

/// C#: PlayerBussiness.Get_Suit_Manager(userid) (Bussiness/PlayerBussiness.cs:7399; called from
/// Living.cs:2028, PVPGame.cs:719)
pub fn get_suit_manager(user_id: i32) -> SuitManager {
    let mut items = SuitManager::default();
    match call(PLAYER_DB, "SP_Suit_Manager_GET", &[("@UserID", P::from(user_id))]) {
        Ok(res) => {
            for r in res.rows() {
                items.user_id = r.i32("UserID");
                items.kill_list = r.str("Kill_List");
            }
        }
        Err(e) => tracing::error!("Init: {e:#}"),
    }
    items
}

/// C#: ConsortiaBussiness.ConsortiaRichAdd(consortiaId, ref riches) = the overload with
/// (type 0, username "") (Bussiness/ConsortiaBussiness.cs:584/589; called from PVPGame.cs:509)
pub fn consortia_rich_add(consortia_id: i32, riches: &mut i32) -> bool {
    let mut flag = false;
    let params = [
        ("@ConsortiaID", P::from(consortia_id)),
        ("@Riches", P::from(*riches)),
        ("@Type", P::from(0)),
        ("@UserName", P::Str(String::new())),
    ];
    match call(PLAYER_DB, "SP_Consortia_Riches_Add", &params) {
        Ok(res) => {
            // riches = (int)sqlParameters[1].Value; flag = (int)@Result == 0 (a NULL throws: caught)
            match (res.out_i32("Riches"), res.ret()) {
                (Some(r), Some(ret)) => {
                    *riches = r;
                    flag = ret == 0;
                }
                (Some(r), None) => {
                    *riches = r;
                }
                _ => {}
            }
        }
        Err(e) => tracing::error!("ConsortiaRichAdd: {e:#}"),
    }
    flag
}

/// C#: `ConfigurationManager.AppSettings[key]` (PVPGame statics, "DoubleEvent"); null when absent.
pub fn app_setting(key: &str) -> Option<String> {
    APP_SETTINGS.read().unwrap().as_ref().and_then(|s| s.get(&key.to_ascii_lowercase()).cloned())
}
