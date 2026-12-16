//! LittleGame (the hot-spring "Đại chiến Hút Gà" mini game, LITTLEGAME_COMMAND 166):
//! LittleGameWorldMgr, LittleGamePacketsOut, the Bogu objects and the 166 command handlers.
//!
//! All the state C# spreads over LittleGameWorldMgr (ScenariObjects + counters), the Bogu
//! objects and each GamePlayer.LittleGameInfo lives in one `Lw` behind a sync mutex: the
//! handlers and the timers never touch another player's PlayerData. The other players' public
//! fields (written by SendLoadComplete) come from a snapshot each player refreshes on its own
//! 166 packets.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, bail};
use chrono::Timelike;
use ddt_core::net::NetRandom;
use ddt_core::packet::Packet;
use parking_lot::Mutex;
use tokio::task::AbortHandle;

use crate::client::ClientHandle;
use crate::out;
use crate::player::{GamePlayer, PlayerData};
use crate::world::{now, World};

const INHALE: &str = "livingInhale";
const UN_INHALE: &str = "livingUnInhale";
const DIE: &str = "livingDie";
/// Bogu ids start here (1000000000 + boguCount2).
const BOGU_BASE: i32 = 1_000_000_000;

/// LittleGameProcessor.locker: one 166 packet at a time.
static LG_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Default, Clone, Copy)]
struct Config {
    small_score: i32,
    small_hp: i32,
    medium_score: i32,
    medium_hp: i32,
    big_score: i32,
    big_hp: i32,
    big_catchers: i32,
    huge_score: i32,
    huge_hp: i32,
    huge_catchers: i32,
    max_bogu_count: i32,
}

/// The PlayerCharacter fields SendLoadComplete / SendAddPlayerToAll write.
#[derive(Clone, Default)]
struct Snap {
    id: i32,
    grade: i32,
    repute: i32,
    nick: String,
    type_vip: i32,
    vip_level: i32,
    sex: bool,
    style: String,
    colors: String,
    skin: String,
    hide: i32,
    fight_power: i32,
    win: i32,
    total: i32,
}

impl Snap {
    fn of(d: &PlayerData) -> Snap {
        let r = &d.row;
        Snap {
            id: r.i32("UserID"),
            grade: r.i32("Grade"),
            repute: r.i32("Repute"),
            nick: r.str("NickName"),
            type_vip: r.i32("typeVIP"),
            vip_level: r.i32("VIPLevel"),
            sex: r.bool("Sex"),
            style: r.str("Style"),
            colors: r.str("Colors"),
            skin: r.str("Skin"),
            hide: r.i32("Hide"),
            fight_power: r.i32("FightPower"),
            win: r.i32("Win"),
            total: r.i32("Total"),
        }
    }

    fn write(&self, p: &mut Packet) {
        p.write_int(self.id);
        p.write_int(self.grade);
        p.write_int(self.repute);
        p.write_string(&self.nick);
        p.write_byte(self.type_vip as u8);
        p.write_int(self.vip_level);
        p.write_bool(self.sex);
        p.write_string(&self.style);
        p.write_string(&self.colors);
        p.write_string(&self.skin);
        p.write_int(self.hide);
        p.write_int(self.fight_power);
        p.write_int(self.win);
        p.write_int(self.total);
    }
}

/// PlayerLittleGameInfo (+ how many times Actions_DidEnqueue is subscribed to its queue).
struct Info {
    id: i32,
    x: i32,
    y: i32,
    is_back: bool,
    /// null until a Click sets it (WriteString(null) writes the same bytes as "").
    direction: String,
    actions: VecDeque<&'static str>,
    subs: i32,
    snap: Snap,
}

impl Default for Info {
    fn default() -> Self {
        Info { id: 0, x: 275, y: 30, is_back: false, direction: String::new(), actions: VecDeque::new(), subs: 0, snap: Snap::default() }
    }
}

struct Bogu {
    id: i32,
    x: i32,
    y: i32,
    model: &'static str,
    is_back: bool,
    direction: &'static str,
    size: i32,
    caught: bool,
    action: &'static str,
    max_catchers: i32,
    catchers: Vec<i32>,
    score: i32,
    hp: i32,
    /// Still in ScenariObjects (a removed Bogu lives on while its catching timer is pending).
    in_world: bool,
    mover: Option<AbortHandle>,
    /// m_catchingTimer: (generation, task).
    catching: Option<(u64, AbortHandle)>,
}

enum Obj {
    Player(Arc<ClientHandle>),
    Bogu,
}

/// Dictionary<int, object> with .NET's enumeration order: a removed slot is reused (last
/// freed first) by the next Add.
#[derive(Default)]
struct NetDict {
    entries: Vec<Option<(i32, Obj)>>,
    free: Vec<usize>,
}

impl NetDict {
    fn index(&self, k: i32) -> Option<usize> {
        self.entries.iter().position(|e| matches!(e, Some((key, _)) if *key == k))
    }

    fn contains(&self, k: i32) -> bool {
        self.index(k).is_some()
    }

    fn get(&self, k: i32) -> Option<&Obj> {
        self.index(k).and_then(|i| self.entries[i].as_ref().map(|e| &e.1))
    }

    /// false when the key exists (Dictionary.Add throws ArgumentException).
    fn add(&mut self, k: i32, v: Obj) -> bool {
        if self.contains(k) {
            return false;
        }
        match self.free.pop() {
            Some(i) => self.entries[i] = Some((k, v)),
            None => self.entries.push(Some((k, v))),
        }
        true
    }

    fn remove(&mut self, k: i32) {
        if let Some(i) = self.index(k) {
            self.entries[i] = None;
            self.free.push(i);
        }
    }

    fn iter(&self) -> impl Iterator<Item = &(i32, Obj)> {
        self.entries.iter().flatten()
    }
}

pub struct Lw {
    is_open: bool,
    config: Config,
    points: Vec<(i32, i32)>,
    player_count: i32,
    bogu_count: i32,
    bogu_count2: i32,
    objects: NetDict,
    bogus: HashMap<i32, Bogu>,
    infos: HashMap<i32, Info>,
    timers: Vec<AbortHandle>,
    gen: u64,
    /// ThreadSafeRandom.NextStatic: World.rng (with Det on, C# draws every Random from one
    /// shared generator), set by init.
    rng: Arc<Mutex<NetRandom>>,
}

/// LittleGameWorldMgr.
pub struct LittleWorld {
    lw: Mutex<Lw>,
}

impl Default for LittleWorld {
    fn default() -> Self {
        LittleWorld {
            lw: Mutex::new(Lw {
                is_open: false,
                config: Config::default(),
                points: Vec::new(),
                player_count: 0,
                bogu_count: 0,
                bogu_count2: 0,
                objects: NetDict::default(),
                bogus: HashMap::new(),
                infos: HashMap::new(),
                timers: Vec::new(),
                gen: 0,
                rng: Arc::new(Mutex::new(NetRandom::new(crate::world::rng_seed()))),
            }),
        }
    }
}

impl LittleWorld {
    pub fn is_open(&self) -> bool {
        self.lw.lock().is_open
    }
}

// ------------------------------------------------------------------------------- init / config

/// LittleGameWorldMgr.Init: InitializeMap (Datas/LittleGame/map.data) + ReloadConfig.
pub fn init(world: &World) -> bool {
    let r = (|| -> anyhow::Result<()> {
        let points = load_map("Datas/LittleGame/map.data")?;
        let config = parse_config(world.prop("LittleGameBoguConfig").unwrap_or(""), world.prop_i32("LittleGameMaxBoguCount"))?;
        let mut lw = world.little.lw.lock();
        lw.points = points;
        lw.rng = world.rng.clone();
        lw.config = config;
        Ok(())
    })();
    match r {
        Ok(()) => {
            tracing::info!("LittleGameConfig initialized");
            true
        }
        Err(e) => {
            tracing::error!("LittleGameWorld initialization error: {e:#}");
            false
        }
    }
}

fn load_map(path: &str) -> anyhow::Result<Vec<(i32, i32)>> {
    if !std::path::Path::new(path).exists() {
        bail!("Map Not Found");
    }
    let data = ddt_core::zlib::uncompress(&std::fs::read(path)?)?;
    let int = |o: usize| -> anyhow::Result<i32> { Ok(i32::from_le_bytes(data.get(o..o + 4).ok_or_else(|| anyhow!("EndOfStreamException"))?.try_into()?)) };
    let (w, h) = (int(0)?, int(4)?);
    let mut pos = 8;
    let mut points = Vec::new();
    for i in 0..w {
        for j in 0..h {
            let b = *data.get(pos).ok_or_else(|| anyhow!("EndOfStreamException"))?;
            if b == 1 {
                points.push((i, j));
            }
            data.get(pos + 1).ok_or_else(|| anyhow!("EndOfStreamException"))?;
            pos += 2;
        }
    }
    Ok(points)
}

/// ReloadConfig: "score,hp|score,hp|score,hp,catchers|score,hp,catchers" (int.Parse each).
fn parse_config(s: &str, max: i32) -> anyhow::Result<Config> {
    let parts: Vec<Vec<&str>> = s.split('|').map(|p| p.split(',').collect()).collect();
    let at = |i: usize, j: usize| -> anyhow::Result<i32> {
        let v = parts.get(i).and_then(|p| p.get(j)).ok_or_else(|| anyhow!("IndexOutOfRangeException"))?;
        v.parse::<i32>().map_err(|_| anyhow!("FormatException: {v:?}"))
    };
    Ok(Config {
        small_score: at(0, 0)?,
        small_hp: at(0, 1)?,
        medium_score: at(1, 0)?,
        medium_hp: at(1, 1)?,
        big_score: at(2, 0)?,
        big_hp: at(2, 1)?,
        big_catchers: at(2, 2)?,
        huge_score: at(3, 0)?,
        huge_hp: at(3, 1)?,
        huge_catchers: at(3, 2)?,
        max_bogu_count: max,
    })
}

// ------------------------------------------------------------------------------- packets

/// PlayerActives.SendLittleGameActived: code 80.
pub fn send_little_game_actived(world: &World, c: &ClientHandle) {
    let mut p = Packet::new(80);
    p.write_bool(world.little.is_open());
    c.send(&mut p);
}

impl Lw {
    fn info(&mut self, pid: i32) -> &mut Info {
        self.infos.entry(pid).or_default()
    }

    fn info_id(&self, pid: i32) -> i32 {
        self.infos.get(&pid).map(|i| i.id).unwrap_or(0)
    }

    /// SendToAll: every player in ScenariObjects, but the one whose LittleGameInfo.ID is the
    /// excluded player's.
    fn send_to_all(&self, p: &mut Packet, except: Option<i32>) {
        let skip = except.map(|pid| self.info_id(pid));
        for (k, o) in self.objects.iter() {
            if let Obj::Player(c) = o {
                if skip.is_some_and(|s| self.info_id(*k) == s) {
                    continue;
                }
                c.send(p);
            }
        }
    }

    fn bogu_move(&self, b: &Bogu) {
        let mut p = Packet::new(166);
        p.write_byte(32);
        p.write_int(b.id);
        p.write_int(b.x);
        p.write_int(b.y);
        self.send_to_all(&mut p, None);
    }

    /// SendActionToAll(Bogu, action).
    fn bogu_action(&self, b: &Bogu, action: &str) {
        let mut p = Packet::new(166);
        p.write_byte(96);
        match action {
            INHALE => {
                p.write_string(INHALE);
                p.write_int(b.id);
                p.write_string(if !b.is_back || b.size != 0 { "inhaled" } else { "backInhaled" });
                p.write_string(b.direction);
                p.write_int(0);
                p.write_int(b.x);
                p.write_int(b.y);
            }
            UN_INHALE => {
                p.write_string(UN_INHALE);
                p.write_int(b.id);
                p.write_string(if !b.caught {
                    "stand"
                } else if !b.is_back || b.size != 0 {
                    "die"
                } else {
                    "backDie"
                });
                p.write_string(b.direction);
            }
            DIE => {
                p.write_string(DIE);
                p.write_int(b.id);
            }
            _ => {}
        }
        self.send_to_all(&mut p, None);
    }

    /// SendActionToAll(GamePlayer): the head of the player's queue.
    fn player_action(&self, pid: i32) {
        let Some(i) = self.infos.get(&pid) else { return };
        let mut p = Packet::new(166);
        p.write_byte(96);
        match i.actions.front().copied() {
            Some(INHALE) => {
                p.write_string(INHALE);
                p.write_int(i.id);
                p.write_string(if !i.is_back { "inhaleSmall" } else { "backInhaleSmall" });
                p.write_string(&i.direction);
                p.write_int(0);
                p.write_int(i.x);
                p.write_int(i.y);
            }
            Some(UN_INHALE) => {
                p.write_string(UN_INHALE);
                p.write_int(i.id);
                p.write_string("stand");
                p.write_string(&i.direction);
            }
            _ => {}
        }
        self.send_to_all(&mut p, None);
    }

    /// TriggeredQueue.Enqueue: each Actions_DidEnqueue subscription sends the head of the queue
    /// and, for anything but livingInhale, dequeues (an empty queue throws).
    fn enqueue(&mut self, pid: i32, action: &'static str) -> anyhow::Result<()> {
        let subs = {
            let i = self.info(pid);
            i.actions.push_back(action);
            i.subs
        };
        for _ in 0..subs {
            self.player_action(pid);
            if action == INHALE {
                continue;
            }
            if self.info(pid).actions.pop_front().is_none() {
                bail!("InvalidOperationException: Queue empty.");
            }
        }
        Ok(())
    }

    /// `if (Actions.Peek() == "livingInhale") Actions.Clear(); Actions.Enqueue("livingUnInhale");`
    fn un_inhale(&mut self, pid: i32) -> anyhow::Result<()> {
        let i = self.info(pid);
        if i.actions.front() == Some(&INHALE) {
            i.actions.clear();
        }
        self.enqueue(pid, UN_INHALE)
    }

    fn random_point(&mut self) -> anyhow::Result<(i32, i32)> {
        // Map.points[NextStatic(Count - 1)]: the last point is never picked
        let n = self.rng.lock().next_max(self.points.len() as i32 - 1);
        self.points.get(n as usize).copied().ok_or_else(|| anyhow!("ArgumentOutOfRangeException"))
    }

    /// Bogu.RandomMove.
    fn random_move(&mut self, id: i32) {
        let free = self.bogus.get(&id).is_some_and(|b| !b.caught);
        if self.player_count == 0 || !free {
            return;
        }
        let Ok((x, y)) = self.random_point() else { return };
        if let Some(b) = self.bogus.get_mut(&id) {
            b.x = x;
            b.y = y;
        }
        if let Some(b) = self.bogus.get(&id) {
            self.bogu_move(b);
        }
    }

    /// Bogu.Action setter: "" sends nothing.
    fn set_action(&mut self, id: i32, action: &'static str) {
        if let Some(b) = self.bogus.get_mut(&id) {
            b.action = action;
        }
        if action.is_empty() {
            return;
        }
        if let Some(b) = self.bogus.get(&id) {
            self.bogu_action(b, action);
        }
    }

    /// Bogu.Сaught setter.
    fn set_caught(&mut self, me: &Arc<LittleWorld>, id: i32, v: bool) {
        let Some(b) = self.bogus.get_mut(&id) else { return };
        b.caught = v;
        if !v {
            return;
        }
        let size = b.size;
        self.set_action(id, INHALE);
        if size < 2 {
            // a new m_catchingTimer (10 s, Escaping); the previous one keeps running
            self.gen += 1;
            let gen = self.gen;
            let lw = me.clone();
            let h = tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(10_000)).await;
                escaping(&lw, id, gen);
            })
            .abort_handle();
            if let Some(b) = self.bogus.get_mut(&id) {
                b.catching = Some((gen, h));
            }
        }
    }

    fn drop_if_dead(&mut self, id: i32) {
        if self.bogus.get(&id).is_some_and(|b| !b.in_world && b.catching.is_none()) {
            self.bogus.remove(&id);
        }
    }

    /// LittleGameWorldMgr.RemoveBogu.
    fn remove_bogu(&mut self, id: i32) {
        if !self.objects.contains(id) {
            return;
        }
        let mut p = Packet::new(166);
        p.write_byte(17);
        p.write_int(id);
        self.send_to_all(&mut p, None);
        self.objects.remove(id);
        self.bogu_count -= 1;
        if let Some(b) = self.bogus.get_mut(&id) {
            b.in_world = false;
            // C# leaves m_moverTimer to the GC (moves of a removed bogu until it is collected)
            if let Some(m) = b.mover.take() {
                m.abort();
            }
        }
        self.drop_if_dead(id);
    }

    /// RemoveAllBogu: the keys > 1000000000 (the first bogu, 1000000000 itself, stays).
    fn remove_all_bogu(&mut self) {
        let ids: Vec<i32> = self.objects.iter().map(|e| e.0).filter(|k| *k > BOGU_BASE).collect();
        for id in ids {
            self.remove_bogu(id);
        }
        self.bogu_count = 0;
    }

    /// BoguGenerator.
    fn bogu_generator(&mut self, me: &Arc<LittleWorld>) {
        if self.bogu_count > self.config.max_bogu_count {
            return;
        }
        self.remove_all_bogu();
        for _ in 0..self.config.max_bogu_count {
            let rand = self.rng.lock().next_range(0, 1000);
            let Ok((x, y)) = self.random_point() else {
                tracing::error!("LittleGame BoguGenerator: no map point");
                return;
            };
            let id = BOGU_BASE.wrapping_add(self.bogu_count2);
            let (model, size): (&'static str, i32) = if rand > 900 && rand < 920 {
                ("bogu7", 3)
            } else if rand < 400 {
                (if self.rng.lock().next_range(1, 3) == 1 { "bogu1" } else { "bogu2" }, 0)
            } else if rand > 400 && rand < 900 {
                (["bogu4", "bogu4", "bogu8"][self.rng.lock().next_range(0, 2) as usize], 1)
            } else {
                ("bogu6", 2)
            };
            let c = self.config;
            let (score, hp, max_catchers, a, b) = match size {
                0 => (c.small_score, c.small_hp, 1, 1000, 1500),
                1 => (c.medium_score, c.medium_hp, 1, 2500, 3500),
                2 => (c.big_score, c.big_hp, c.big_catchers, 4500, 5500),
                _ => (c.huge_score, c.huge_hp, c.huge_catchers, 6500, 8500),
            };
            let due = 3000 + self.rng.lock().next_range(100, 500);
            let period = 4555 + self.rng.lock().next_range(a, b);
            let lw = me.clone();
            let mover = tokio::spawn(async move {
                let start = tokio::time::Instant::now() + Duration::from_millis(due as u64);
                let mut t = tokio::time::interval_at(start, Duration::from_millis(period as u64));
                loop {
                    t.tick().await;
                    lw.lw.lock().random_move(id);
                }
            })
            .abort_handle();
            let bogu = Bogu {
                id,
                x,
                y,
                model,
                is_back: false,
                direction: "",
                size,
                caught: false,
                action: "",
                max_catchers,
                catchers: Vec::new(),
                score,
                hp,
                in_world: true,
                mover: Some(mover),
                catching: None,
            };
            if let Some(old) = self.bogus.insert(id, bogu) {
                for h in old.mover.iter().chain(old.catching.as_ref().map(|c| &c.1)) {
                    h.abort();
                }
            }
            self.objects.add(id, Obj::Bogu);
            // SendAddBoguToAll
            let mut p = Packet::new(166);
            p.write_byte(16);
            p.write_int(id);
            p.write_int(x);
            p.write_int(y);
            p.write_int(2);
            p.write_string(model);
            p.write_string(model);
            p.write_bool(false);
            p.write_int(0);
            self.send_to_all(&mut p, None);
            self.bogu_count += 1;
            self.bogu_count2 += 1;
        }
    }

    /// LittleGameWorldMgr.AddPlayer.
    fn add_player(&mut self, c: &Arc<ClientHandle>, pid: i32) {
        let i = self.info(pid);
        i.id = pid;
        i.subs += 1;
        if !self.objects.add(pid, Obj::Player(c.clone())) {
            tracing::error!("LittleGame AddPlayer Error: ArgumentException: An item with the same key has already been added. Key: {pid}");
            return;
        }
        self.player_count += 1;
        // SendEnterWorld
        let mut p = Packet::with_client(166, pid);
        p.write_byte(2);
        p.write_int(1);
        p.write_int(1);
        p.write_string("bogu1,bogu2,bogu3,bogu4,bogu5,bogu6,bogu7,bogu8");
        p.write_string("2001");
        c.send(&mut p);
        // SendAddPlayerToAll
        let i = &self.infos[&pid];
        let mut p = Packet::with_client(166, pid);
        p.write_byte(16);
        p.write_int(i.id);
        p.write_int(i.x);
        p.write_int(i.y);
        p.write_int(1);
        i.snap.write(&mut p);
        p.write_bool(false);
        p.write_int(0);
        self.send_to_all(&mut p, Some(pid));
    }

    /// LittleGameWorldMgr.RemovePlayer (also for a player that never entered).
    fn remove_player(&mut self, pid: i32) {
        let id = self.info_id(pid);
        let mut p = Packet::with_client(166, pid);
        p.write_byte(17);
        p.write_int(id);
        self.send_to_all(&mut p, None);
        self.objects.remove(id);
        let i = self.info(pid);
        i.subs = (i.subs - 1).max(0);
        i.x = 275;
        i.y = 30;
        i.id = 0;
        self.player_count -= 1;
    }

    /// SendLoadComplete: every object of ScenariObjects. The players' actions are written with
    /// the requester's Direction / IsBack (as C# does).
    fn load_complete(&self, c: &ClientHandle, pid: i32) {
        let (dir, back) = self.infos.get(&pid).map(|i| (i.direction.clone(), i.is_back)).unwrap_or_default();
        let mut p = Packet::with_client(166, pid);
        p.write_byte(3);
        p.write_int(self.objects.iter().count() as i32);
        for (k, o) in self.objects.iter() {
            match o {
                Obj::Player(_) => {
                    let Some(i) = self.infos.get(k) else { continue };
                    p.write_int(i.id);
                    p.write_int(i.x);
                    p.write_int(i.y);
                    p.write_int(1);
                    i.snap.write(&mut p);
                    p.write_bool(false);
                    p.write_int(i.actions.len() as i32);
                    for a in &i.actions {
                        match *a {
                            INHALE => {
                                p.write_string(INHALE);
                                p.write_int(i.id);
                                p.write_string(if !back { "inhaleSmall" } else { "backInhaleSmall" });
                                p.write_string(&dir);
                                p.write_int(10);
                                p.write_int(i.x);
                                p.write_int(i.y);
                            }
                            UN_INHALE => {
                                p.write_string(UN_INHALE);
                                p.write_int(i.id);
                                p.write_string("stand");
                                p.write_string(&dir);
                            }
                            _ => {}
                        }
                    }
                }
                Obj::Bogu => {
                    let Some(b) = self.bogus.get(k) else { continue };
                    p.write_int(b.id);
                    p.write_int(b.x);
                    p.write_int(b.y);
                    p.write_int(2);
                    p.write_string("温泉小游戏");
                    p.write_string(b.model);
                    p.write_bool(true);
                    p.write_int(b.x);
                    p.write_int(b.y);
                    p.write_int(if b.action.is_empty() { 0 } else { 1 });
                    match b.action {
                        INHALE => {
                            p.write_string(INHALE);
                            p.write_int(b.id);
                            p.write_string(if !b.is_back || b.size != 0 { "inhaled" } else { "backInhaled" });
                            p.write_string(b.direction);
                            p.write_int(10);
                            p.write_int(b.x);
                            p.write_int(b.y);
                        }
                        UN_INHALE => {
                            p.write_string(UN_INHALE);
                            p.write_int(b.id);
                            p.write_string("stand");
                            p.write_string(b.direction);
                        }
                        DIE => {
                            p.write_string(DIE);
                            p.write_int(b.id);
                        }
                        _ => {}
                    }
                }
            }
        }
        c.send(&mut p);
    }

    /// SendAddObject(player, bogu, obj): to that player only.
    fn add_object(&self, pid: i32, id: i32, obj: &str) -> anyhow::Result<()> {
        let c = match self.objects.get(pid) {
            Some(Obj::Player(c)) => c.clone(),
            _ => return Ok(()),
        };
        let b = self.bogus.get(&id).ok_or_else(|| anyhow!("NullReferenceException"))?;
        let mut p = Packet::new(166);
        p.write_byte(64);
        p.write_string(obj);
        match obj {
            "bigbogu" | "normalbogu" => {
                if b.hp == 0 {
                    bail!("DivideByZeroException");
                }
                p.write_int(1);
                p.write_int(self.info_id(pid));
                p.write_int(b.id);
                p.write_int(b.hp);
                p.write_int(b.score);
                p.write_int(b.score.wrapping_div(b.hp));
                p.write_int(10);
                p.write_int(b.catchers.len() as i32);
                for cid in &b.catchers {
                    p.write_int(self.info_id(*cid));
                }
            }
            "bogugiveup" => {
                p.write_int(99);
                p.write_int(b.id);
                p.write_int(b.max_catchers);
            }
            _ => {}
        }
        c.send(&mut p);
        Ok(())
    }
}

/// Bogu.Escaping (the catching timer, 10 s after a catch of a small or medium bogu).
fn escaping(me: &Arc<LittleWorld>, id: i32, gen: u64) {
    let mut lw = me.lw.lock();
    if !lw.bogus.contains_key(&id) {
        return;
    }
    lw.set_caught(me, id, false);
    lw.set_action(id, UN_INHALE);
    let catchers = lw.bogus.get(&id).map(|b| b.catchers.clone()).unwrap_or_default();
    for pid in catchers {
        if let Err(e) = lw.enqueue(pid, UN_INHALE) {
            // an exception in a Timer callback ends the C# process
            tracing::error!("LittleGame Bogu.Escaping: {e:#}");
        }
    }
    if let Some(b) = lw.bogus.get_mut(&id) {
        b.catchers.clear();
    }
    lw.random_move(id);
    lw.set_action(id, "");
    // m_catchingTimer.Dispose(): the latest catching timer (maybe not this one)
    if let Some(b) = lw.bogus.get_mut(&id) {
        if let Some((g, h)) = b.catching.take() {
            if g != gen {
                h.abort();
            }
        }
    }
    lw.drop_if_dead(id);
}

// ------------------------------------------------------------------------------- open / close

/// OpenLittleGameSetup.
pub fn open(world: &World) {
    let me = &world.little;
    {
        let mut lw = me.lw.lock();
        lw.bogu_count2 = 0;
        lw.bogu_count = 0;
        lw.player_count = 0;
        lw.bogu_generator(me);
        let every = Duration::from_secs(60);
        // _ScanTimer (logs only) and _SpawTimer (BoguGenerator), 60 s / 60 s
        let scan = tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                tracing::info!("LittleGame Scaning ...");
            }
        });
        let lw2 = me.clone();
        let spawn = tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                lw2.lw.lock().bogu_generator(&lw2);
            }
        });
        for h in lw.timers.drain(..) {
            h.abort();
        }
        lw.timers = vec![scan.abort_handle(), spawn.abort_handle()];
        lw.is_open = true;
    }
    tracing::warn!("LittleGame Opened");
    for (_, c) in world.players_snapshot() {
        send_little_game_actived(world, &c);
        out::send_message(&c, 0, "Sự kiện Đại chiến Hút Gà đã bắt đầu! Hãy tham gia từ mục Đặc Sắc tại sảnh game nhé!");
    }
}

/// CloseLittleGame.
pub fn close(world: &World) {
    {
        let mut lw = world.little.lw.lock();
        for h in lw.timers.drain(..) {
            h.abort();
        }
        lw.is_open = false;
        tracing::warn!("LittleGame Closed");
        let ids: Vec<i32> = lw.objects.iter().filter(|e| matches!(e.1, Obj::Bogu)).map(|e| e.0).collect();
        for id in ids {
            lw.remove_bogu(id);
        }
        let ids: Vec<i32> = lw.objects.iter().filter(|e| matches!(e.1, Obj::Player(_))).map(|e| e.0).collect();
        for pid in ids {
            lw.remove_player(pid);
        }
    }
    for (_, c) in world.players_snapshot() {
        send_little_game_actived(world, &c);
        out::send_message(&c, 0, "Sự kiện Đại chiến Hút Gà đã kết thúc! \n Hẹn gặp bạn vào lần sau.");
    }
}

/// GameServer.LittleGameScan (every minute): open at LittleGameStartHourse, close from
/// start + LittleGameTimeSpendingHours, the 5-minute notices. Every day of the week is open.
pub fn scan(world: &World) {
    tracing::info!("Little Game Scaning ...");
    let n = now();
    let (hour, minute) = (n.hour() as i32, n.minute() as i32);
    let start = world.prop_i32("LittleGameStartHourse");
    let stop = start + world.prop_i32("LittleGameTimeSpendingHours");
    let is_open = world.little.is_open();
    if hour == start && !is_open {
        open(world);
    } else if hour >= stop && is_open {
        close(world);
    } else if hour == start - 1 && !is_open && minute >= 55 {
        for (_, c) in world.players_snapshot() {
            send_little_game_actived(world, &c);
            out::send_message(&c, 0, &format!("Sự kiện Đại chiến Hút Gà còn {} phút sẽ bắt đầu, tham gia từ Đặc Sắc ở sảnh game nhé !", 60 - minute));
        }
    } else if hour == start && is_open && minute >= 55 {
        for (_, c) in world.players_snapshot() {
            send_little_game_actived(world, &c);
            out::send_message(&c, 0, &format!("Sự kiện Đại chiến Hút Gà còn {} phút sẽ kết thúc. Nhanh chóng đổi thưởng nàoo !", 60 - minute));
        }
    }
    tracing::info!("LittleGame today scan completed!");
}

/// GamePlayer.Quit: `if (LittleGameInfo.ID != 0) LittleGameWorldMgr.RemovePlayer(this)`; the
/// LittleGameInfo goes with the GamePlayer.
pub fn quit(world: &World, pid: i32) {
    let mut lw = world.little.lw.lock();
    if lw.info_id(pid) != 0 {
        lw.remove_player(pid);
    }
    lw.infos.remove(&pid);
}

// ------------------------------------------------------------------------------- 166 handlers

fn type_name(t: u8) -> String {
    match t {
        1 => "WORLD_LIST",
        2 => "START_LOAD",
        3 => "GAME_START",
        5 => "SETCLOCK",
        6 => "PONG",
        7 => "NET_DELAY",
        16 => "ADD_SPRITE",
        17 => "REMOVE_SPRITE",
        18 => "KICK_PLAYE",
        32 => "MOVE",
        33 => "UPDATE_POS",
        49 => "GETSCORE",
        64 => "ADD_OBJECT",
        65 => "REMOVE_OBJECT",
        66 => "INVOKE_OBJECT",
        80 => "UPDATELIVINGSPROPERTY",
        81 => "DoMovie",
        96 => "DoAction",
        _ => return t.to_string(),
    }
    .to_string()
}

/// LittleGameHandler -> LittleGameProcessor.ProcessData -> LittleGameLogicProcessor.OnGameData.
pub async fn handle(world: &World, client: &Arc<ClientHandle>, me: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let _g = LG_LOCK.lock().await;
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let t = pkg.read_byte()?;
    let pid = me.id;
    world.little.lw.lock().info(pid).snap = Snap::of(d);
    let r = command(world, client, d, pid, t, pkg);
    if let Err(e) = r {
        tracing::error!("LittleGameLogicProcessor PackageType:{}, OnGameData is Error: {e:#}", type_name(t));
        tracing::error!("IP: {}", client.peer);
    }
    Ok(())
}

fn command(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pid: i32, t: u8, pkg: &mut Packet) -> anyhow::Result<()> {
    let me = &world.little;
    match t {
        // EnterWorld
        2 => {
            if d.row.i32("Grade") < 20 {
                out::send_message(client, 4, "Bạn cần đạt level 20 mới có thể vào.");
            } else if !me.is_open() {
                out::send_message(client, 4, "Sự kiện chưa mở.");
            } else {
                me.lw.lock().add_player(client, pid);
            }
        }
        // LoadCompleted
        3 => me.lw.lock().load_complete(client, pid),
        // LeaveWorld
        4 => me.lw.lock().remove_player(pid),
        // Move: 5 ints, the 3rd and 4th are the new position
        32 => {
            let _ = pkg.read_int()?;
            let _ = pkg.read_int()?;
            let x = pkg.read_int()?;
            let y = pkg.read_int()?;
            let _ = pkg.read_int()?;
            let mut lw = me.lw.lock();
            let i = lw.info(pid);
            i.x = x;
            i.y = y;
            let (id, x, y) = (i.id, i.x, i.y);
            let mut p = Packet::new(166);
            p.write_byte(32);
            p.write_int(id);
            p.write_int(x);
            p.write_int(y);
            lw.send_to_all(&mut p, Some(pid));
        }
        // PosSync
        33 => {
            let _ = pkg.read_int()?;
            let _ = pkg.read_int()?;
        }
        64 => report_score(world, client, d, pid, pkg)?,
        65 => click(me, pid, pkg)?,
        66 => cancel_click(client, me, pid, pkg)?,
        _ => bail!("KeyNotFoundException: The given key '{t}' was not present in the dictionary."),
    }
    Ok(())
}

/// Click (65): key, the bogu's new x/y, the player's x/y.
fn click(me: &Arc<LittleWorld>, pid: i32, pkg: &mut Packet) -> anyhow::Result<()> {
    let key = pkg.read_int()?;
    let bx = pkg.read_int()?;
    let by = pkg.read_int()?;
    let px = pkg.read_int()?;
    let py = pkg.read_int()?;
    let mut lw = me.lw.lock();
    if !matches!(lw.objects.get(key), Some(Obj::Bogu)) {
        return Ok(());
    }
    let Some(b) = lw.bogus.get(&key) else { return Ok(()) };
    if b.caught && b.catchers.len() as i32 >= b.max_catchers {
        return Ok(());
    }
    let dir = if bx > px && by >= py {
        Some(("rightDown", false))
    } else if bx > px && by < py {
        Some(("rightUp", true))
    } else if bx < px && by >= py {
        Some(("leftDown", false))
    } else if bx < px && by < py {
        Some(("leftUp", true))
    } else {
        None
    };
    if let Some((dir, back)) = dir {
        let i = lw.info(pid);
        i.direction = dir.to_string();
        i.is_back = back;
        if let Some(b) = lw.bogus.get_mut(&key) {
            b.direction = dir;
            b.is_back = back;
        }
    }
    if let Some(b) = lw.bogus.get_mut(&key) {
        b.x = bx;
        b.y = by;
    }
    lw.set_caught(me, key, true);
    if let Some(b) = lw.bogus.get_mut(&key) {
        b.catchers.push(pid);
    }
    lw.enqueue(pid, INHALE)?;
    let (size, n, max, catchers) = {
        let b = &lw.bogus[&key];
        (b.size, b.catchers.len() as i32, b.max_catchers, b.catchers.clone())
    };
    if size < 2 {
        lw.add_object(pid, key, "normalbogu")?;
    } else if n < max {
        lw.add_object(pid, key, "bogugiveup")?;
    } else {
        for c in catchers {
            lw.add_object(c, key, "bigbogu")?;
        }
    }
    Ok(())
}

/// CancelClick (66).
fn cancel_click(client: &ClientHandle, me: &Arc<LittleWorld>, pid: i32, pkg: &mut Packet) -> anyhow::Result<()> {
    let key = pkg.read_int()?;
    let mut lw = me.lw.lock();
    match lw.objects.get(key) {
        Some(Obj::Player(_)) => {
            lw.un_inhale(pid)?;
            out::send_message(client, 2, "Oh yeah ... nó đã bị bắt.");
        }
        Some(Obj::Bogu) => {
            if let Some(b) = lw.bogus.get_mut(&key) {
                if let Some(i) = b.catchers.iter().position(|c| *c == pid) {
                    b.catchers.remove(i);
                }
            }
            lw.un_inhale(pid)?;
            if lw.bogus.get(&key).is_some_and(|b| b.catchers.is_empty()) {
                lw.set_caught(me, key, false);
                lw.set_action(key, UN_INHALE);
            }
        }
        None => lw.un_inhale(pid)?,
    }
    Ok(())
}

/// ReportScore (64): score (client-chosen), key.
fn report_score(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pid: i32, pkg: &mut Packet) -> anyhow::Result<()> {
    let value = pkg.read_int()?;
    let key = pkg.read_int()?;
    let me = &world.little;
    {
        let mut lw = me.lw.lock();
        match lw.objects.get(key) {
            Some(Obj::Bogu) => {
                if let Some(b) = lw.bogus.get_mut(&key) {
                    if let Some(i) = b.catchers.iter().position(|c| *c == pid) {
                        b.catchers.remove(i);
                    }
                }
                if lw.bogus.get(&key).is_some_and(|b| b.catchers.is_empty()) {
                    lw.set_action(key, DIE);
                    lw.remove_bogu(key);
                }
            }
            Some(Obj::Player(_)) | None => return lw.un_inhale(pid),
        }
    }
    // GamePlayer.AddScore: PlayerCharacter.Score += value (> 0 only), OnPropertiesChanged
    if value > 0 {
        let s = d.row.i32("Score").wrapping_add(value);
        d.row.set("Score", s);
        crate::props::on_properties_changed(client, d);
    }
    me.lw.lock().un_inhale(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn net_dict_reuses_last_freed_slot() {
        let mut d = NetDict::default();
        for k in [1, 2, 3, 4] {
            assert!(d.add(k, Obj::Bogu));
        }
        d.remove(2);
        d.remove(3);
        assert!(d.add(5, Obj::Bogu));
        assert!(d.add(6, Obj::Bogu));
        assert!(!d.add(6, Obj::Bogu));
        let keys: Vec<i32> = d.iter().map(|e| e.0).collect();
        assert_eq!(keys, vec![1, 6, 5, 4]);
    }

    #[test]
    fn config_parse() {
        let c = parse_config("200,1,1|100,4,1|5000,80,3|10000,125,5", 20).unwrap();
        assert_eq!((c.small_score, c.medium_hp, c.big_catchers, c.huge_score, c.max_bogu_count), (200, 4, 3, 10000, 20));
        assert!(parse_config("1,2", 20).is_err());
    }

    #[test]
    fn map_loads() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Road.Service/Datas/LittleGame/map.data");
        if std::path::Path::new(p).exists() {
            let pts = load_map(p).unwrap();
            assert_eq!(pts.len(), 55379);
        }
    }
}
