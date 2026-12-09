//! Game.Server/GameServerConfig.cs: the members phase 1 reads, with the [ConfigProperty] defaults.

use ddt_core::AppSettings;

#[derive(Debug, Clone)]
pub struct GameServerConfig {
    pub ip: String,
    pub port: u16,
    pub login_server_ip: String,
    pub login_server_port: u16,
    pub server_id: i32,
    pub server_name: String,
    pub area_id: i32,
    pub zone_id: i32,
    pub private_key: String,
    pub ping_check_interval: u64,
    pub db_save_interval: u64,
}

fn int(s: &AppSettings, k: &str, d: i64) -> i64 {
    s.raw(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d)
}

impl GameServerConfig {
    pub fn load(s: &AppSettings) -> Self {
        GameServerConfig {
            ip: s.get("IP", "127.0.0.1"),
            port: int(s, "Port", 9500) as u16,
            login_server_ip: s.get("LoginServerIp", "127.0.0.1"),
            login_server_port: int(s, "LoginServerPort", 9202) as u16,
            server_id: int(s, "ServerID", 4) as i32,
            server_name: s.get("ServerName", "7Road"),
            area_id: int(s, "AreaID", 4) as i32,
            zone_id: int(s, "ZoneId", 4) as i32,
            private_key: s.get("PrivateKey", ""),
            ping_check_interval: int(s, "PingCheckInterval", 5).max(1) as u64,
            db_save_interval: int(s, "DBAutosaveInterval", 5).max(1) as u64,
        }
    }
}
