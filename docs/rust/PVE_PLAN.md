# Phase 6: games run inside Road (PvE + Freedom PvP), plan

Status 2026-12-17: phases 1-5 of GAMESERVER_PLAN.md are ported (5c EventLiveInventory left). Step 4 (Freedom PvP
host) is done, see ROAD_STATUS.md "Phase 6a"; PvE (steps 1, 5) is next.

## What C# does

- `Game.Server/Games/GameMgr.cs` (Road's own GameMgr, not Fighting's): one thread, 40 ms loop, `UpdateGames(tick)`
  over `m_games`, stopped games cleared every CLEAR_GAME_INTERVAL on the thread pool.
- `StartGameAction` (room thread) starts two kinds of local games:
  - **Freedom** rooms: `GameMgr.StartPVPGame` (a `PVPGame` in Road, not sent to Fighting). Rust road answers
    "StartGameAction.noBattleServe" today.
  - **PvE** room types and Academy: `GameMgr.StartPVEGame` (PveInfoMgr picks the PveInfo, `new PVEGame(...)`,
    `Prepare()` on the room thread), plus the PvE ally bots (`RingStationMgr.CreatePveAllyBots`). Rust road answers
    "Chưa mở hoặc đã đóng！".
- The players are the real `GamePlayer` objects (`GamePlayer : IGamePlayer`): the engine calls them directly from
  the game thread (AddGP, AddGold, quest/achievement events, drops, SendTCP, bags, buffers, FightBuffs, Pet).
  Fighting's `ProxyPlayer` turns the same calls into packets to Road; Road's local games do not.
- Client packets of a local game (GAME_CMD 91 and friends) go to `game.ProcessData` from the client thread, which
  queues them for the game thread.

## Size

- Game.Logic PVE-only: 6,242 lines / 61 files (PVEGame 2,338, AI brains / mission control, PvE actions, SimpleNpc /
  SimpleBoss / living types, CheckPVEGameStateAction). Sizing per file: `game-logic-sizing.md`.
- Pet effects (`PetEffects/`, ~27.6k lines, `todo!` in crate `game-logic`): unreachable in Fighting, reachable in
  Road (PetMgr is initialised and players bring pets into PvE).
- The managers PvE needs on top of what Fighting loads: PveInfoMgr, MissionInfoMgr, NPCInfoMgr, NpcStatementsMgr,
  LuaMgr (if used), drop tables for mission/boss drops.
- Phase 7, the scripts: GameServerScript/AI (NPC 45.3k, Messions 25.1k, Game 2.3k lines). No dungeon runs without
  its mission script and NPC brains, so phase 6 needs the scripts of at least one dungeon to be testable.

## Proposed design

1. **Engine:** extend crate `game-logic` with the PVE half, same porting rules as FIGHTING_PLAN.md (literal, `Rc` +
   `Cell`/`RefCell`, one game thread). Pet effects filled in the same way.
2. **Host in road:** a dedicated std thread = GameMgr (40 ms loop, the C# pacing), fed by a channel: start game
   (from the room task), client game packets, stop. Results back to the room task (game created / stopped) through
   `rooms::post`.
3. **Players:** `RoadPlayer: IGamePlayer` wrapping the road player. Engine callbacks run on the game thread and
   need the player's `PlayerData`: they take it with `blocking_lock` (allowed on a std thread). Rule to avoid
   deadlocks: no tokio task waits for the game thread while holding a player's data lock (same rule the room task
   already follows). Packets go out through the player's `ClientHandle` directly.
4. **Freedom PvP first:** it reuses the ported PvP engine and checks the host (thread, RoadPlayer, rewards) before
   the PvE code exists. Verify with the scenario harness against C# (two-player Freedom room).
5. **First dungeon:** port the scripts of one small dungeon (the freshman / first normal dungeon) with phase 6, to
   have an end-to-end PvE test; then phase 7 goes dungeon by dungeon.
6. **Determinism:** C# Det (shared seeded Random, virtual clock) already exists for Fighting; replay traces of PvE
   games can be produced the same way (`tools/FightHarness` extended to PVEGame) for byte-for-byte checks.

## Decisions (2026-12-17)

- Freedom PvP host first, then PvE.
- One part at a time, no parallel multi-agent port.

## PvE parts (2026-12-17)

First test dungeon: **FightLab 1001 "Cách đánh góc 20" simple** (room type FightLab, game script
`FightLabTwentySimple`, one mission 102 = `FLSS102`, NPC 4 "Bia" = `NullAi`): fixed NPC positions, ~250
script lines. Then AntCave simple (PveInfo 2: `AntCaveSimpleGame`, missions 2001/2002 = `KD1120`/`KD1121`).

- **6b-1 data (done):** PveInfo / MissionInfo / NpcInfo + PveInfoMgr / MissionInfoMgr / NPCInfoMgr in crate
  `game-logic`, loaded by Road's engine init in GameServer.Start order. Also CardBuffMgr (C# Road inits it,
  Rust Road did not: card sets were missing in Freedom games). `NpcInfo.speed` is an atomic: a script writes it
  on the shared instance (TV*12001.cs:108).
- **6b-2 engine types (done):** PVEGame data on BaseGame (`is_pve_game()` real), SimpleNpc / SimpleBoss /
  SimpleWingBoss, Layer / Ball / Board / TransmissionGate, the AI base classes (ABrain, AMissionControl,
  APVEGameControl, the Simple* defaults) and a script registry replacing `ScriptMgr.CreateInstance(name)`.
  Design: one `BaseGame` struct with `is_pve` + `pve: PveGameData` (`BaseGame::new_pve` = PVEGame ctor);
  PVEGame methods are `impl BaseGame` in `pve_game.rs`, names that clash with PVPGame/BaseGame get `pve_`
  (`pve_next_turn`, `pve_stop`, ...); `add_living` dispatched to its PVE override in 6b-2, the other
  overrides (`check_state`, `stop`, `remove_player`, `take_card`, `minus_delays`, `can_add_player`,
  `add_player`, `mission_start`, `stop_time_out`, `dispose`) are wired in 6b-3. SimpleNpc / SimpleBoss follow
  the Player pattern (data + PhysObj/LivingObj/TurnedLivingObj impls, `as_simple_npc()` / `as_simple_boss()` /
  `as_simple_wing_boss()` casts); SimpleWingBoss is a SimpleBoss with `wing == true` (it only adds
  StartFalling). Scripts are traits whose provided methods are the (empty) C# base bodies; `Game`/`Body` are
  `Weak`s; the game owns its game/mission AI and every NPC owns its brain. `ai::script_mgr::register(full
  name, fn() -> ScriptInstance)` fills the registry; unknown name -> None -> `Simple*` fallback, null/empty
  name panics like `Assembly.GetType`. The `Simple*` singletons are thread-locals. `PhysicalObj.Type` is now
  a trait virtual (this also fixes the Box type in packet 91/48: C# sends `Box.Type`, the port sent 0).
- **6b-3 PVEGame logic (done):** PVEGame.cs complete, CheckPVEGameStateAction, Focus actions, the PvE Living
  actions (Beat, BeatDirect, MoveTo, Jump, FlyTo, RangeAttacking) and every "PVE only" branch left in
  BaseGame / Living / TurnedLiving / Player / SimpleBomb / Map / effects / card effects / commands. The
  PVEGame overrides dispatch from the BaseGame names on `is_pve_game()`. Road must call `setup_missions(ids)`
  before `prepare()`; an unregistered mission script panics in PrepareNewSession while players are in the
  game (C# bug, CSHARP_BUGS_TODO.md). Ally bots (`is_auto_bot`) play through `BotCommand::play_pve_turn`.
- **6b-4 Road host (done, 2026-12-17):** `games::start_pve` (GameMgr.StartPVEGame), StartGameAction's PvE
  branch (WaitingPveRestart, UpdatePveRoomTimeMode, ally bots = PveBotPlayer), 82 -> StartGameMissionAction
  (`games::mission_start`), GameStart's FightLab / PvE permission checks, RoadPlayer's PvE IGamePlayer methods
  (permissions, OnMissionOver quest events, UpdateBarrier, ResetRoom, PVERewardNotice, AddHonor,
  Update/OutLabyrinth). Rooms whose game script is not registered are refused (Rust-only). Details in
  ROAD_STATUS.md "Phase 6b".
- **6b-5 scripts of FightLab 1001 (done, 2026-12-17):** crate `game-scripts` (`register_all()`):
  FightLabTwentySimple/Normal/Hard, FLSS102 / FLNS112 / FLHS122, NullAi; test `tests/fight_lab_1001.rs`.
  Still to do: the end-to-end scenario against C# (two AIR clients), then AntCave.
- **Pet effects** (todo! today, reachable in Road for Freedom too): separate part, after the first dungeon.
