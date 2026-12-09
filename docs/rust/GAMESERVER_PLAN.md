# Game.Server (Road.Service) port plan

Road.Service is the last big .NET process: the game server players connect to (port 16202). It is a thin host
(Road.Service, ~1.2k lines) over Game.Server (~145k lines), Game.Base (~4k), the PvE half of Game.Logic and most of
Bussiness / SqlDataProvider (~48k).

Already in Rust: Tank.Web, Center, Fighting.Service, the PvP half of Game.Logic (crate `game-logic`), parts of the
data layer (ddt-core db, item templates, Server_Config, user lookups), GameAdmin.Web (in progress).

## Size (C# lines)

| Area | Lines | Notes |
|---|---:|---|
| GameServerScript/AI/NPC | 45,312 | 278 NPC AI scripts (PvE monsters) |
| GameServerScript/AI/Messions | 25,091 | 141 dungeon mission scripts |
| GameServerScript/AI/Game | 2,329 | 60 PvE game-control scripts |
| Packets (200 files, 166 client handlers) | 17,256 | one handler per packet type |
| GameUtils (bags, inventories, equips) | 7,994 | |
| Managers (40 managers) | 6,986 | templates/rates/levels/tasks/robots... |
| Quests + Achievement | 7,453 | |
| RingStation + Rooms + GameRoom + Battle | 8,809 | rooms, matching, link to Fighting, bots |
| Consortia + ConsortiaTask | 3,474 | guilds |
| Other (Buffer, Pet, LittleGame, marry, hot spring, farm, world boss, events, commands, chat...) | ~10,000 | |
| Game.Server root (GamePlayer, GameClient, GameServer...) | 9,468 | |
| Game.Logic PvE (AI/, PVE game, missions) | ~3,000 + | not in crate `game-logic` yet |
| Bussiness + SqlDataProvider still unported | most of ~48,000 | ported on demand, per caller |

Remaining Rust to write is roughly 5x what exists today.

## Phases (each ends with something runnable and a checkpoint)

1. **Skeleton + login.** Crate `game-server`, binary `road`: config files, Game.Base networking (packet framing,
   crypto, client lifecycle), link to Center (LoginServerConnector) and to Fighting (battle.xml), web login
   handshake, load GamePlayer from DB, enter the hall. Verify: the Flash/AIR client logs in and sees the hall.
2. **Player core.** GamePlayer state, bags/inventories/equips (GameUtils), buffs, levels, rates, the item/shop/store
   packets (buy, equip, strengthen, compose, fusion), mail. Verify: inventory actions give the same DB rows and packets
   as C#.
3. **Rooms and PvP.** Rooms, GameRoom, matching, Battle (proxy to Fighting), RingStation/RobotManager (auto bots),
   rewards after a match. Verify: the PvP vs bot flow of today's test, end to end with Road in Rust.
   After this phase a Rust-only PvP server is possible (no PvE).
4. **Social.** Chat, friends, Consortia (+ tasks), academy, marry rooms, hot spring.
5. **Progression.** Quests, Achievement, active system/events, cards, pets, farm, little game, world boss.
6. **PvE engine.** Port the PvE half of Game.Logic (PVEGame, missions, AI control, NPC living types).
7. **PvE scripts.** The 479 AI/mission scripts (~72.7k lines): mechanical, script by script, in batches by dungeon.

## Verification

Same approach as Fighting: a recording proxy between client and the C# Road produces traces (client packets in,
server packets out, DB writes), and a replay harness feeds them to the Rust Road and compares byte for byte.
Needs determinism hooks in Game.Server (random, clock), as was done for Fighting (FightHarness).
Every C# change on main keeps its "Rust port note" (see memory: C#<->Rust parity).
