//! C#: Bussiness/GameProperties.cs (only the settings the battle code reads).
//!
//! C# keeps them in static fields loaded from the DB (`[ConfigProperty(key, desc, default)]`).

use std::sync::RwLock;

/// The battle-relevant GameProperties values (defaults = the ConfigProperty defaults).
#[derive(Clone, Debug)]
pub struct GameProperties {
    /// C#: GameProperties.cs:89 BotMatchIgnoreAimTime (default false)
    pub bot_match_ignore_aim_time: bool,
    /// C#: GameProperties.cs:255 GoldTimeStart (default "01:00:00")
    pub gold_time_start: String,
    /// C#: GameProperties.cs:258 GoldTimeEnd (default "23:59:00")
    pub gold_time_end: String,
    /// C#: GameProperties.cs:291 TimeX2 (default 2)
    pub time_x2: i32,
}

impl Default for GameProperties {
    fn default() -> Self {
        GameProperties {
            bot_match_ignore_aim_time: false,
            gold_time_start: "01:00:00".to_string(),
            gold_time_end: "23:59:00".to_string(),
            time_x2: 2,
        }
    }
}

static PROPS: RwLock<Option<GameProperties>> = RwLock::new(None);

impl GameProperties {
    /// The current values (the defaults until `refresh`/`set` ran).
    pub fn get() -> GameProperties {
        PROPS.read().unwrap().clone().unwrap_or_default()
    }
    /// Installs values loaded by the server (or a test harness).
    pub fn set(props: GameProperties) {
        *PROPS.write().unwrap() = Some(props);
    }
    /// C#: GameProperties.cs:361 `Refresh()` (reloads from the DB)
    pub fn refresh() {
        // Load(typeof(GameProperties)) reads every [ConfigProperty] through
        // ServiceBussiness.GetServerPropertyByKey (SP_Server_Config_Single); a missing key keeps the
        // default and is written back (SP_Server_Config_Update). Only the battle's keys are kept here.
        fn load_property(key: &str, default: &str) -> Option<String> {
            use super::bussiness::{self, P};
            let mut property: Option<String> = None;
            match bussiness::call(bussiness::PLAYER_DB, "SP_Server_Config_Single", &[("@Key", P::Str(key.to_string()))]) {
                Ok(res) => {
                    for r in res.rows() {
                        property = Some(r.str("Value"));
                    }
                }
                Err(e) => tracing::error!("GetServerConfig: {e:#}"),
            }
            if property.is_none() {
                property = Some(default.to_string());
                if let Err(e) = bussiness::call(
                    bussiness::PLAYER_DB,
                    "SP_Server_Config_Update",
                    &[("@Key", P::Str(key.to_string())), ("@Value", P::Str(default.to_string()))],
                ) {
                    tracing::error!("Exception in GameProperties Save: {e:#}");
                }
            }
            property
        }
        let mut p = GameProperties::get();
        // Convert.ChangeType(value, typeof(bool/int/string)); a failed conversion returns null, which
        // FieldInfo.SetValue stores as the type's default (false / 0)
        if let Some(v) = load_property("BotMatchIgnoreAimTime", "False") {
            p.bot_match_ignore_aim_time = match v.trim().to_ascii_lowercase().as_str() {
                "true" => true,
                _ => false,
            };
        }
        if let Some(v) = load_property("GoldTimeStart", "01:00:00") {
            p.gold_time_start = v;
        }
        if let Some(v) = load_property("GoldTimeEnd", "23:59:00") {
            p.gold_time_end = v;
        }
        if let Some(v) = load_property("TimeX2", "2") {
            p.time_x2 = v.trim().parse::<i32>().unwrap_or(0);
        }
        GameProperties::set(p);
    }
}
