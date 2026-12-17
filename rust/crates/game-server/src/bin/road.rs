//! Road.Service in Rust (C#: Road.Service/Program.cs + Actions/ConsoleStart.cs + Game.Server
//! GameServer.Start), phase 1.
//!
//! usage: road [Road.Service.dll.config [appSettings.local.config ...]]
//! (default: those two files in the current directory). The working directory becomes the first
//! file's folder (battle.xml and Languages/ are there, as next to the .NET service).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ddt_core::{AppSettings, Db, DbName};
use game_server::config::GameServerConfig;
use game_server::world::{Edictum, World};
use game_server::{battle, center, client};

/// GameServer.InitComponent: "<text>: <state>", false stops the start.
fn init_component(ok: bool, text: &str) -> anyhow::Result<()> {
    tracing::info!("{text}: {}", if ok { "True" } else { "False" });
    if ok {
        Ok(())
    } else {
        anyhow::bail!("{text} failed")
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_target(false)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .init();
    let mut files: Vec<PathBuf> = std::env::args().skip(1).filter(|a| !a.starts_with('-')).map(PathBuf::from).collect();
    if files.is_empty() {
        files = vec![PathBuf::from("Road.Service.dll.config"), PathBuf::from("appSettings.local.config")];
    }
    let files: Vec<PathBuf> = files.iter().map(|f| std::fs::canonicalize(f).unwrap_or_else(|_| f.clone())).collect();
    let settings = match AppSettings::load(&files) {
        Ok(s) => s,
        Err(e) => {
            println!("{e:#}");
            return;
        }
    };
    if let Some(dir) = files[0].parent() {
        if let Err(e) = std::env::set_current_dir(dir) {
            tracing::error!("cd {}: {e}", dir.display());
        }
    }
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().thread_name("road").build() {
        Ok(rt) => rt,
        Err(e) => {
            tracing::error!("runtime: {e}");
            return;
        }
    };
    if let Err(e) = rt.block_on(start(settings)) {
        tracing::error!("Failed to start the server: {e:#}");
        std::process::exit(1);
    }
}

/// GameServer.Start (the components phase 1 needs, in the C# order).
async fn start(settings: AppSettings) -> anyhow::Result<()> {
    let mut config = GameServerConfig::load(&settings);
    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.ip.trim(), config.port)).await;
    if let Err(e) = &listener {
        tracing::error!("InitSocket: {e}");
    }
    init_component(listener.is_ok(), &format!("InitSocket Port: {}", config.port))?;
    let listener = listener?;
    let db = Db::new(&settings)?;
    config.load_service_single(&db).await;
    // ItemMgr.Init: SP_Items_All (cross-zone DB)
    let items = db.call(DbName::Game, "SP_Items_All", &[]).await;
    init_component(items.is_ok(), "ItemMgr Init")?;
    let mut templates = HashMap::new();
    let mut suit_ids = HashMap::new();
    let mut template_rows = HashMap::new();
    let mut template_order = Vec::new();
    for r in items?.rows() {
        if !template_rows.contains_key(&r.i32("TemplateID")) {
            template_order.push(r.i32("TemplateID"));
        }
        template_rows.entry(r.i32("TemplateID")).or_insert_with(|| r.clone());
        if r.i32("SuitId") > 0 {
            suit_ids.insert(r.i32("TemplateID"), r.i32("SuitId"));
        }
        let t = game_logic::mgr::item_mgr::init_item_template_info(r);
        templates.entry(t.template_id).or_insert_with(|| &*Box::leak(Box::new(t)));
    }
    let lang_path = settings.get("LanguagePath", "Languages/Language-vn.txt");
    let lang = ddt_core::lang::Language::load(std::path::Path::new(&lang_path));
    init_component(!lang.is_empty(), "LanguageMgr Init")?;
    // ShopMgr.Init (SP_Shop_All + SP_ShopGoodsShowList_All, game DB)
    let shop = db.call(DbName::Game, "SP_Shop_All", &[]).await;
    let show = db.call(DbName::Game, "SP_ShopGoodsShowList_All", &[]).await;
    init_component(shop.is_ok() && show.is_ok(), "ShopMgr Init")?;
    let mut shop_items = HashMap::new();
    for r in shop?.rows() {
        shop_items.entry(r.i32("ID")).or_insert_with(|| r.clone());
    }
    let shop_show_ids = show?.rows().iter().map(|r| r.i32("ShopId")).collect();
    let rsa = ddt_core::rsa_xml::from_xml(&config.private_key)?;
    let game_props = World::load_game_props(&db).await;
    // WorldMgr.Init: the notices (ProduceBussiness.GetAllEdictum)
    let edictums = match db.call(DbName::Game, "SP_Edictum_All", &[]).await {
        Ok(r) => r.rows().iter().filter_map(|r| Some(Edictum { id: r.i32("ID"), begin: r.opt_dt("BeginDate")?, end: r.opt_dt("EndDate")? })).collect(),
        Err(e) => {
            tracing::error!("GetAllEdictum: {e:#}");
            Vec::new()
        }
    };
    init_component(true, "WorldMgr Init")?;
    // LevelMgr, ExerciseMgr, NewTitleMgr, TotemMgr, PveInfoMgr
    let tables = game_server::world::Tables::load(&db).await;
    init_component(!tables.levels.is_empty(), "LevelMgr Init")?;
    let world = Arc::new(World {
        settings,
        config,
        db,
        http: reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?,
        lang,
        rsa,
        templates,
        suit_ids,
        template_rows,
        template_order,
        shop_items,
        shop_show_ids,
        game_props,
        tables,
        rank_dates: parking_lot::Mutex::new(HashMap::new()),
        waiting_room: parking_lot::Mutex::new(Vec::new()),
        edictums: parking_lot::Mutex::new(edictums),
        luck_star_records: parking_lot::Mutex::new(Vec::new()),
        center: parking_lot::Mutex::new(None),
        login: parking_lot::Mutex::new(HashMap::new()),
        players: parking_lot::Mutex::new(HashMap::new()),
        rng: Arc::new(parking_lot::Mutex::new(ddt_core::net::NetRandom::new(game_server::world::rng_seed()))),
        little: Default::default(),
        boss: Default::default(),
    });
    // RankMgr.Init: UpdateRank + rank dates now, then every hour
    world.reload_ranks().await;
    init_component(true, "RankMgr Init")?;
    {
        let w = world.clone();
        tokio::spawn(async move {
            let every = Duration::from_secs(3600);
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                w.reload_ranks().await;
            }
        });
    }
    // ConsortiaMgr.Init + ConsortiaExtraMgr.Init (guild levels for the guild handlers)
    let ok = game_server::consortia::init(&world).await;
    init_component(ok, "ConsortiaMgr Init")?;
    let battles = battle::setup();
    // RoomMgr.Setup + GameMgr.Setup (the room task needs the battle servers: started here)
    game_server::rooms::start(world.clone(), battles.clone(), world.config.max_room_count);
    init_component(true, "RoomMgr.Setup")?;
    // GameMgr.Setup + Start: the engine's managers and the game thread (Freedom / PvE games)
    let box_level = world.prop_i32("BoxAppearCondition");
    let (settings, server_id) = (world.settings.clone(), world.config.server_id);
    let ok = tokio::task::spawn_blocking(move || game_server::games::setup(settings, server_id, box_level)).await?;
    init_component(ok, "GameMgr.Start()")?;
    init_component(true, "BattleMgr Setup")?;
    // InitGlobalTimer: the ping check (players + Center) every PingCheckInterval minutes
    {
        let w = world.clone();
        let every = Duration::from_secs(w.config.ping_check_interval * 60);
        tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                tracing::info!("Begin ping check....");
                let clients: Vec<_> = w.players.lock().values().cloned().collect();
                for c in clients {
                    if let Some(p) = c.player() {
                        p.send_ping();
                    }
                }
                tracing::info!("End ping check....");
                tracing::info!("Begin ping center check....");
                center::send_ping_center(&w);
                tracing::info!("End ping center check....");
            }
        });
    }
    // SaveTimerProc: every DBAutosaveInterval minutes, SavePlayerInfo + SaveIntoDatabase of each player
    {
        let w = world.clone();
        let every = Duration::from_secs(w.config.db_save_interval * 60);
        tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                tracing::info!("Saving database...");
                let start = std::time::Instant::now();
                let clients: Vec<_> = w.players.lock().values().cloned().collect();
                let mut n = 0;
                for c in clients {
                    if let Some(p) = c.player() {
                        p.save(&w).await;
                        n += 1;
                    }
                }
                tracing::info!("Saving database complete!");
                tracing::info!("Saved all databases and {n} players in {}ms", start.elapsed().as_millis());
            }
        });
    }
    // BuffScanTimerProc: every minute, BufferList.Update of each player
    {
        let w = world.clone();
        let every = Duration::from_secs(60);
        tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
            loop {
                t.tick().await;
                tracing::info!("Buff Scaning ...");
                let start = std::time::Instant::now();
                let clients: Vec<_> = w.players.lock().values().cloned().collect();
                let mut n = 0;
                for c in clients {
                    if let Some(p) = c.player() {
                        let mut g = p.data.lock().await;
                        if let Some(d) = g.as_mut() {
                            game_server::buffer::update(&w, &c, d);
                            n += 1;
                        }
                    }
                }
                tracing::info!("Buff Scan complete!");
                tracing::info!("Buff all {n} players in {}ms", start.elapsed().as_millis());
            }
        });
    }
    // m_LittleGameScanTimer: LittleGameScan at the next minute, then every minute
    {
        let w = world.clone();
        let first = Duration::from_millis(60_000 - u64::from(chrono::Timelike::second(&chrono::Local::now())) * 1000);
        tokio::spawn(async move {
            let mut t = tokio::time::interval_at(tokio::time::Instant::now() + first, Duration::from_secs(60));
            loop {
                t.tick().await;
                game_server::little_game::scan(&w);
            }
        });
    }
    init_component(true, "Init Global Timers")?;
    init_component(center::init_login_server(&world).await, "Login To CenterServer")?;
    battle::start(&battles);
    init_component(game_server::ring::start(&battles), "AutoBot Init")?;
    // RobotManager.Init: no robots (countBot = 0, countRoom = 0)
    init_component(true, "RobotManager Start")?;
    init_component(game_server::little_game::init(&world), "LittleGameWorldMgr Init")?;
    tokio::spawn(client::listen(world.clone(), listener));
    init_component(true, "base.Start()")?;
    tracing::info!("GameServer is now open for connections!");
    // ConsoleStart: wait for Ctrl-C / SIGTERM
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
    // GameServer.Stop: the players are saved before the process ends
    let clients: Vec<_> = world.players.lock().values().cloned().collect();
    for c in clients {
        if let Some(p) = c.player() {
            p.save(&world).await;
        }
    }
    tracing::info!("Server Stopped!");
    Ok(())
}
