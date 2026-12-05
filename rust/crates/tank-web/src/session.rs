//! ASP.NET session state: an in-memory store keyed by the ASP.NET_SessionId cookie, 60 minutes idle
//! timeout. The legacy code stores strings (username, password, CheckCode, user) and a bool (Loading).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

pub const COOKIE: &str = "ASP.NET_SessionId";
const IDLE: Duration = Duration::from_secs(60 * 60);

#[derive(Default)]
struct Entry {
    values: HashMap<String, String>,
    last: Option<Instant>,
}

#[derive(Default)]
pub struct SessionStore {
    entries: Mutex<HashMap<String, Entry>>,
}

impl SessionStore {
    pub fn open(self: &Arc<Self>, cookie: Option<&str>) -> Session {
        let id = cookie.filter(|id| self.entries.lock().contains_key(*id)).map(str::to_string);
        if let Some(id) = &id {
            if let Some(e) = self.entries.lock().get_mut(id) {
                e.last = Some(Instant::now());
            }
        }
        Session { store: self.clone(), id, created: false }
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.entries.lock().retain(|_, e| e.last.map(|l| now - l < IDLE).unwrap_or(false));
    }
}

/// The current request's session. Writing to it creates one (and a Set-Cookie) when needed.
pub struct Session {
    store: Arc<SessionStore>,
    id: Option<String>,
    created: bool,
}

impl Session {
    pub fn get(&self, key: &str) -> Option<String> {
        let id = self.id.as_ref()?;
        self.store.entries.lock().get(id)?.values.get(key).cloned()
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let id = match &self.id {
            Some(id) => id.clone(),
            None => {
                let id = new_id();
                self.id = Some(id.clone());
                self.created = true;
                id
            }
        };
        let mut entries = self.store.entries.lock();
        let e = entries.entry(id).or_default();
        e.last = Some(Instant::now());
        e.values.insert(key.to_string(), value.into());
    }

    pub fn remove(&mut self, key: &str) {
        if let Some(id) = &self.id {
            if let Some(e) = self.store.entries.lock().get_mut(id) {
                e.values.remove(key);
            }
        }
    }

    /// Session.Abandon / Clear.
    pub fn clear(&mut self) {
        if let Some(id) = &self.id {
            if let Some(e) = self.store.entries.lock().get_mut(id) {
                e.values.clear();
            }
        }
    }

    /// The Set-Cookie value to send, when this request created the session.
    pub fn new_cookie(&self) -> Option<String> {
        if self.created {
            self.id.as_ref().map(|id| format!("{COOKIE}={id}; path=/; samesite=lax; httponly"))
        } else {
            None
        }
    }
}

fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
