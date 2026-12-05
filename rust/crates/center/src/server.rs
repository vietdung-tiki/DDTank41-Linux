//! Center.Server: the state the game servers (Road) share through Center, and the packets they
//! exchange with it (ServerClient.OnRecvPacket, CenterServer.Send*). LoginMgr, ServerMgr,
//! WorldMgr, ConsortiaBossMgr and MacroDropMgr live in `State`, under one lock.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use chrono::{Local, NaiveDateTime};
use ddt_core::lang::Language;
use ddt_core::packet::Packet;
use ddt_core::{AppSettings, Db, DbName};
use indexmap::IndexMap;
use parking_lot::Mutex;
use rsa::RsaPrivateKey;
use tokio::sync::mpsc::UnboundedSender;

pub const EDITION: &str = "2612558";

/// ePlayerState.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerState {
    NotLogin = 0,
    Logining = 1,
    Play = 2,
}

pub struct Player {
    pub id: i32,
    pub name: String,
    pub password: String,
    pub is_first: bool,
    /// DateTime.Now.Ticks (100 ns units).
    pub last_time: i64,
    pub state: PlayerState,
    /// Connection id of the game server the player is on (CurrentServer).
    pub server: Option<u64>,
}

/// ServerInfo (SP_Service_List).
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ServerInfo {
    pub id: i32,
    pub ip: String,
    pub name: String,
    pub online: i32,
    pub port: i32,
    pub room: i32,
    pub state: i32,
    pub total: i32,
    pub must_level: i32,
    pub lowest_level: i32,
}

#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct RankingPerson {
    pub id: i32,
    pub name: String,
    pub user_id: i32,
    pub total_damage: i32,
    pub damage: i32,
    pub honor: i32,
}

/// The ConsortiaInfo fields the guild boss uses.
#[derive(Clone, Debug)]
pub struct Consortia {
    pub consortia_id: i32,
    pub chairman_id: i32,
    pub boss_state: i32,
    pub end_time: NaiveDateTime,
    pub extend_available_num: i32,
    pub call_boss_level: i32,
    pub level: i32,
    pub smith_level: i32,
    pub store_level: i32,
    pub skill_level: i32,
    pub riches: i32,
    pub last_open_boss: NaiveDateTime,
    pub max_blood: i64,
    pub total_all_member_dame: i64,
    pub is_boss_die: bool,
    pub is_send_award: bool,
    pub send_to_client: bool,
    pub rank_list: Option<IndexMap<String, RankingPerson>>,
}

pub struct DropInfo {
    pub id: i32,
    pub time: i32,
    pub count: i32,
    pub max_count: i32,
}

/// WorldMgr (world boss) fields Center still uses.
pub struct World {
    pub current_blood: i32,
    pub fight_over: bool,
    pub room_close: bool,
    pub rank: IndexMap<String, RankingPerson>,
    pub notices: Vec<String>,
}

pub const MAX_BLOOD: i32 = i32::MAX;

#[derive(Default)]
pub struct State {
    pub players: IndexMap<i32, Player>,
    pub servers: Vec<ServerInfo>,
    pub consortia: IndexMap<i32, Consortia>,
    pub world: Option<World>,
    pub drops: Vec<DropInfo>,
    pub drop_counter: i64,
    pub reg_count: i32,
    pub time_checking_award: i32,
}

/// One game server connection (ServerClient).
pub struct Client {
    pub id: u64,
    pub peer: String,
    tx: UnboundedSender<Vec<u8>>,
    /// ServerClient.Info: the id of the ServerInfo it logged in as.
    pub server_id: Mutex<Option<i32>>,
    pub need_sync_macro_drop: AtomicBool,
    /// BaseClient.Strict: a bad packet before the login closes the connection.
    pub strict: AtomicBool,
    pub rsa: Mutex<Option<RsaPrivateKey>>,
    pub closed: AtomicBool,
}

impl Client {
    pub fn new(id: u64, peer: String, tx: UnboundedSender<Vec<u8>>) -> Self {
        Client {
            id,
            peer,
            tx,
            server_id: Mutex::new(None),
            need_sync_macro_drop: AtomicBool::new(false),
            strict: AtomicBool::new(true),
            rsa: Mutex::new(None),
            closed: AtomicBool::new(false),
        }
    }

    pub fn send(&self, pkg: &mut Packet) {
        if !self.closed.load(Ordering::Relaxed) {
            let _ = self.tx.send(pkg.to_bytes());
        }
    }

    pub fn send_bytes(&self, bytes: Vec<u8>) {
        if !self.closed.load(Ordering::Relaxed) {
            let _ = self.tx.send(bytes);
        }
    }
}

pub struct Center {
    pub db: Db,
    pub settings: Mutex<AppSettings>,
    pub files: Vec<PathBuf>,
    pub base: PathBuf,
    pub lang: Language,
    pub state: Mutex<State>,
    pub clients: Mutex<Vec<Arc<Client>>>,
    pub next_client: AtomicU64,
    pub aas: AtomicBool,
    pub daily_award: AtomicBool,
    /// GameProperties.Cess (auction tax).
    pub cess: Mutex<f64>,
}

pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// DateTime.Ticks.
pub fn ticks(t: NaiveDateTime) -> i64 {
    let base = chrono::NaiveDate::from_ymd_opt(1, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap();
    (t - base).num_microseconds().unwrap_or(0) * 10
}

impl Center {
    pub fn setting(&self, key: &str, default: &str) -> String {
        self.settings.lock().get(key, default)
    }

    pub fn setting_i64(&self, key: &str, default: i64) -> i64 {
        self.settings.lock().get_i64(key, default)
    }

    /// CenterServer.LoadConfig: bool.Parse of "AAS" and "DailyAwardState".
    pub fn load_config(&self) {
        let parse = |k: &str| self.setting(k, "false").trim().eq_ignore_ascii_case("true");
        self.aas.store(parse("AAS"), Ordering::Relaxed);
        self.daily_award.store(parse("DailyAwardState"), Ordering::Relaxed);
    }

    /// Re-reads the settings files (CenterServerConfig.Refresh).
    pub fn reload_settings(&self) {
        match AppSettings::load(&self.files) {
            Ok(s) => *self.settings.lock() = s,
            Err(e) => tracing::error!("Reload settings: {e}"),
        }
    }

    pub fn all_clients(&self) -> Vec<Arc<Client>> {
        self.clients.lock().clone()
    }

    pub fn client(&self, id: u64) -> Option<Arc<Client>> {
        self.clients.lock().iter().find(|c| c.id == id).cloned()
    }

    /// SendToALL(pkg, except).
    pub fn send_to_all(&self, pkg: &mut Packet, except: Option<u64>) {
        let bytes = pkg.to_bytes();
        for c in self.all_clients() {
            if Some(c.id) != except {
                c.send_bytes(bytes.clone());
            }
        }
    }

    fn player_client(&self, player_id: i32) -> Option<Arc<Client>> {
        let sid = self.state.lock().players.get(&player_id).and_then(|p| p.server);
        sid.and_then(|id| self.client(id))
    }

    // ------------------------------------------------------------------ GameProperties, ServerMgr

    async fn server_property(&self, key: &str) -> Option<String> {
        let r = self.db.call(DbName::Player, "SP_Server_Config_Single", &[("@Key", key.into())]).await.ok()?;
        r.rows().first().map(|row| row.str("Value"))
    }

    /// GameProperties.Refresh, for the two values Center uses.
    pub async fn refresh_game_properties(&self) -> String {
        if let Some(c) = self.server_property("Cess").await.and_then(|v| v.trim().parse::<f64>().ok()) {
            *self.cess.lock() = c;
        }
        self.server_property("Edition").await.unwrap_or_else(|| EDITION.to_string())
    }

    async fn load_server_list(&self) -> anyhow::Result<Vec<ServerInfo>> {
        let r = self.db.call(DbName::Player, "SP_Service_List", &[]).await?;
        Ok(r.rows()
            .iter()
            .map(|row| ServerInfo {
                id: row.i32("ID"),
                ip: row.str("IP"),
                name: row.str("Name"),
                online: row.i32("Online"),
                port: row.i32("Port"),
                room: row.i32("Room"),
                state: row.i32("State"),
                total: row.i32("Total"),
                must_level: row.i32("MustLevel"),
                lowest_level: row.i32("LowestLevel"),
            })
            .collect())
    }

    /// ServerMgr.Start.
    pub async fn start_server_list(&self) -> bool {
        match self.load_server_list().await {
            Ok(list) => {
                let mut st = self.state.lock();
                for mut s in list {
                    s.state = 1;
                    s.online = 0;
                    st.servers.push(s);
                }
                tracing::info!("Load server list from db.");
                true
            }
            Err(e) => {
                tracing::error!("Load server list from db failed:{e}");
                false
            }
        }
    }

    /// ServerMgr.ReLoadServerList.
    pub async fn reload_server_list(&self) -> bool {
        match self.load_server_list().await {
            Ok(list) => {
                let mut st = self.state.lock();
                for mut s in list {
                    if let Some(cur) = st.servers.iter_mut().find(|x| x.id == s.id) {
                        *cur = s;
                    } else {
                        s.state = 1;
                        s.online = 0;
                        st.servers.push(s);
                    }
                }
                tracing::info!("ReLoad server list from db.");
                true
            }
            Err(e) => {
                tracing::error!("ReLoad server list from db failed:{e}");
                false
            }
        }
    }

    /// ServerMgr.SaveToDatabase.
    pub async fn save_servers(&self) {
        let servers = self.state.lock().servers.clone();
        for s in servers {
            if let Err(e) = self
                .db
                .call(DbName::Player, "SP_Service_Update", &[("@ID", s.id.into()), ("@Online", s.online.into()), ("@State", s.state.into())])
                .await
            {
                tracing::error!("Save server state: {e}");
            }
        }
    }

    // ------------------------------------------------------------------ WorldMgr, MacroDropMgr

    /// WorldMgr.Start: the system notices (SystemNoticePath, relative to the program folder).
    pub fn start_world(&self) -> bool {
        let path = self.base.join(self.setting("SystemNoticePath", ""));
        let mut notices = Vec::new();
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let mut r = quick_xml::Reader::from_str(text.trim_start_matches('\u{feff}'));
                let mut depth = 0;
                loop {
                    match r.read_event() {
                        Ok(quick_xml::events::Event::Start(_)) => depth += 1,
                        Ok(quick_xml::events::Event::End(_)) => depth -= 1,
                        Ok(quick_xml::events::Event::Empty(e)) if depth == 1 => {
                            let get = |n: &str| {
                                e.attributes().flatten().find(|a| a.key.as_ref() == n.as_bytes()).and_then(|a| a.unescape_value().ok().map(|v| v.into_owned()))
                            };
                            if get("id").and_then(|v| v.parse::<i32>().ok()).is_some() {
                                if let Some(n) = get("notice") {
                                    notices.push(n);
                                }
                            }
                        }
                        Ok(quick_xml::events::Event::Eof) | Err(_) => break,
                        _ => {}
                    }
                }
            }
            Err(_) => tracing::error!("SystemNotice file : {} not found !", path.display()),
        }
        tracing::info!("Total {} syterm notice loaded.", notices.len());
        self.state.lock().world = Some(World { current_blood: MAX_BLOOD, fight_over: true, room_close: true, rank: IndexMap::new(), notices });
        true
    }

    /// MacroDropMgr.Init: macrodrop/macroDrop.ini sections 1, 2, ... (TemplateId, Time, Count).
    pub fn init_macro_drop(&self) -> bool {
        let path = self.base.join("macrodrop").join("macroDrop.ini");
        let mut drops = Vec::new();
        if let Ok(text) = std::fs::read_to_string(&path) {
            let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
            let mut cur: Option<String> = None;
            for line in text.lines() {
                let line = line.trim().trim_start_matches('\u{feff}');
                if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                    continue;
                }
                if line.starts_with('[') && line.ends_with(']') {
                    let name = line[1..line.len() - 1].trim().to_ascii_lowercase();
                    sections.entry(name.clone()).or_default();
                    cur = Some(name);
                } else if let (Some(c), Some((k, v))) = (&cur, line.split_once('=')) {
                    sections.get_mut(c).unwrap().insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
                }
            }
            let mut i = 1;
            while let Some(sec) = sections.get(&i.to_string()) {
                let get = |k: &str| sec.get(k).cloned().unwrap_or_default();
                if get("templateid").is_empty() {
                    break;
                }
                let n = |k: &str| get(k).parse::<i32>().unwrap_or(0);
                drops.push(DropInfo { id: n("templateid"), time: n("time"), count: n("count"), max_count: n("count") });
                i += 1;
            }
        }
        self.state.lock().drops = drops;
        true
    }

    /// MacroDropMgr.OnTimeEvent (every 5 minutes).
    pub fn macro_drop_tick(&self) {
        let pkg = {
            let mut st = self.state.lock();
            st.drop_counter += 1;
            let counter = st.drop_counter;
            if counter % 12 == 0 {
                for d in st.drops.iter_mut() {
                    if counter > d.time as i64 && d.time > 0 && counter % d.time as i64 == 0 {
                        d.count = d.max_count;
                    }
                }
            }
            let clients = self.all_clients();
            if clients.is_empty() || !clients.iter().all(|c| c.need_sync_macro_drop.load(Ordering::Relaxed)) {
                return;
            }
            let mut pkg = Packet::new(178);
            pkg.write_int(st.drops.len() as i32);
            for d in &st.drops {
                pkg.write_int(d.id);
                pkg.write_int(d.count);
                pkg.write_int(d.max_count);
            }
            pkg
        };
        let mut pkg = pkg;
        for c in self.all_clients() {
            c.need_sync_macro_drop.store(false, Ordering::Relaxed);
            c.send(&mut pkg);
        }
    }

    // ------------------------------------------------------------------ LoginMgr

    /// LoginMgr.CreatePlayer.
    pub fn create_player(&self, id: i32, name: &str, password: &str, is_first: bool) {
        let mut kick: Option<(u64, i32)> = None;
        {
            let mut st = self.state.lock();
            let mut p = Player { id, name: name.into(), password: password.into(), is_first, last_time: ticks(now()), state: PlayerState::NotLogin, server: None };
            if let Some(old) = st.players.get(&id) {
                p.state = old.state;
                p.server = old.server;
                kick = old.server.map(|s| (s, old.id));
                st.players.insert(id, p);
            } else {
                if let Some(old_id) = st.players.values().find(|x| x.name == name).map(|x| x.id) {
                    if let Some(old) = st.players.shift_remove(&old_id) {
                        kick = old.server.map(|s| (s, old.id));
                    }
                }
                st.players.insert(id, p);
            }
        }
        if let Some((sid, pid)) = kick {
            if let Some(c) = self.client(sid) {
                self.send_kitoff_user(&c, pid, None);
            }
        }
    }

    pub fn remove_player(&self, id: i32) {
        self.state.lock().players.shift_remove(&id);
    }

    #[allow(dead_code)]
    pub fn online_count(&self) -> usize {
        self.state.lock().players.values().filter(|p| p.state != PlayerState::NotLogin).count()
    }

    /// CenterServer.LoginLapseTimerProc. The C# compares ticks with interval * 10 * 1000 (one
    /// millisecond per minute of interval), so every player still NotLogin is dropped.
    pub fn login_lapse(&self) {
        let interval = self.setting_i64("LoginLapseInterval", 1);
        let t = ticks(now());
        let mut st = self.state.lock();
        let mut remove = Vec::new();
        for p in st.players.values_mut() {
            if p.state == PlayerState::NotLogin {
                if p.last_time + interval * 10 * 1000 < t {
                    remove.push(p.id);
                }
            } else {
                p.last_time = t;
            }
        }
        for id in remove {
            st.players.shift_remove(&id);
        }
    }

    // ------------------------------------------------------------------ packets to the servers

    /// SendKitoffUser(playerid[, msg]): code 2.
    pub fn send_kitoff_user(&self, c: &Client, player_id: i32, msg: Option<&str>) {
        let msg = msg.map(str::to_string).unwrap_or_else(|| self.lang.t("Center.Server.SendKitoffUser", &[]));
        let mut pkg = Packet::new(2);
        pkg.write_int(player_id);
        pkg.write_string(&msg);
        c.send(&mut pkg);
    }

    /// SendConfigState(): code 8 to every server.
    pub fn send_config_state(&self) {
        let mut pkg = Packet::new(8);
        pkg.write_bool(self.aas.load(Ordering::Relaxed));
        pkg.write_bool(self.daily_award.load(Ordering::Relaxed));
        self.send_to_all(&mut pkg, None);
    }

    /// SendSystemNotice: code 10.
    pub fn send_system_notice(&self, msg: &str) {
        let mut pkg = Packet::new(10);
        pkg.write_int(0);
        pkg.write_string(msg);
        self.send_to_all(&mut pkg, None);
    }

    #[allow(dead_code)]
    pub fn send_shutdown(&self) {
        self.send_to_all(&mut Packet::new(15), None);
    }

    /// StaticFunction.UpdateConfig("Center.Service.exe.config", ...) opens a file that does not
    /// exist next to the .NET 8 build, so it always fails: AASUpdateState and UpdateConfigState
    /// answer false and change nothing.
    pub fn update_config(&self, _name: &str, _value: bool) -> bool {
        false
    }

    pub fn send_aas(&self, state: bool) -> bool {
        if self.update_config("AAS", state) {
            self.aas.store(state, Ordering::Relaxed);
            let mut pkg = Packet::new(7);
            pkg.write_bool(state);
            self.send_to_all(&mut pkg, None);
            return true;
        }
        false
    }

    pub fn send_config_state_type(&self, ty: i32, state: bool) -> bool {
        let name = match ty {
            1 => "AAS",
            2 => "DailyAwardState",
            _ => return false,
        };
        if !self.update_config(name, state) {
            return false;
        }
        match ty {
            1 => self.aas.store(state, Ordering::Relaxed),
            _ => self.daily_award.store(state, Ordering::Relaxed),
        }
        self.send_config_state();
        true
    }

    /// NoticeServerUpdate / RateUpdate: the first client whose Info.ID matches; a client that has
    /// not logged in (Info null) before it throws, which the service turns into 2.
    fn find_server_client(&self, server_id: i32) -> Result<Option<Arc<Client>>, ()> {
        for c in self.all_clients() {
            match *c.server_id.lock() {
                None => return Err(()),
                Some(id) if id == server_id => return Ok(Some(c.clone())),
                _ => {}
            }
        }
        Ok(None)
    }

    pub fn notice_server_update(&self, server_id: i32, ty: i32) -> i32 {
        match self.find_server_client(server_id) {
            Err(()) => 2,
            Ok(Some(c)) => {
                let mut pkg = Packet::new(11);
                pkg.write_int(ty);
                c.send(&mut pkg);
                0
            }
            Ok(None) => 1,
        }
    }

    pub fn rate_update(&self, server_id: i32) -> i32 {
        match self.find_server_client(server_id) {
            Err(()) => 2,
            Ok(Some(c)) => {
                let mut pkg = Packet::new(177);
                pkg.write_int(server_id);
                c.send(&mut pkg);
                0
            }
            Ok(None) => 1,
        }
    }

    pub fn kitoff_user(&self, player_id: i32, msg: Option<&str>) -> bool {
        match self.player_client(player_id) {
            Some(c) => {
                let msg = match msg {
                    Some(m) if !m.is_empty() => m.to_string(),
                    _ => "You are kicking out by GM!".to_string(),
                };
                self.send_kitoff_user(&c, player_id, Some(&msg));
                self.remove_player(player_id);
                true
            }
            None => false,
        }
    }

    pub fn mail_notice(&self, player_id: i32) -> bool {
        match self.player_client(player_id) {
            Some(c) => {
                let mut pkg = Packet::new(117);
                pkg.write_int(player_id);
                pkg.write_int(1);
                c.send(&mut pkg);
                true
            }
            None => false,
        }
    }

    pub fn charge_money(&self, user_id: i32, charge_id: Option<&str>) -> bool {
        match self.player_client(user_id) {
            Some(c) => {
                let mut pkg = Packet::with_client(9, user_id);
                pkg.write_string(charge_id.unwrap_or(""));
                c.send(&mut pkg);
                true
            }
            None => false,
        }
    }

    pub fn validate_login(&self, name: Option<&str>, password: Option<&str>) -> Option<(i32, bool)> {
        let st = self.state.lock();
        st.players.values().find(|p| Some(p.name.as_str()) == name && Some(p.password.as_str()) == password).map(|p| (p.id, p.is_first))
    }

    /// CenterServer.SendReload(type): eReloadType parsed ignoring case (names or numbers).
    pub async fn send_reload(self: &Arc<Self>, ty: &str) -> bool {
        let Some(code) = reload_type(ty) else {
            tracing::error!("Order is not Exist!");
            return false;
        };
        if code == 11 {
            self.reload_settings();
            crate::timers::start(self.clone());
            self.load_config();
            self.reload_server_list().await;
            self.send_config_state();
        } else if code == 70 {
            self.refresh_game_properties().await;
        }
        let mut pkg = Packet::new(11);
        pkg.write_int(code);
        self.send_to_all(&mut pkg, None);
        true
    }
}

/// Enum.Parse(typeof(eReloadType), str, ignoreCase: true).
fn reload_type(s: &str) -> Option<i32> {
    const NAMES: &[(&str, i32)] = &[
        ("ball", 1), ("consortia", 13), ("dailyaward", 17), ("fallitem", 3), ("fallprop", 6), ("fight", 16),
        ("fusion", 10), ("GP", 15), ("item", 8), ("language", 18), ("map", 2), ("mapserver", 5), ("prop", 7),
        ("quest", 9), ("questitem", 4), ("rate", 12), ("server", 11), ("shop", 14), ("petmoeproperty", 61),
        ("accumulactivelogin", 30), ("newtitle", 60), ("active", 22), ("fightspirittemplate", 20),
        ("totemhonor", 68), ("totem", 69), ("fairbattlereward", 46), ("gameproperties", 70), ("edictum", 71),
    ];
    let s = s.trim();
    if let Ok(n) = s.parse::<i32>() {
        return Some(n);
    }
    NAMES.iter().find(|(n, _)| n.eq_ignore_ascii_case(s)).map(|(_, v)| *v)
}
