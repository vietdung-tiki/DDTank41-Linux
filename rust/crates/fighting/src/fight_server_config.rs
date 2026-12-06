//! C#: Fighting.Server/FightServerConfig.cs (`Load()`, the path ConsoleStart uses: no defaults).

use ddt_core::AppSettings;

/// C#: FightServerConfig.cs:9
#[derive(Clone, Debug)]
pub struct FightServerConfig {
    pub log_config_file: Option<String>,
    pub ip: Option<String>,
    pub server_name: Option<String>,
    pub port: i32,
    pub script_assemblies: Option<String>,
    /// C#: :55 bug kept: ScriptCompilationTarget = AppSettings["ScriptAssemblies"]
    pub script_compilation_target: Option<String>,
    pub zone_id: i32,
}

/// `int.Parse(s)`: ArgumentNullException for null, FormatException otherwise.
fn int_parse(key: &str, v: Option<&str>) -> anyhow::Result<i32> {
    match v {
        None => anyhow::bail!("Value cannot be null. (Parameter 's') [appSettings \"{key}\"]"),
        Some(s) => s.trim().parse::<i32>().map_err(|_| anyhow::anyhow!("The input string '{s}' was not in a correct format. [appSettings \"{key}\"]")),
    }
}

impl FightServerConfig {
    /// C#: FightServerConfig.cs:48
    pub fn load(s: &AppSettings) -> anyhow::Result<FightServerConfig> {
        let raw = |k: &str| s.raw(k).map(str::to_string);
        Ok(FightServerConfig {
            log_config_file: raw("Logconfig"),
            ip: raw("Ip"),
            server_name: raw("ServerName"),
            port: int_parse("Port", s.raw("Port"))?,
            script_assemblies: raw("ScriptAssemblies"),
            script_compilation_target: raw("ScriptAssemblies"),
            zone_id: int_parse("ServerID", s.raw("ServerID"))?,
        })
    }
}
