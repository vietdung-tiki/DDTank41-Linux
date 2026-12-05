//! CenterServer.InitGlobalTimers: the periodic jobs. Each System.Threading.Timer had
//! dueTime == period, so the first run is one period after start. Calling `start` again (reload
//! "server") replaces the running jobs with the new intervals, like Timer.Change.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use ddt_core::packet::Packet;
use ddt_core::DbName;
use parking_lot::Mutex;
use rand::Rng;
use tokio::task::JoinHandle;

use crate::server::{now, Center};

static JOBS: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

pub fn start(center: Arc<Center>) {
    let minutes = |key: &str, default: i64| Duration::from_millis((center.setting_i64(key, default).max(0) as u64) * 60_000);
    let mut jobs = JOBS.lock();
    for j in jobs.drain(..) {
        j.abort();
    }
    jobs.push(every(minutes("SaveInterval", 1), center.clone(), |c| async move { save(&c).await }));
    jobs.push(every(minutes("SystemNoticeInterval", 2), center.clone(), |c| async move { system_notice(&c) }));
    jobs.push(every(minutes("LoginLapseInterval", 1), center.clone(), |c| async move { c.login_lapse() }));
    // SaveRecordProc: LogMgr is never set up, so only the registration count is reset.
    jobs.push(every(minutes("SaveRecordInterval", 1), center.clone(), |c| async move { c.state.lock().reg_count = 0 }));
    jobs.push(every(minutes("ScanAuctionInterval", 60), center.clone(), |c| async move { scan_auction(&c).await }));
    jobs.push(every(minutes("ScanMailInterval", 60), center.clone(), |c| async move { scan_mail(&c).await }));
    jobs.push(every(minutes("ScanConsortiaInterval", 60), center.clone(), |c| async move { scan_consortia(&c).await }));
    // ScanWorldEventProc -> SendUpdateWorldEvent does nothing in this build.
    jobs.push(every(Duration::from_secs(60), center.clone(), |c| async move { consortia_boss(&c) }));
}

/// A timer with dueTime == period. Period 0: System.Threading.Timer fires once, right away.
fn every<F, Fut>(period: Duration, center: Arc<Center>, f: F) -> JoinHandle<()>
where
    F: Fn(Arc<Center>) -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    tokio::spawn(async move {
        if period.is_zero() {
            f(center).await;
            return;
        }
        let mut t = tokio::time::interval_at(tokio::time::Instant::now() + period, period);
        t.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            t.tick().await;
            f(center.clone()).await;
        }
    })
}

/// SaveTimerProc.
pub async fn save(c: &Center) {
    tracing::info!("Saving database...");
    let t = std::time::Instant::now();
    c.save_servers().await;
    tracing::info!("Saving database complete!");
    tracing::info!("Saved all databases {}ms", t.elapsed().as_millis());
}

fn system_notice(c: &Center) {
    let msg = {
        let st = c.state.lock();
        let list = st.world.as_ref().map(|w| &w.notices[..]).unwrap_or(&[]);
        if list.is_empty() {
            return;
        }
        list[rand::thread_rng().gen_range(0..list.len())].clone()
    };
    c.send_system_notice(&msg);
}

/// Sends `make(id)` to every server for each id of a comma-separated list. int.Parse throws on a
/// bad entry and the C# proc stops there, so does this.
fn notify_ids(c: &Center, ids: &str, make: impl Fn(i32) -> Packet) {
    for s in ids.split(',').filter(|s| !s.is_empty()) {
        let Ok(id) = s.trim().parse::<i32>() else {
            tracing::error!("Scan: bad id {s:?}");
            return;
        };
        c.send_to_all(&mut make(id), None);
    }
}

fn mail_packet(id: i32) -> Packet {
    let mut pkg = Packet::new(117);
    pkg.write_int(id);
    pkg.write_int(1);
    pkg
}

async fn scan_auction(c: &Center) {
    let cess = *c.cess.lock();
    match c.db.call(DbName::Player, "SP_Auction_Scan", &[("@Cess", cess.into())]).await {
        Ok(r) => {
            notify_ids(c, &r.out_str("@NoticeUserID").unwrap_or_default(), mail_packet);
            tracing::info!("Scan Auction complete!");
        }
        Err(e) => tracing::error!("ScanAuctionProc: {e}"),
    }
}

async fn scan_mail(c: &Center) {
    match c.db.call(DbName::Player, "SP_Mail_Scan", &[]).await {
        Ok(r) => {
            notify_ids(c, &r.out_str("@NoticeUserID").unwrap_or_default(), mail_packet);
            tracing::info!("Scan Mail complete!");
        }
        Err(e) => tracing::error!("ScanMailProc: {e}"),
    }
}

async fn scan_consortia(c: &Center) {
    match c.db.call(DbName::Player, "SP_Consortia_Scan", &[]).await {
        Ok(r) => {
            if r.ret() == Some(0) {
                notify_ids(c, &r.out_str("@NoticeID").unwrap_or_default(), |id| {
                    let mut pkg = Packet::new(128);
                    pkg.write_byte(2);
                    pkg.write_int(id);
                    pkg
                });
            }
            tracing::info!("Scan Consortia complete!");
        }
        Err(e) => tracing::error!("ScanConsortiaProc: {e}"),
    }
}

/// ScanConsortiabossProc: ConsortiaBossMgr.UpdateTime, then every 6th run the guilds whose boss
/// award is due (code 185).
fn consortia_boss(c: &Center) {
    let t = now();
    let award = {
        let mut st = c.state.lock();
        for cs in st.consortia.values_mut() {
            if cs.end_time < t {
                crate::client::close_consortia(cs, false);
            }
            if cs.last_open_boss.date() < t.date() && cs.boss_state == 2 {
                cs.boss_state = 0;
                cs.is_boss_die = false;
            }
        }
        st.time_checking_award += 1;
        if st.time_checking_award > 5 {
            st.time_checking_award = 0;
            let ids: Vec<i32> = st
                .consortia
                .values_mut()
                .filter(|cs| cs.is_send_award)
                .map(|cs| {
                    cs.is_send_award = false;
                    cs.consortia_id
                })
                .collect();
            Some(ids)
        } else {
            None
        }
    };
    if let Some(ids) = award {
        let mut pkg = Packet::new(185);
        pkg.write_int(ids.len() as i32);
        for id in ids {
            pkg.write_int(id);
        }
        c.send_to_all(&mut pkg, None);
        tracing::info!("Scan Consortiaboss award complete!");
    }
}
