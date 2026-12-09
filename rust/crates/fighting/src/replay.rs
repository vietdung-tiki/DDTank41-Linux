//! Deterministic replay of a FightHarness trace (docs/rust/fight-harness.md): the Rust core runs
//! the same steps, with the same inputs, virtual clock and seed as the C# harness, and every
//! packet it sends is compared with the trace's "out" records.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::NaiveDateTime;
use ddt_core::AppSettings;
use game_logic::{clock, rnd};
use serde_json::Value;

use crate::games::game_mgr;
use crate::rooms::proxy_room_mgr;
use crate::server_client::{ServerClient, Transport};

/// One record of the trace body.
#[derive(Clone, Debug)]
pub struct Rec {
    pub step: i64,
    pub dir: String,
    pub conn: i32,
    pub bytes: Vec<u8>,
    pub skip_bytes: bool,
    pub line: usize,
}

pub struct Trace {
    pub header: Value,
    pub recs: Vec<Rec>,
}

fn hex_decode(s: &str) -> anyhow::Result<Vec<u8>> {
    if s.len() % 2 != 0 {
        anyhow::bail!("odd hex length");
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| anyhow::anyhow!("hex: {e}"))).collect()
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

impl Trace {
    pub fn load(path: &Path) -> anyhow::Result<Trace> {
        let text = std::fs::read_to_string(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        let mut header = Value::Null;
        let mut recs = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let v: Value = serde_json::from_str(line).map_err(|e| anyhow::anyhow!("line {}: {e}", i + 1))?;
            match v.get("type").and_then(Value::as_str) {
                Some("header") => header = v,
                Some("end") => {}
                _ => {
                    let dir = v["dir"].as_str().unwrap_or("").to_string();
                    let bytes = match v.get("hex").and_then(Value::as_str) {
                        Some(h) => hex_decode(h)?,
                        None => Vec::new(),
                    };
                    recs.push(Rec {
                        step: v["step"].as_i64().unwrap_or(0),
                        dir,
                        conn: v.get("conn").and_then(Value::as_i64).unwrap_or(0) as i32,
                        bytes,
                        skip_bytes: v.get("skip_bytes").and_then(Value::as_bool).unwrap_or(false),
                        line: i + 1,
                    });
                }
            }
        }
        if header.is_null() {
            anyhow::bail!("{}: no header line", path.display());
        }
        Ok(Trace { header, recs })
    }
}

/// Header fields of a packet and of its nested packet (codes 2/32/67), like the C# PacketView.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub code: i16,
    pub client_id: i32,
    pub p1: i32,
    pub p2: i32,
    pub inner: Option<(i16, i32)>,
}

impl View {
    pub fn of(b: &[u8]) -> View {
        let rd16 = |o: usize| if b.len() >= o + 2 { i16::from_be_bytes([b[o], b[o + 1]]) } else { 0 };
        let rd32 = |o: usize| if b.len() >= o + 4 { i32::from_be_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) } else { 0 };
        let code = rd16(6);
        let mut inner = None;
        if (code == 2 || code == 32 || code == 67) && b.len() >= 40 {
            let ic = rd16(26);
            let sub = if ic == 91 && b.len() > 40 { b[40] as i32 } else { -1 };
            inner = Some((ic, sub));
        }
        View { code, client_id: rd32(8), p1: rd32(12), p2: rd32(16), inner }
    }
    pub fn describe(&self) -> String {
        let mut s = format!("code {} (client {}, p1 {}, p2 {})", self.code, self.client_id, self.p1, self.p2);
        if let Some((c, sub)) = self.inner {
            s.push_str(&format!(" inner {c}"));
            if sub >= 0 {
                s.push_str(&format!(" sub {sub}"));
            }
        }
        s
    }
}

/// The fake socket: every packet the core sends is captured with its connection.
struct Capture {
    conn: i32,
    out: Rc<RefCell<Vec<(i32, Vec<u8>)>>>,
}

impl Transport for Capture {
    fn send(&self, bytes: Vec<u8>) {
        self.out.borrow_mut().push((self.conn, bytes));
    }
    fn disconnect(&self) {}
    fn endpoint(&self) -> String {
        format!("replay-conn-{}", self.conn)
    }
}

#[derive(Clone, Debug)]
pub struct Options {
    pub trace: PathBuf,
    /// Settings files (DB connection strings, appSettings), later files override earlier ones.
    pub settings: Vec<PathBuf>,
    /// Working directory holding map/, bomb/ and Languages/.
    pub workdir: PathBuf,
    pub all_diffs: usize,
    pub context: usize,
    pub verbose: bool,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub pass: bool,
    pub compared: usize,
    pub expected: usize,
    pub actual: usize,
    pub divergences: Vec<String>,
    pub first_divergence_step: Option<i64>,
    pub summary: String,
    pub panics: Vec<String>,
}

thread_local! {
    static STEP: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) };
    static PANICS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Records every panic (= a C# exception, usually caught by a ported try/catch) with its step.
fn install_panic_hook(verbose: bool) {
    std::panic::set_hook(Box::new(move |info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "?".to_string()
        };
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let step = STEP.with(|s| s.get());
        let line = format!("step {step}: {msg} at {loc}");
        if verbose {
            eprintln!("panic {line}\n{}", std::backtrace::Backtrace::force_capture());
        }
        PANICS.with(|p| p.borrow_mut().push(line));
    }));
}

fn parse_epoch(s: &str) -> anyhow::Result<NaiveDateTime> {
    Ok(NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.3f")?)
}

/// Compares one actual packet with one expected record.
fn same(exp: &Rec, conn: i32, bytes: &[u8]) -> bool {
    if exp.conn != conn {
        return false;
    }
    if exp.skip_bytes {
        // WIND_PIC: compare the connection, outer header ids, inner code and sub only
        let (a, b) = (View::of(&exp.bytes), View::of(bytes));
        return a == b;
    }
    exp.bytes == bytes
}

fn first_diff(a: &[u8], b: &[u8]) -> usize {
    let n = a.len().min(b.len());
    // checksums (outer 4..6, inner 24..26) only echo a later difference: report the content byte
    let skip = |i: usize| (4..6).contains(&i) || (24..26).contains(&i);
    (0..n).find(|&i| a[i] != b[i] && !skip(i)).or_else(|| (0..n).find(|&i| a[i] != b[i])).unwrap_or(n)
}

fn hex_window(b: &[u8], at: usize) -> String {
    let start = at.saturating_sub(8);
    let end = (at + 24).min(b.len());
    if start >= end {
        return "(end)".to_string();
    }
    format!("[{start}..{end}] {}", hex(&b[start..end]))
}

/// Runs one trace in this process (the core's statics are per process: one trace per process).
pub fn run(opts: &Options) -> anyhow::Result<Outcome> {
    let trace = Trace::load(&opts.trace)?;
    let h = &trace.header;
    let seed = h["seed"].as_i64().ok_or_else(|| anyhow::anyhow!("header: no seed"))? as i32;
    let end_step = h["end_step"].as_i64().ok_or_else(|| anyhow::anyhow!("header: no end_step"))?;
    let step_ms = h["step_ms"].as_i64().unwrap_or(20);
    let game_tick_every = h["game_tick_every"].as_i64().unwrap_or(2);
    let t0 = h["t0_tick"].as_i64().unwrap_or(1_000_000);
    let epoch0 = parse_epoch(h["epoch0"].as_str().unwrap_or("2026-01-05T10:00:00.000"))?;
    let key = crate::rsa_xml::from_xml(h["rsa_key_xml"].as_str().ok_or_else(|| anyhow::anyhow!("header: no rsa_key_xml"))?)?;

    install_panic_hook(opts.verbose);
    crate::console::mute(!opts.verbose);

    // Settings: the files, then the trace's recorded app_settings on top.
    let mut settings = AppSettings::load(&opts.settings)?;
    if let Some(m) = h["app_settings"].as_object() {
        for (k, v) in m {
            if let Some(v) = v.as_str() {
                settings.set(k, v);
            }
        }
    }
    std::env::set_current_dir(&opts.workdir).map_err(|e| anyhow::anyhow!("workdir {}: {e}", opts.workdir.display()))?;
    crate::db::install(&settings)?;

    // fight-harness.md 3: hooks (pre-seed stream, clock at T0), managers, type initializers, seed.
    clock::set_virtual(epoch0 - chrono::Duration::milliseconds(t0), t0);
    rnd::seed(0);
    crate::fight_server::init_managers()?;
    crate::fight_server::run_type_initializers();
    clock::set_virtual_ticks(t0);
    rnd::seed(seed);

    let out: Rc<RefCell<Vec<(i32, Vec<u8>)>>> = Rc::new(RefCell::new(Vec::new()));
    let conns: Vec<Rc<ServerClient>> = (0..2).map(|c| ServerClient::new(c, Box::new(Capture { conn: c, out: out.clone() }))).collect();

    let mut inputs: VecDeque<&Rec> = trace.recs.iter().filter(|r| r.dir == "in").collect();
    let expected: Vec<&Rec> = trace.recs.iter().filter(|r| r.dir == "out").collect();
    let mut oc = Outcome { expected: expected.len(), ..Default::default() };
    let mut ei = 0usize;
    let limit = opts.all_diffs.max(1);

    let context_of = |exp_line: usize| -> String {
        let mut lines = Vec::new();
        let recs: Vec<&Rec> = trace.recs.iter().filter(|r| (r.dir == "in" || r.dir == "out") && r.line < exp_line).collect();
        for r in recs.iter().rev().take(opts.context).rev() {
            lines.push(format!("      line {} step {} {:>3} conn {} {}", r.line, r.step, r.dir, r.conn, View::of(&r.bytes).describe()));
        }
        lines.join("\n")
    };

    'steps: for step in 0..=end_step {
        STEP.with(|s| s.set(step));
        let now = t0 + step_ms * step;
        clock::set_virtual_ticks(now);
        if step == 0 {
            proxy_room_mgr::set_next_ticks(now, now);
            game_mgr::set_next_sweep_tick(now);
            for c in conns.iter() {
                c.on_connect(key.clone());
            }
        }
        while let Some(r) = inputs.front() {
            if r.step != step {
                break;
            }
            let r = inputs.pop_front().unwrap();
            conns[r.conn as usize].receive(&r.bytes);
        }
        proxy_room_mgr::room_tick(now);
        if step % game_tick_every == 0 {
            game_mgr::game_tick(now);
        }
        let produced: Vec<(i32, Vec<u8>)> = std::mem::take(&mut *out.borrow_mut());
        for (conn, bytes) in produced {
            oc.actual += 1;
            let exp = expected.get(ei).copied();
            ei += 1;
            match exp {
                Some(e) if e.step == step && same(e, conn, &bytes) => {
                    oc.compared += 1;
                }
                Some(e) => {
                    let (ve, va) = (View::of(&e.bytes), View::of(&bytes));
                    let at = first_diff(&e.bytes, &bytes);
                    let mut d = format!(
                        "out #{} (trace line {}): expected step {} conn {} {} len {}\n    actual   step {} conn {} {} len {}",
                        ei - 1,
                        e.line,
                        e.step,
                        e.conn,
                        ve.describe(),
                        e.bytes.len(),
                        step,
                        conn,
                        va.describe(),
                        bytes.len()
                    );
                    if !e.skip_bytes {
                        d.push_str(&format!("\n    first differing byte {at}\n    expected {}\n    actual   {}", hex_window(&e.bytes, at), hex_window(&bytes, at)));
                    }
                    if opts.context > 0 {
                        d.push_str(&format!("\n    preceding records:\n{}", context_of(e.line)));
                    }
                    if oc.first_divergence_step.is_none() {
                        oc.first_divergence_step = Some(step);
                    }
                    oc.divergences.push(d);
                    if oc.divergences.len() >= limit {
                        break 'steps;
                    }
                }
                None => {
                    let va = View::of(&bytes);
                    if oc.first_divergence_step.is_none() {
                        oc.first_divergence_step = Some(step);
                    }
                    oc.divergences.push(format!("out #{}: unexpected extra packet at step {step} conn {conn} {} len {}", ei - 1, va.describe(), bytes.len()));
                    if oc.divergences.len() >= limit {
                        break 'steps;
                    }
                }
            }
        }
        // an expected packet of this step that never came
        if let Some(e) = expected.get(ei) {
            if e.step <= step {
                let ve = View::of(&e.bytes);
                if oc.first_divergence_step.is_none() {
                    oc.first_divergence_step = Some(step);
                }
                let mut d = format!("out #{ei} (trace line {}): expected step {} conn {} {} len {} -- not sent by step {step}", e.line, e.step, e.conn, ve.describe(), e.bytes.len());
                if opts.context > 0 {
                    d.push_str(&format!("\n    preceding records:\n{}", context_of(e.line)));
                }
                oc.divergences.push(d);
                // resynchronise on the next step's records
                while let Some(e2) = expected.get(ei) {
                    if e2.step <= step {
                        ei += 1;
                    } else {
                        break;
                    }
                }
                if oc.divergences.len() >= limit {
                    break 'steps;
                }
            }
        }
    }
    STEP.with(|s| s.set(-1));
    oc.panics = PANICS.with(|p| p.borrow().clone());
    oc.pass = oc.divergences.is_empty() && oc.compared == expected.len();
    if oc.pass {
        oc.summary = format!("PASS ({} packets, steps 0..={end_step})", oc.compared);
    } else if let Some(s) = oc.first_divergence_step {
        oc.summary = format!("FAIL at step {s} after {} matching packets of {}", oc.compared, expected.len());
    } else {
        oc.summary = format!("FAIL: {} of {} packets matched", oc.compared, expected.len());
    }
    Ok(oc)
}
