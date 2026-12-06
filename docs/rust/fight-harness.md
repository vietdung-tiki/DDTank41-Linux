# FightHarness: deterministic replay of Fighting.Server (spec for the Rust harness)

`tools/FightHarness` runs the **real** C# Fighting.Server + Game.Logic code in one thread under a virtual
clock and one seeded shared `System.Random`, at the Road <-> Fighting protocol boundary
(`docs/rust/fighting-protocol.md`). A scripted "Road bot" plays Road's side. Every packet Road sends ("in") and
every packet Fighting sends ("out") is written to a JSONL trace with the step it happened at. The Rust harness
replays the "in" records at the same steps and must reproduce the "out" records byte for byte.

Background: `docs/rust/game-logic-engine.md` section 4 (nondeterminism inventory) and 4.8 (the hooks).

## 1. The C# hooks (production unchanged)

`SqlDataProvider/Determinism/Det.cs`:

| Member | Production (hooks null) | Harness |
|---|---|---|
| `Det.SharedRandom` | null | `new Random(seed)` (Net5CompatSeedImpl) |
| `Det.TickSource` | null | virtual ms clock |
| `Det.NowSource` | null | `Epoch0 + (tick - T0)` |
| `Det.NewRandom()` | `new Random()` | a `Random` subclass whose every virtual delegates to `Det.SharedRandom` **as it is at call time** |
| `Det.Now` | `DateTime.Now` | `NowSource()` |
| `Det.TodayAt(s)` | `Convert.ToDateTime(s)` | `NowSource().Date + Convert.ToDateTime(s).TimeOfDay` |

One-line edits (each is the same expression as before when the hooks are null):
- `Game.Logic/TickHelper.cs`: `Det.TickSource != null ? Det.TickSource() : Stopwatch...`.
- `DateTime.Now` -> `Det.Now`: `SqlDataProvider/Data/ItemInfo.cs` (9 sites, incl. `IsValidGoldItem`, `CreateFromTemplate`),
  `Game.Logic/PVPGame.cs` (begin time, gold-time checks, game-over log, START_GAME packet date), `Game.Logic/MapMgr.cs` (`GetWeekDay`).
- `Convert.ToDateTime("hh:mm:ss")` -> `Det.TodayAt(...)`: `PVPGame.cs` gold-time window (rewards).
- `new Random()` -> `Det.NewRandom()`: `BaseGame.cs` (m_random), `Living.cs`, `Effects/AbstractEffect.cs`,
  `PetEffects/AbstractPetEffect.cs`, `CardEffect/AbstractCardEffect.cs`, `Phy/Maps/Map.cs`, `PetEffects/Element/Actives/AE1436.cs`,
  `Actions/LivingRangeAttackingAction.cs`, `Cmd/BotCommand.cs` (4), `PVPGame.cs` (3: LeagueMoney statics, game-over rewards),
  `PetMgr.cs` (2), `NpcStatementsMgr.cs`, `Bussiness/ThreadSafeRandom.cs` (instance and static).

Result under the harness: **one stream**, `new Random(seed)`, consumed in program order by every site of engine.md 4.1
(Streams A-F all merge). The Rust port needs exactly one `NetRandom` (Net5CompatSeedImpl, engine.md 4.0).

## 2. Building and running

The harness needs the .NET 8 SDK, SkiaSharp's native dependencies (fontconfig, for `WindMgr.Init`) and the game DB.

```sh
# once: SDK image + fontconfig/fonts (tools/FightHarness/Dockerfile)
docker build -t ddtank-fightharness - < tools/FightHarness/Dockerfile
# build (from the repo root; colima only mounts paths under $HOME, so mount the real repo path)
docker run --rm -v "$PWD":/src -w /src ddtank-fightharness dotnet build tools/FightHarness/FightHarness.csproj -c Release
# run one seed / seeds 1..K (outputs must be under a mounted path)
docker run --rm --network <db network> -e DDT_DB_HOST=<host> -e DDT_DB_PORT=<port> -e DDT_DB_PASSWORD=... \
  -v "$PWD":/src -w /src ddtank-fightharness \
  dotnet tools/FightHarness/bin/Release/net8.0/FightHarness.dll --seed 1 --steps 60000 --out /src/trace.jsonl [--players 2|3|4]
  ... FightHarness.dll --seeds 20 --steps 60000 --outdir /src/traces [--players N]
```

- DB: env `DDT_DB_HOST` (default 127.0.0.1), `DDT_DB_PORT` (3306), `DDT_DB_USER` (ddtank), `DDT_DB_PASSWORD` (required).
  At startup the harness writes `appSettings.local.config` next to the dll with `conString` (Project_Player34),
  `crosszoneString` (Project_Game34) and `membershipDb` (Db_Membership), same format as `deploy/docker/start.sh`.
- `tools/FightHarness/App.config` = Fighting.Service's App.config without the DB/socket keys (`AutoBotWaitSeconds = 0`).
- The working directory is set to the dll folder, which holds `map/`, `bomb/` (GameData) and `Languages/` (Fighting.Service).
- `--players` default: `2 + seed % 3`. `--seeds K` runs every seed in a **fresh child process** (Fighting.Server keeps
  static state: game/room id counters, manager caches), so a batch trace equals the single-seed trace.
- The project is in `DDTank.Server.Linux.sln` (folder `tools`); the game image only publishes the service projects.

## 3. Startup and the seeding point (exact order)

1. `Main`, first statement (`Harness.InstallHooks`): `Det.SharedRandom = new Random(0)` (the *pre-seed* stream),
   `Det.TickSource = () => now` with `now = T0 = 1_000_000`, `Det.NowSource = () => Epoch0 + (now - T0) ms` with
   `Epoch0 = 2026-01-05 10:00:00.000` (DateTimeKind.Unspecified; packets carry the local components).
   Nothing battle-related is touched before this, so every `Det.NewRandom()` (the managers' ThreadSafeRandoms too) is a proxy.
2. `FightServer.Start` without the listening socket, script compilation and the two threads, same order:
   StartScriptComponents (insert Fighting.Server + Game.Logic assemblies, register global event handlers),
   `ProxyRoomMgr.Setup`, `GameMgr.Setup(0, 4)`, `MapMgr.Init`, `ItemMgr.Init`, `PropItemMgr.Init`, `BallMgr.Init`,
   `BallConfigMgr.Init`, `DropMgr.Init`, `NPCInfoMgr.Init`, `WindMgr.Init`, `LanguageMgr.Setup("")`,
   `GameEventMgr.Notify(ScriptEvent.Loaded)` (CommandMgr/SpellMgr registration). (`GameServerEvent.Started` has no
   handler in these assemblies and is not raised.)
3. Type initializers forced: `PVPGame` (its static `LeagueMoney_Lose/Win` each draw once, `Next(1,3)`/`Next(3,8)`, and
   read appSettings), `BaseGame`, `BattleGame`, `ProxyRoomMgr` (reads `AutoBotWaitSeconds`), `GameMgr`, `ThreadSafeRandom`.
4. **Seeding point**: `now = T0`, `Det.SharedRandom = new Random(seed)`.

Every draw before step 4 (WindMgr's vane rotations, LeagueMoney) comes from the pre-seed stream and is **not** part of
the replayed stream; the LeagueMoney values are never read. The Rust engine starts its single `NetRandom::new(seed)` at
step 0 and must not draw for manager loading.

## 4. The step loop (exact interleaving)

One step = 20 ms (one room-thread iteration). For `step = 0, 1, 2, ...` up to and including the end step:

```
now = T0 + 20 * step            // TickHelper and DateTime.Now read this; constant within the step
if step == 0:
    ProxyRoomMgr.m_nextPickTick = now; ProxyRoomMgr.m_nextClearTick = now; GameMgr.long_0 = now
    for conn in [0, 1]: record {"dir":"connect"}; ServerClient.OnConnect with the fixed RSA key (sends code 0)
deliver every "in" record of this step, in trace order, to its connection's receive path
room tick (ProxyRoomMgr.RoomThread body, inside one try/catch "Room Mgr Thread Error:"):
    ExecuteActions()
    if m_nextPickTick <= now:  m_nextPickTick += 5000; PickUpRooms(now)
    if m_nextClearTick <= now: m_nextClearTick += 250;  ClearRooms(now); ClearAutoBotRooms()
if step % 2 == 0: game tick (GameMgr thread body, one try/catch):
    smethod_1(now)   // every game in m_games order: game.Update(now)
    smethod_2(now)   // if long_0 <= now: long_0 += 60000; remove + Dispose Stopped games
the bot reads this step's outputs and schedules inputs for later steps (not part of the replay)
```

Consequences: pick-ups run at steps 0, 250, 500, ...; clears at the first step with `now >= T0 + 250k`
(steps 0, 13, 25, 38, 50, ...: the counter advances by 250 from its old value, not from `now`); the stopped-game sweep at
steps 0, 3000, 6000, .... `TickHelper` equals the `tick` argument throughout an Update, so `BaseAction`'s
`m_tick = TickHelper + delay` and the Update tick never skew. Inputs delivered at an odd step are queued
(`ProcessData` -> `ProcessPacketAction`) and run at the next even step; codes 36 and 83 act immediately during delivery,
exactly as on the real I/O thread (`docs/rust/fighting-protocol.md` 3.2).

**Inputs** are raw bytes fed to `BaseClient.OnRecv` -> `StreamProcessor.ReceiveBytes` -> `ServerClient.OnRecvPacket`
(framing, strict mode and exception swallowing included). **Outputs** are captured in `ServerClient.SendTCP`
(overridden by `FakeServerClient`): `WriteHeader()` then bytes `[0, Length)`, i.e. what the socket would get, in call order.

Connections: conn 0 = Road's FightServerConnector, conn 1 = Road's RingStation (AutoBot) connector. Both are separate
`ServerClient` instances (own `m_rooms`, own RSA object).

Login: `ServerClient.OnConnect` normally makes a random RSA key. The harness sets the private field to a fixed key
(`rsa_key_xml` in the header, a test key) and calls `SendRSAKey(modulus, exponent)` (code 0: 128-byte modulus + `01 00 01`).
The bot's code-1 body is PKCS#1 v1.5 encryption of `"1,7road"` with padding bytes from the bot RNG, so it is reproducible;
the Rust side decrypts it with the same key. Login only flips `Strict` to false.

## 5. Trace format (JSONL, UTF-8, `\n`)

Line 1, header:
```json
{"type":"header","format":1,"seed":1,"players":3,"max_steps":60000,"end_step":2414,"end_reason":"game_stopped",
 "step_ms":20,"game_tick_every":2,"t0_tick":1000000,"epoch0":"2026-01-05T10:00:00.000","random":"...",
 "map_id":1011,"game_id":0,"connections":[{"conn":0,"role":"road"},{"conn":1,"role":"ringstation"}],
 "login_key":"1,7road","rsa_key_xml":"<RSAKeyValue>...</RSAKeyValue>",
 "app_settings":{"AutoBotWaitSeconds":"0",...},"bot":{"bot_seed":...,"rooms":[...player summaries...]}}
```
Then one record per event, in order:
```json
{"step":0,"dir":"connect","conn":0}
{"step":1,"dir":"in","conn":0,"code":1,"hex":"71ab..."}
{"step":10,"dir":"out","conn":0,"code":67,"inner":91,"sub":101,"hex":"71ab..."}
{"step":10,"dir":"out","conn":0,"code":67,"inner":91,"sub":241,"skip_bytes":true,"hex":"..."}
{"step":0,"dir":"log","level":"ERROR","logger":"Game.Logic.BallMgr","msg":"...","exception":"Type: message"}
```
Last line: `{"type":"end","step":N,"reason":...,"in":..,"out":..,"errors":..,"game_over":bool,"game_stopped":bool}`.

- `hex`: the full packet including the 20-byte header (lowercase).
- `inner`/`sub`: for codes 2, 32, 67 the nested packet's code and, if that is 91, its first body byte (eTankCmdType).
  Convenience only; they are derived from `hex`.
- `step`: the step whose input delivery / room tick / game tick produced (or consumed) the packet.
- `connect`: replay as "the connection opens" (send code 0 with the fixed key).
- `log` records (WARN and above, e.g. `Room Mgr Thread Error:`, `Map update error`, missing bomb files) are
  informational and **not** part of the comparison. Manager-init logs appear first, at step 0, before the connect records.
- Replaying: run steps `0..=end_step`, deliver the "in" records of each step in file order before that step's room tick,
  compare the "out" records (conn, code, bytes) in order.

### Non-portable bytes (`"skip_bytes":true`)
Only the WIND_PIC packets: an outer 67 (or 32) whose inner is code 91 sub 241 (`BaseGame.SendGameWindPic`, sent by
`VaneLoading` at game creation and start). Their body is a PNG rendered by SkiaSharp at `WindMgr.Init` (font, rasteriser,
zlib all platform dependent; the rotation comes from the pre-seed stream). Compare conn, outer code/header ids, inner
code and sub, and the wind id byte if you like, but not the PNG bytes nor the lengths. Everything else is portable
(doubles/floats are LE IEEE, DateTimes come from the virtual clock, strings from the language file / DB).

## 6. The Road bot (generates the inputs; the replayer only needs the recorded bytes)

Bot RNG: `new Random(seed * 7919 + 104729)`, separate from `Det.SharedRandom`. It reads only Fighting's outputs.

Setup (`--players`): 2 = two Road rooms of 1 (orient ids 1 and 2, conn 0); 4 = two rooms of 2; 3 = one Road room of 2 with
`PickUpNpcId` 1..9 and `BotCount = 1`: Fighting asks for an AutoBot with 88 right away (AutoBotWaitSeconds 0), the bot
answers with an AutoBot room (orient 101, `isAutoBot = true`) on conn 1, which `StartBotWithWaitingRoomUnsafe` matches.
All rooms: RoomType Match, GameType Free, no guild, not cross-zone. Room fight powers are within 4%, so `PickUpRooms`
matches the two Road rooms at the step-250 pick-up.

Players (code 64, full layout of fighting-protocol.md 2.4): user ids from 10001, grade 3-9 (15%) or 10-60, random
attack/defence/agility/luck/hp/base doubles, a random main weapon among CategoryID 7 templates whose BallConfig and all four
balls exist, 20% a gold upgrade (another such weapon; begin date before Epoch0, valid 0-30 days, so `IsValidGoldItem`
is valid or expired at the virtual now), 50% a second weapon (CategoryID 17), 0-4 equip effects (CategoryID 11 gems
with Property3 1..26, i.e. `Player.InitBuffer` effects), 0-2 buffers (only echoed in the 186 packet), VIP 0-2, no fight
buffs, **no pet** (a pet makes game creation fail in Fighting), no cards.

Protocol behaviour (delays in steps, from the bot RNG):
- code 0 -> login (code 1) next step; on conn 0, then one 64 per Road room on the following steps.
- 33 -> remembers GamePlayerId; 66 -> remembers the game id; 68 -> room stopped.
- 88 -> AutoBot room 64 on conn 1 after 2-9 steps.
- 36 on conn 0 (prop use request) -> reply 36 after 1-3 steps: ClientID game id, P1 GamePlayerId, P2 template, `result`
  true with 80%. On conn 1 no reply (RingStation does not handle 36), so the 500 ms pause expires.
- 67/32 are delivered to the players of that room / that user (67 skips the `except` player like BattleServer.SendToRoom).
- Game commands are code 2 (ClientID game id) wrapping a code-91 packet with ClientID user id, Parameter1 GamePlayerId.
- GAME_LOAD (91/103): LOAD (16) with 100 after 5-59 steps; humans first send a 10-89 progress half the time.
- TURN (91/6) for the player: AutoBot -> BOT_COMMAND (143) after 10-59 steps. Human, starting 5-49 steps later:
  3% (once per game, only if > 1 human left) exit: code 83 (ClientID game id, P1 GamePlayerId) and the player stops;
  5% chat (code 19, team 30%); 5% idle (the turn times out after 22 s); 8% SKIPNEXT (12, byte 100); otherwise
  30% DIRECTION (7), 40% MOVESTART (9: walk to x +-80, current y, then MOVESTOP 10), 40% 1-3 PROP (32, bag 1, place 0-7,
  template 10001-10008), 15% STUNT (15), 5% AIRPLANE/fly (40), 10% second weapon (84, only if equipped), then FIRE_TAG (96,
  aim time 1-20) and FIRE (2: x, y, force 200-2000, angle 15-80 towards the nearest enemy, or 180 minus that, 10% any
  0-359). While the same turn is still on, it fires again 120-249 steps later, at most twice more.
- GAME_OVER (91/100): 60% TAKE_CARD (98, index 0-8) after 10-299 steps.
- End: when every started room has received its 68, the run stops 100 steps later (ClearRooms' 65s are included);
  otherwise at `--steps`.

## 7. Results and known behaviour

- Same seed twice -> byte-identical traces (checked for seeds 1-20, two full batches). Different seeds -> different
  maps, rooms and battles.
- Seeds 1-20 (`--steps 60000`, default players) all reach game over and game stop, 1800-28200 steps, no harness exceptions.
- Engine errors that production has too and that appear in traces as `log` records:
  - startup: `can't find bomb file:bomb/<id>.bomb` for balls with tunnels whose file is missing (GameData);
  - game over after a player left: `SendPlayerConsortiaFight players.Count N` (ServerClient indexes the players
    dictionary by 0..n-1, fighting-protocol.md 2.5 code 42), so no 42 is sent.
- The trace depends on the DB snapshot: managers, `GameProperties.Refresh()` at every PVPGame (it writes missing keys
  back with defaults), `PlayerBussiness.Get_Suit_Manager` per player at StartGame (`Load_Kill_Suit`). The Rust side must
  load the same snapshot.
- Game ids start at 0 and ProxyRoom ids at 1 in each process.

## 8. Rust replay (`rust/crates/fighting`, binary `fight-replay`)

```sh
cd rust && CARGO_TARGET_DIR=$HOME/.cache/ddt-wp-target cargo build -p fighting
fight-replay trace.jsonl --db <settings with conString/crosszoneString> [--workdir DIR] [--all-diffs N] [--context N] [--verbose]
fight-replay <dir>        --db <settings>     # every *.jsonl, one child process each, summary table
```

- `--workdir` (default `tools/FightHarness/bin/Release/net8.0`) holds `map/`, `bomb/`, `Languages/` and
  `FightHarness.dll.config` (its appSettings are loaded first, then the `--db` files, then the trace header's
  `app_settings`). The `--db` file is a local copy of the harness's `appSettings.local.config` pointing at the
  DB the trace was recorded against (`DDT_FIGHT_SETTINGS` env as fallback).
- Same order as section 3: virtual clock at T0, pre-seed stream `seed(0)`, managers in FightServer.Start order,
  type initializers (PVPGame statics with their two draws, AUTO_BOT_WAIT_TICKS), then `seed(trace seed)`.
- Same step loop as section 4: at step 0 the pick/clear/sweep counters are set to now and both connections
  get the header's RSA key (code 0); "in" records are fed to `ServerClient::receive` in file order, then
  `room_tick(now)`, then `game_tick(now)` on even steps.
- Compared: every outgoing packet, in order, with the trace's "out" records: step, connection and all bytes;
  for `skip_bytes` (WIND_PIC) only the outer header ids and the inner code/sub. `log` records are ignored.
- Report: PASS, or the first divergence (packet index, trace line, expected vs actual step/conn/code/inner/sub,
  first differing byte with a hex window, preceding records); `--all-diffs N` keeps going. Panics raised in
  ported code (C# exceptions, usually caught by a ported try/catch) are listed with their step.
- Status: rust/crates/fighting/REPLAY_STATUS.md.
