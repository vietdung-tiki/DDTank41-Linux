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
        todo!("C#: Bussiness/GameProperties.cs:361")
    }
}
