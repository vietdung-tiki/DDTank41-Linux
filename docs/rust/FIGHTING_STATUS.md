# Fighting port: status (paused 2026-12-06)

## Done
- `rust/crates/game-logic`: engine fully ported (pet effects still `todo!`, unreachable in Fighting).
  Fixes made while wiring the server: ProduceBussiness/MapBussiness loaders read the cross-zone DB
  (`crosszoneString`, they are `BaseCrossBussiness`); `mgr::read_proc` now goes through
  `bussiness::set_db` (one DB hook, `set_proc_hook` removed); AppSettings lookups are case-insensitive;
  `GamePlayer::as_any` for C#'s `PlayerDetail as ProxyPlayer`.
- `rust/crates/fighting`: literal port of Fighting.Server (ServerClient, ProxyRoom/ProxyRoomMgr + actions,
  GameMgr, ProxyPlayer/ProxyPlayerInfo, GuildMgr, FightServerConfig, FightServer.Start order). Core =
  single-threaded state machine (thread-local statics; `ServerClient::receive`, `proxy_room_mgr::room_tick`,
  `game_mgr::game_tick`); `net.rs` = tokio TCP + one core thread running the 20 ms / 40 ms loops.
  - binary `fighting [Fighting.Service.dll.config appSettings.local.config]`: same ready line
    `GameServer is now open for connections!`; console `list -client|-room|-game`, `exit`.
  - binary `fight-replay` (see fight-harness.md "Rust replay").
- Replay: **20/20 traces pass** (rust/crates/fighting/REPLAY_STATUS.md).

## Resume
```sh
cd /private/tmp/claude-501/s/034750785961/scratchpad/center/stack && docker compose start mariadb   # ddtrs only
# settings: copy tools/FightHarness/bin/Release/net8.0/appSettings.local.config with
#   Server=mariadb;Port=16207 -> Server=127.0.0.1;Port=16407 (scratchpad/fightrs/db.config, not in the repo)
cd rust && CARGO_TARGET_DIR=$HOME/.cache/ddt-wp-target cargo build -p fighting
$HOME/.cache/ddt-wp-target/debug/fight-replay <dir or trace.jsonl> --db <db.config> [--all-diffs N] [--verbose]
```

## Open issues / next steps
- `fighting` binary not yet run against a real Road (only the replay exercised the core); deploy hook
  `DDTANK_FIGHT_IMPL=rust` (plan phase 5) not done.
- More coverage: generate more/larger traces (more seeds, `--players 4`, longer games) with the C# harness and replay them.
- WIND_PIC PNGs are not rendered like SkiaSharp (bytes skipped by the comparison by design).
- `ItemInfo.IsUsed` is not ported; the 48 packet writes false (true for every item the battle creates).
- Production pacing in `net.rs` is a simplification of the C# balance/sleep scheme.
