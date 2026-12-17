# Phase 6: games run inside Road (PvE + Freedom PvP), plan

Status 2026-12-17: phases 1-5 of GAMESERVER_PLAN.md are ported (5c EventLiveInventory left). Nothing below is
started.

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

## Open questions (for the user)

- Order: Freedom PvP host first (smaller), or straight to PvE?
- Work split: one agent at a time, or the Fighting-port style (skeleton by one author, then one agent per file
  group in parallel)? The parallel style is faster but costs much more usage.
