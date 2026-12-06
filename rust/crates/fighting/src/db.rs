//! The database hook game-logic expects (`game_logic::mgr::bussiness::set_db`; the managers'
//! loaders read through it too): ddt-core's async [`Db`] driven by a dedicated tokio runtime.

use std::sync::Arc;

use ddt_core::db::{Db, DbName, ProcResult, P};
use ddt_core::AppSettings;
use game_logic::mgr::bussiness::{self, BattleDb};

/// `Sql_DbObject` over MariaDB: each call is `block_on` on a private runtime, so the synchronous
/// battle code (core thread, never inside a tokio runtime) can call stored procedures.
pub struct FightDb {
    rt: tokio::runtime::Runtime,
    db: Db,
}

impl FightDb {
    pub fn new(settings: &AppSettings) -> anyhow::Result<FightDb> {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("fight-db").enable_all().build()?;
        let db = rt.block_on(async { Db::new(settings) })?;
        Ok(FightDb { rt, db })
    }
}

impl BattleDb for FightDb {
    fn call(&self, db: DbName, procedure: &str, params: &[(&str, P)]) -> anyhow::Result<ProcResult> {
        self.rt.block_on(self.db.call(db, procedure, params))
    }
}

/// Installs the database (managers + direct battle calls) and the AppSettings game-logic reads.
pub fn install(settings: &AppSettings) -> anyhow::Result<()> {
    let db = FightDb::new(settings)?;
    bussiness::set_db(Arc::new(db));
    install_app_settings(settings);
    Ok(())
}

/// `ConfigurationManager.AppSettings` for game-logic (PVPGame statics, DoubleEvent, ...).
pub fn install_app_settings(settings: &AppSettings) {
    bussiness::set_app_settings(settings.entries().map(|(k, v)| (k.to_string(), v.to_string())).collect());
}
