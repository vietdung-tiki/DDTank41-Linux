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
    pub zone_name: String,
    pub max_room_count: i32,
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
            zone_name: s.get("ZoneName", ""),
            max_room_count: int(s, "MaxRoomCount", 1000) as i32,
            private_key: s.get("PrivateKey", ""),
            ping_check_interval: int(s, "PingCheckInterval", 5).max(1) as u64,
            db_save_interval: int(s, "DBAutosaveInterval", 5).max(1) as u64,
        }
    }
}

impl GameServerConfig {
    /// GameServerConfig.Load: ServiceBussiness.GetServiceSingle(ServerID) (SP_Service_Single)
    /// overrides ServerName, MaxRoomCount, ZoneId and ZoneName.
    pub async fn load_service_single(&mut self, db: &ddt_core::Db) {
        let r = db.call(ddt_core::DbName::Player, "SP_Service_Single", &[("@ID", self.server_id.into())]).await;
        match r.ok().and_then(|r| r.rows().first().cloned()) {
            Some(r) => {
                self.server_name = r.str("Name");
                self.max_room_count = r.i32("Room");
                self.zone_id = r.i32("ZoneId");
                self.zone_name = r.str("ZoneName");
            }
            None => tracing::error!("Can't find server config,server id {}", self.server_id),
        }
    }
}
