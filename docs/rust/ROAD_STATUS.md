# Road.Service (Game.Server) port: status (phase 1, 2026-12-09)

Plan: GAMESERVER_PLAN.md. Phase 1 = skeleton + login + hall. C# bugs found while porting (to fix after the port): CSHARP_BUGS_TODO.md.

## What is ported
Crate `rust/crates/game-server`, binary `road [Road.Service.dll.config appSettings.local.config]` (run from
`/app/Road.Service`, the working directory becomes the first file's folder: battle.xml and Languages/ are there).
Ready line `GameServer is now open for connections!` (same as C#). Deploy: `DDTANK_ROAD_IMPL=rust` in
deploy/docker/start.sh (default dotnet); the Dockerfile builds and copies `road`.

- `config.rs`: GameServerConfig (IP, Port, LoginServerIp/Port, ServerID, ServerName, AreaID, PrivateKey,
  PingCheckInterval...) from the same appSettings files, with the C# [ConfigProperty] defaults.
- `bin/road.rs` (GameServer.Start, phase-1 subset, C# order): InitSocket, ItemMgr (SP_Items_All), LanguageMgr,
  WorldMgr (RSA key, GameProperties via SP_Server_Config, notices via SP_Edictum_All), BattleMgr.Setup, the
  global ping timer (SendPingTime to players + SendPingCenter every PingCheckInterval minutes), Login To
  CenterServer, BattleMgr.Start, base.Start. Same `<component>: True` log lines.
- Client networking (`client.rs` + `ddt-core::packet`): Game.Base framing with the client cipher
  (`ddt_core::packet::SendCipher` = PacketIn.CopyTo3, `CryptFramer` = StreamProcessor.ReceiveBytes encrypted
  branch + CopyFrom3, including the header probe that reuses one key copy). Both directions start with
  StreamProcessor.KEY; UserLoginHandler's setKey switches both, in order with the packets. The Flash policy
  file is answered when a read starts with `<` before the first packet (GameClient.OnRecv). Not Strict: a bad
  length drops the buffer but keeps the client.
- PacketProcessor: LOGIN (1) = UserLoginHandler (RSA PKCS#1 with the 127-byte padding fix, setKey, LoginMgr
  account check, Center SOAP ValidateLoginAndGetID with AreaID, -2 forbid, isFirst -> Register kitoff,
  LoginMgr.Add + SendAllowUserLogin), PING answer (4). Every other code is logged at debug and ignored
  (C# ignores codes without a handler; a phase-1 client never gets disconnected for them).
- `connector.rs`: BaseConnector (plain framing, server RSA key code 0 -> SendRSALogin code 1).
- `center.rs` (LoginServerConnector): login key `{ServerID},{ServerName}` + SendListenIPPort (240);
  handles AllowUserLogin (3) -> GamePlayer.Login -> SendUserOnline (5) / SendUserOffline (4), KitoffPlayer (2),
  UserOffline (4: re-asks for a waiting client), UserOnline (5: kicks a waiting/online duplicate); senders
  3/4/5/12. Other Center packets: logged, ignored. Center link lost: the process exits (C# stops the server and
  retries a restart; start.sh restarts the container instead).
- `battle.rs` (BattleMgr/BattleServer/FightServerConnector): battle.xml, one link per server with the RSA login
  (key attribute), reconnect up to 3 times per 3 minutes. Fighting packets are logged and ignored (rooms are
  phase 3).
- `player.rs` (GamePlayer.LoadFromDatabase + Login) and `out.rs` (AbstractPacketLib), read-only.

## Packets sent on login (C# order) and their state in Rust
| # | C# (GamePlayer.LoadFromDatabase / Login) | code | Rust |
|---|---|---|---|
| 1 | SendUpdateInventorySlot(FightBag, [0,1,2]) | 64 | ported |
| 2 | UpdateItemForUser: equip bag (0) GRID_GOODS, first equip slot gets IsBinds/IsUsed | 64 | ported |
| 3 | prop (1), guild (11), bank (51), store (12) bags | 64 | ported (one packet per non-empty bag) |
| - | QuestInventory.LoadFromDatabase: SendUpdateQuests (178) when the player has quests | 178 | ported (phase 5a) |
| - | AchievementInventory.LoadFromDatabase: SendInitAchievements (228 + 229), 231 when the player has achievements | 228, 229, 231 | ported (phase 5b) |
| - | CardInventory.LoadFromDatabase: one 216 with every card (after the store bag) | 216 | ported (phase 5d) |
| - | PetInventory.LoadFromDatabase: one 68/1 with every pet (only when the player has pets) | 68 | ported (phase 5e) |
| - | EventLiveInventory, avatar collection load | various | **not sent** (phase 5) |
| 4 | farm bag (13) | 64 | ported |
| 5 | SendLoginSuccess | 1 | ported (all fields, incl. weekly rank = position in SP_UserMatch_All_DESC) |
| - | Actives.SendLittleGameActived (only if a little game is open) | - | skipped (never open at login) |
| 6 | SendUpdatePublicPlayer | 67 | ported |
| 7 | SendWeaklessGuildProgress | 15 | ported (Bussiness Base64 quirks, CheckLevelFunction, GAIN_ADDONE, OLD_PLAYER) |
| 8 | SendDateTime | 5 | ported |
| 9 | SendDailyAward | 13 | ported |
| - | LoadMarryMessage | - | not sent (phase 4) |
| 10 | Rank.SendUserRanks | 34 | ported (valid ranks; RankMgr date titles 602/688 added by RankMgr.FindRankDate are not) |
| - | UpdateHonor (honorId != 0) | - | not sent |
| - | Farm.LoadFarmLand (SP_Get_SingleFarm / SP_Get_SingleFields, or CreateFarm) | - | ported (no packet) |
| - | Actives.SendLittleGameActived (when the little game is open) | 80 | ported |
| 11 | SendOpenVIP | 92 | ported |
| - | EquipBag.UpdatePlayerProperties (property/style recompute + its packets), PetBag.UpdateEatPets, Actives.SendEvent | - | **not sent** (phase 2/5): attack/defence/agility/luck/style come from the DB row as C# saved them |
| 12 | SendEnthrallLight | 227 | ported |
| 13 | SendAvatarCollect | 402 | sent empty (collection not loaded) |
| 14 | SendEdictumVersion | 75 | ported (only when a notice is current; ids + random as C#) |
| 15 | SendBufferList | 186 | ported (buffers kept while valid; buffer start side effects not ported) |
| 16 | SendUpdateAchievementData | 231 | ported (SP_Achievement_Data_All rows) |
| 17 | OpenAllNoviceActive: SendOpenNoviceActive per SP_Get_User_EventProcess row | 258 | ported |
| - | SendPlayerFigSpiritinit (grade >= 30) | 209 | **not sent** |
| 18 | SendUpdateFirstRecharge | 259 | ported |
| - | ChargeToUser, ConsortiaTaskMgr.AddPlayer | - | not ported |
| - | SendOpenWorldBoss | 102 | ported (`world_boss.rs`, the room's state: never opened) |
| 19 | SendLeftRouleteOpen (LeftRouterEndDate in the future) | 137 | ported |
| 20 | SendLeagueNotice (league closed: type 2) | 42 | ported |
| 21 | SendGuildMemberWeekOpenClose | 145 | ported |
| 22 | SendNecklaceStrength | 95 | ported |

LoadFromDatabase's state changes that show in these packets are applied (texp count reset, new day: score,
daily match counters, rest count, left roulette, accumulative login days; box counters; PvePermission from
SP_PveInfos_All; VIPNextLevelDaysNeeded) but **nothing is written back**: UpdatePlayer, UpdateUserTexpInfo,
UpdateUserMatchInfo, SaveIntoDatabase, Quit's save, the CreateInfo/CreateRank inserts are phase 2. So a new-day
login on the Rust Road redoes the new-day changes at every login of that day.

## How to test
```sh
# build + start the test stack (compose project ddtrs, DDTANK_ROAD_IMPL defaults to rust there)
docker build -f deploy/docker/Dockerfile -t ddtank-game:rs-test .
cd <scratchpad>/center/stack && docker compose up -d
docker exec ddtrs-game-1 tail -f /var/log/ddtank/road.log
# no-credential smoke test (policy file + LOGIN with a bad RSA block -> "Giải mã lỗi" kitoff)
python3 <scratchpad>/road/smoke.py 127.0.0.1 16402
# record the packets of a real client login (AIR client -> 127.0.0.1:16202 -> proxy -> 16402)
cd rust && cargo build -p game-server --bin road-proxy
road-proxy 127.0.0.1:16202 127.0.0.1:16402 <out.jsonl> ../Road.Service/App.config
```
`road-proxy` decrypts both directions with Road's PrivateKey (it reads the session key from the LOGIN packet;
credentials are not written) and writes one JSON line per packet. Recording the C# Road for comparison: same
proxy with `DDTANK_ROAD_IMPL=dotnet docker compose up -d`, then diff code/length sequences.

## Known gaps / next
- Verified so far (2026-12-09, image ddtank-game:rs-test, stack ddtrs with Rust Center/Fighting/Web): `road`
  starts with the same component lines, Center and Fighting accept its RSA logins (no "Error Login Packet"),
  the smoke test gets the policy file and the encrypted `Giải mã lỗi` kitoff, road-proxy decodes it;
  ddt-core crypto round-trip test; fight-replay still 20/20 after moving rsa_xml to ddt-core.
  **Not yet verified: a real client login reaching the hall** (waiting for a manual login), and no
  C#-vs-Rust packet diff of a full login yet (record both with road-proxy).
- Gold equipment (isGold): Pic/RefineryLevel/Attack come from GoldEquipMgr in C#; the base template is used.
- PlayerEquipInventory IsWrongPlace moves are not done.
- Handlers after login: only the phase 2a hall set (see below); shop/bag/equip/mail etc. are phase 2b.
- DB writes and the autosave timer: done in phase 2a (see below).

## Login capture diff, C# vs Rust (2026-12-09)

Both logins of `rstestc1` were recorded with `road-proxy` (scratchpad `road/csharp-login.jsonl`, `road/rust-login2.jsonl`,
compared by `road/cmp.py`). The user confirmed that the hall renders correctly on the Rust Road.

- **Identical apart from time fields:** bags (64), DateTime (5), DailyAward (13), UserRanks (34), OpenVIP (92), EnthrallLight, BufferList, AchievementData.
- **Edictum (75):** differs only in the `Random.Next(10000)` id. Expected.
- **NoviceActive (258):** the dates were 0001-01-01 because the EventStart/End keys are not in `Server_Config`. C# then uses the `ConfigProperty` default. Fixed: `props_default.rs` (generated from Bussiness/GameProperties.cs, 84 keys) is now the fallback in `World::prop`. Not yet re-captured.
  C# also sends NoviceActive(1) once more, earlier in the login, than Rust does.
- **LoginSuccess (1), UpdatePublicPlayer (67), WeaklessGuildProgress (15):** attack/defence/agility/luck/fight power differ (C# 50/60/80/270, Rust 160/140/160/360 from the DB row).
  Needs `PlayerEquipInventory.UpdatePlayerProperties`: phase 2.
- **LeftRoulete (137):** Rust sends it at login (`LeftRouterEndDate` 2050 > now, as GamePlayer.cs:3387). The C# capture has no 137, although the same condition holds. Cause not found yet.
- **Only in C#:** the answers to client requests after login (38, 67×n, 178, 228, 229, 87, 68, 167, 218, 102, 18, 94, …), because Rust ignores those client packets. That is phase 2+ work, handler by handler.

## Phase 2a, player core (2026-12-09)

Ported (crate `game-server`: `props.rs`, `save.rs`, `handlers.rs` new; `player.rs` rewritten; `world.rs`, `item.rs`, `out.rs`, `client.rs`, `bin/road.rs`):

- **UpdatePlayerProperties** (`props.rs`). It covers base attack/defence/agility/luck from the items, rank titles, Texp, totem, exercise, level blood and buffs. It also ports UpdateStyle, GetUserNimbus, UpdateWeapon/SecondWeapon, UpdateFightPower (+ second-weapon Property7 × 1.1^str) and ViewCurrent (167 if ShowPP), and emits 38/67 in the C# order.
  - It runs twice, as in C#: early from the equip bag commit (without ranks) and again in Login.
  - Hand-checked against the C# capture: items alone give 50/60/80/270; ranks add 110/80/80/90; FightPower is 1588 early and 1646 final; hp is 1456 then 1464.
- **Login burst in the C# order:**
  - 34×2 AddNewRank from RankMgr rank dates.
  - The early 258, which comes from UpdateLevel → `Extra.UpdateEventCondition(1, level)`. This explains the "extra early NoviceActive".
  - 38/67×2 from LoadPvePermission.
  - After LoginSuccess: 68 EatPets, 87 chicken box, 87 luck star, 102 world boss.
- **LeftRoulete (137), cause found:** C# GameProperties are read from the *Player* DB `Server_Config` (`LeftRouterEndDate` = 2010). Rust read the Game DB (2050). `load_game_props` now uses `DbName::Player`, so Rust no longer sends 137, matching C#.
- **DB writes** (`save.rs`):
  - New-day changes run once per day; Rust no longer re-applies them on every login.
  - Save procedures: SP_Users_Update (86 params), SP_UserTexp_Update, user match, items (every loaded item is dirty, as C# AddItemTo), ranks, extra, buffs, event process.
  - Periodic save every `db_save_interval` minutes, on quit, and for all players on shutdown.
  - RankMgr.UpdateRank runs at start and hourly. LevelMgr/Exercise/NewTitle/Totem/PveInfos are loaded from the Game DB.
- **Hall handlers** (`handlers.rs`):
  - 16: 38/67, then EnterWaitingRoom → 18 to self and others, 94 empty room list.
  - 15: UserAnswer → 15.
  - 21: ExitWaitingRoom → 21.
  - 218: UserGetGift → 218.
  - 161/213: no-ops, as C#.
  - 176/177/179/181: quests, phase 5a (`quest.rs`).

Not ported / remaining diffs:
- Quests and achievements (178, 228, 229, and the 176/179/181 answers): phase 5.
- Property contributions not yet ported, logged once: cards (SP_Users_Items_Card_Equip), pets, gems/holes, gold equip (GoldEquipMgr), suits (only SP_Suit_Manager_Reset is called), avatar.
- Not ported: the VIP branch of ChangeDailyExpVip, ClearStoreBag, level-up rewards, answer-site drops, rooms (only the empty 94), AddGoods.
- **fight-replay 0/20 was a wrong trace dir (resolved in phase 2b: 20/20 with `traces-20261208/`, see REPLAY_STATUS.md).** Original note: Every trace diverges at the first GAME_LOAD (91/103), with same-length content differences.
  - Suspected cause, not proven: DB drift. The traces use user 1 (`rstestc1`), and C# Road logins since 12-08 changed that user's rows and the Server_Config rows. `fighting`/`game-logic` code is untouched and `cargo test -p fighting` passes.
  - To fix: re-record the traces, or restore user 1 before replaying.
- **Not yet verified with a client:** the Rust login after phase 2a. Capture `road/rust-login3.jsonl`, diff it against `road/csharp-login.jsonl` (`dec67.py`, `cmp.py`), and diff `road/dbsnap.sh` against `road/db/before-rust.txt` after logout.

## Phase 2b, bag / shop / mail core (2026-12-09)

Ported (crate `game-server`: `bag.rs`, `shop.rs`, `mail.rs` new; `item.rs`, `save.rs`, `player.rs`, `world.rs`, `center.rs`, `out.rs`, `handlers.rs`, `bin/road.rs`, `bin/road_proxy.rs` changed):

- **Inventory model** (`item.rs`): AbstractInventory/PlayerInventory/PlayerEquipInventory semantics. Begin/Commit → 64 slot
  updates; the equip commit binds the first changed equip slot, then UpdatePlayerProperties (38/67/167). It covers
  AddItemTo/TryAddItem/TakeOutItem/RemoveItem (plus the typed overload that is not saved), stack/split, MoveItem with the C# quirks,
  AddTemplate/RemoveTemplate, and item counts. C# object identity becomes `ItemInfo.uid`. The removed list is saved through
  UpdateGoods, except for uids that are still live in a bag. New items use AddGoods (SP_Users_Items_Add, output ItemID).
  Bag capacities, begin slots, auto-stack and save flags match C# (equip, prop, consortia, bank, store, farm, fight, temp, caddy).
- **Login:** IsWrongPlace items (place < 31 in bag 0 that do not fit the slot) are skipped, as C# effectively does.
- **RemoveDate:** the C# reader sets RemoveType after RemoveDate, and the RemoveType setter stamps RemoveDate = Now.
  Rust now loads every item with `remove_date = now()` and stamps it again when RemoveType is set.
- **Handlers:**
  - 49 UserChangeItemPlace: all branches (drop with -1, same bag, store in/out with temp_places, bank in/out, cross-bag).
  - 124 arrange bag.
  - 127 reclaim (sell): gold/gift token.
  - 44 UserBuyItem: ShopMgr for shops 1-4, 20, 72 and 91. It covers decimal price Beat, gold/money (MoneyLock first)/gift token,
    novice events 3 and 5, SP_Insert_UsersLog, and the full-bag path (AddGoods with UserID 0, then mails of 5 annexes,
    type 8, through SP_Mail_Send, then 117 MailResponse via Center). Center 117 is forwarded to the client.
- **Verification:** the same injected actions were sent through `road-proxy` (new: `<out>.inject` lines `<code> <hex>`,
  re-encrypted c2s) against C# Road and Rust Road from the same DB snapshot. The packet streams and the DB dumps were diffed:
  - Bag scenario (14 actions: equip, swap, unequip, invalid equip, moves, split/stack, store in/out, arrange, 2 sells):
    the packets are identical apart from the dates in 64, the C#-only quest packets (229) and the periodic broadcast 10.
    The DB rows are identical apart from AntiAddiction time.
  - Buy scenario (gift-token buy, 2-item money buy with a dress, insufficient money, 99 × AK-48 overflowing into 3 mails):
    the packets are identical apart from the C#-only quest packets (178) and 3 extra 117 packets in C#.
    The extra 117s come after OnPaid (quest/event hooks, phase 5), not from the handler, which sends one 117 as Rust does.
    The DB matches (money and gift token equal, mails and annexes equal) apart from auto-increment ids and timestamps.
    The RemoveDate difference found here is fixed above.

Not ported (phase 2b leftovers):
- **Store:** strengthen (59), compose (58), fusion (78), not started. The design is noted for the next step:
  - Use `ddt_core::net::NetRandom` in World with C# RandomSafe semantics (`Next(1,50)` warm-up calls), seeded from env `DDT_ROAD_SEED` for determinism.
  - Strengthen of 1109 with stone 11023 always succeeds for levels 1-3 (Rock1 2/7/28 vs rate 48), so it gives a deterministic C#-vs-Rust check.
- **Mail handlers** 112/113/114/116 (delete, take attachments, read, send): not started. Only the mail-send path from shop is done.
- **Property contributions:** cards, pets, gems/holes, gold equip, suits, avatar. Still logged once.
- **Bag and shop gaps:**
  - Bag: consortia bag capacity, ShowCheckCode (the captcha; SkipCheckCode = False, but CheckCount == 0 passes), mail on a full bag in MoveFromStore, -1 in the same bag for non-equip items, RemoveMedal.
  - Shop: shops 11-15 and the shop 20 free count, OnPaid hooks.

Test setup used (the disk was under 8 GB free, so no new images were built after the first two). A native `road` ran against
the ddtrs stack:
- `server_list` row ID 5 "RsNative" in project_player34.
- socat containers `ddtrs-fwd-in`/`ddtrs-fwd-out` expose Center/Fighting/SOAP as 26203/26204/26206.
- Scripts are in scratchpad `native/` (`road.sh`, `fwd.sh`) and `road/` (`proxy.sh`, `inj.sh`, `pk.py`, `snap.sh`, `cmpact.py`, `dbsnap2.sh`, `scen-bag.sh`, `scen-buy.sh`).

## Phase 2c, store / mail handlers / card properties (2026-12-10)

Ported (crate `game-server`: `store.rs` new; `mail.rs`, `bag.rs`, `world.rs`, `item.rs`, `save.rs`, `props.rs`, `player.rs`,
`client.rs`, `out.rs`, `handlers.rs`, `lib.rs`, `bin/road.rs`, `bin/road_proxy.rs`; `ddt-core/src/packet.rs` changed):

- **World:**
  - Strengthen tables (SP_Item_Strengthen_All, StrengthenGoods), fusion table (SP_Fusion_All; key = sorted FusionTypes), CardUpdateInfo.
  - `template_order`: ItemMgr order, needed for GetGoodsbyFusionTypeandLevel's first match.
  - `rng`: `NetRandom` with RandomSafe semantics (`Next(1,50)` warm-up draws). Seeded from env `DDT_ROAD_SEED`, else the clock.
    C# compose/fusion use a plain `new Random()` and can't be seeded without code changes, so the checks below use cases that always succeed.
- **Store handlers (`store.rs`):**
  - 59 strengthen: rate, luck and VIP stones, warrior check, GainEquip clone, OpenHole, sys notice from +10, novice event.
    The consortia smith bonus is not ported and sends ItemStrengthenHandler.Fail.
  - 58 compose. Quirk kept: the slot-0 item is consumed even when it is not a luck stone.
  - 78 fusion, plus the 76 preview. Quirk kept: 1-3 items throws in C#, so there is no answer.
  - 77 overdue: SendItemToMail when the equip bag is full.
  - 79 store item: reads only.
  - 122 StoreClearItem / `ClearStoreBag`, also run at login: store items go back to the prop bag (first empty slot) or the
    equip bag (from slot 31). The rest goes through PlayerInventory.SendAllItemsToMail: sender "Hệ thống", type 13,
    the bag's own ItemIDs, and the C# `i*5+j` indexing quirk, so only the first 5 items are mailed.
- **Mail handlers (`mail.rs`):**
  - 112 delete: SP_Mail_Delete failed in MariaDB (empty-string Annex read into an INT variable, error 1366; SQL Server converts '' to 0). Fixed in Database/mariadb/Project_Player34.routines.sql with NULLIF(`AnnexN`, '') and applied to the ddtrs test DB; existing DBs (dnd) need the procedure re-created.
  - 113 take attachments: paid type >100 mails and mails to another player are not ported.
  - 114 read.
  - 116 send: IsLimitMail, nick lookup, money and items, 117 to both sides.
- **Bag:** MoveFromStore with a full bag now mails the item clone (ItemOverdue + 117). C# only reaches this branch for the
  equip bag with toPlace < 31: every other bag returns early when it has no free slot.
- **Fixes found by the diffs:**
  - Items added outside Begin/Commit carry the previous UserID in their 64 (`bag::commit_added`).
  - Answers built with packet.Clone() echo the ClientID, which C# sets to the player id on receive (`client.rs`).
  - road-proxy s2c frame limit raised to 65535, because 64 packets exceed 8 KB.
- **Properties:** cards are now counted, as in UpdatePlayerProperties: CardBag places 0-4, template + card values, and
  CardUpdate levels 1..=Level.

**Verification.** The same injected actions ran against C# and Rust Road from the same snapshot (scratchpad `road/`:
`run.sh <name> <scenario> [base]` with optional `PRE=<sql>`, `snap3.sh`, `cmpact2.py`, `dbdiff.sh`):

| Scenario | Packets | DB |
|---|---|---|
| store (3 strengthens 1109+11023, compose 25% luck, compose fail, fusion preview + 4×11001 fusion, empty strengthen) | identical except 64 date bytes and C#-only quest 229 | identical except Repute (startup re-rank) and AntiAddiction |
| mail (read ×2, take attachments ×2, delete ×3, send to RsTest2 / unknown nick / self, take money) | identical except C#'s extra 117 relays | identical except SendDate, Repute, AntiAddiction |
| buy (2b scenario re-run, RemoveDate fix) | identical except 64 dates | identical except login counters and SendDate: RemoveDate fixed |
| card login (card 314101 Lv3 at place 1) | every 1/15/38/67/167 identical (1 differs only in login count and dates) | FightPower 1550 → 1555 in both |
| full equip bag + store item at login, then prop item → store, 122 ×2 | identical except 64 date bytes. At login C# sends an extra 117 before the store 64 | identical except SendDate and AntiAddiction |

fight-replay still passes: 20/20 against traces-20261208/.

Not ported / known gaps:
- **Properties:**
  - Pets (PetBag, PetFightProperty, eat pets).
  - Gems and holes (LoadGemStone, grade > 19).
  - Gold equip: GoldEquip overrides TemplateID, Pic and stats.
  - Suits, avatar collection, totem, rank properties.
  - Card buff (CardBuff, the MaxLevel+1000 set bonus).
- **Store:** the consortia strengthen bonus, plus the quest/event hooks of strengthen, compose and fusion (229/178 in C#).
- **Mail:** paid mails (type > 100), taking attachments from a mail addressed to someone else.
- **Bag:**
  - Consortia bag capacity (ConsortiaMgr StoreLevel × 10).
  - ShowCheckCode.
  - Same-bag toPlace -1 for non-equip items.
  - RemoveMedal.
  - ClearCaddyBag: the caddy bag is not loaded.
  - ItemEmbedBackOut (it also calls ClearStoreBag).
- **C#-only 117 relays:** C# sends one extra 117 after each BagFullSendToMail and SendAllItemsToMail. The Center is Rust in
  both runs, so the extra one comes from the C# Road side. Not reproduced.

## Phase 3, rooms + PvP vs bot (2026-12-10)

Ported (crate `game-server`: `rooms.rs`, `fight.rs`, `ring.rs` new; `battle.rs`, `handlers.rs`, `player.rs`, `config.rs`,
`props.rs`, `mail.rs`, `lib.rs`, `bin/road.rs` changed; `fighting/src/net.rs` got a test hook):

- **RoomMgr (`rooms.rs`)** is one tokio task fed by one channel (`rooms::post`).
  - It receives the client's 94/91/82, Enter/ExitWaitingRoom (16/21), Quit, every Fighting packet (in link order), the RingStation link, and a 400 ms ClearRooms tick.
  - Actions that C# queues from inside an action (the ExitRoomAction from the `CurrentRoom` setter, CancelPickup, StopProxyGame, UpdatePlayerState) run after the current message.
  - Room state lives in the task (BaseRoom fields, plus per-player CurrentRoom, Index, Team, IsViewer, GamePlayerId and TempGameId).
  - `GamePlayer.player_state` holds ePlayerState for the room lists.
  - Handlers never wait for the task while holding a data lock. The task does lock player data, so there is no deadlock.
- **GAME_ROOM subs:** 0 create, 1 login/enter (room id or quick join, password, viewer), 2 setup change, 3 kick (KickProtect buffer 11), 5 leave, 6 team, 7 start (BotCount 0-4 and AllyBotCount 0-3), 9 room list, 10 places/view, 11 pickup cancel, 12 pickup style, 15 ready state.
- **Waiting room:** add, remove, SendUpdateRoom (Online players get match rooms, Away players get dungeons), SendUpdateCurrentRoom.
- **StartGameAction (Match):**
  - PickUpNpcId = RingStation NextRoomId.
  - BattleMgr.AddRoom sends the 64 SendAddRoom, built in `fight.rs` with the full player block: stats, base attack/defence/agility/blood, weapon, gold block, second weapon, healstone, GP/offer plus, apprentice/spouse bonuses, buffers, VIP and league fields.
- **Fighting handlers:**
  - Relays: 32 send to user, 33 game id, 34 disconnect, 65/66/67/68 rooms and games.
  - Player effects: 35 game over (Win/Total), 36 use prop (+ reply 36), 38 gold, 39 AddGP (with the Level setter: SP_DailyRecordInfo_Add, event 1, grade 6/8 gifts, max-level clamp), 40, 42 ConsortiaFight (SP_Consortia_Single ×2, SP_Consortia_Riches_Add, Offer +3 / RichesRob), 44/45 remove gold/money, 48 AddTemplate (BatleTypeGet; fight bag), 49 RemoveGP, 50/51 offer, 52 rob riches, 73 healstone, 74 money, 75 gift token, 85 prestige (the grade < 20 message), 86 rest count, 88 FightNPC.
  - 91 GameData goes to the game (code 2). The 98 answer is sent when no game exists.
- **RingStation (`ring.rs`):**
  - A second link to battle server 4 with key "1,7road".
  - CreateAutoBot copies the player's stats as C# does.
  - The outfit picker uses shop-sold templates with a Pic. Weapons must fire normal bombs (SP_Ball_All / SP_Ball_Config_All).
  - The bots' TankHandle handlers: 91/6 BOT_COMMAND, 91/103 loading 100, 91/100, 94/5, 83.
  - BaseRoomRingStation's early-packet queue is flushed by 66.
  - RobotManager has no robots, as in C#.
- **Config:** SP_Service_Single overrides ServerName / MaxRoomCount / ZoneId / ZoneName, as in GameServerConfig.Load. This also changes the Center login key to "4,Gà Sát Thủ", as in C#.
- **Test hook:** `DDT_FIGHT_DUMP=<file>` makes the Rust Fighting append every chunk it reads from Road/Ring links (`fighting/src/net.rs`).

**Verification.** Same injected actions on C# and Rust Road (Rust Fighting in both), from snapshot pre3. Scenario
`road/scen-pvp.sh`: create Match room, start, bot game to the end. The tools are `road/run.sh`, `p3/fdump.py` and `p3/p64.py`.
- **Client packets** (94/3/18/21) from login to the first game packet: identical except the random room id. C# sends the
  type-2 message "Đã tìm thấy đối thủ" before the first 91 and Rust just after it. It comes from Fighting, so only the ordering between the two links differs.
- **64 to Fighting:** identical field by field except two Rust bugs found by the diff and fixed afterwards:
  - C# always writes the gold block, because `ItemInfo.GoldEquip` falls back to the item's template: template id + goldBeginTime + goldValidDate.
  - GamePlayer.ZoneId/ZoneName are ServerID/ServerName (4), not the service ZoneId (1001).
  - Re-run on a rebuilt image with both fixes (`road/scen-64.sh`): the human-room 64 is byte-identical to C# (595 bytes) except the random room id (bytes 2-3).
- **Game end, both won vs AutoBot 3001:**
  - Win/Total +1, Offer +3 and RichesRob +1 (ConsortiaFight) in both.
  - Money, GiftToken and GP equal the in-game reward message in both: Rust 536 xu / 106 lễ kim; C# 681 / 105. The rewards are random per match.
  - Messages 3 match (the grade < 20 prestige message, the reward message).
- **FightPower:** the Rust run saved 1649, not because of AddGP. The user equipped items by hand after the match (49 at t=319 s/327 s), and the 67 with 1649 follows those moves. The AddGP-time 67s carry 1550, as in C#. Not a bug.
- fight-replay still passes: 20/20 against traces-20261208/.

Not ported / known gaps:
- **Game modes:** Freedom rooms and PvE (Road-side Game.Logic: GameMgr.StartPVPGame / StartPVEGame) answer like a failed start. Also missing: 82 mission start, world boss, labyrinth floors, dungeon boss pay, captcha, dungeon tickets (map 13).
- **Player data:** pets (room 94/4 pet block, 64 pet), gold equipment (GoldEquipMgr), fight buffs, card buffs.
- **Events:** GameOver/KillingLiving quest and achievement events, AddMedal, league money/prestige data (BattleData), active money, FindConsortiaAlly, guild fights (SP_Consortia_Fight).
- ~~UpdateProperties' 67 broadcast to the other room players~~ (done in phase 3b).
- ~~two-human PvP not tested~~ (phase 3b).

## Phase 3b: 2-player PvP (2026-12-11)

Second test account: **rstestc2** (UserID 3, nick `RsDuo`, Grade 10). It is kept for later tests. Its password is in
`center/stack/rstestc2.pw` in the scratchpad, never printed. The membership row was made through `auth/register.ashx`.
The second AIR client uses `p4/app2.xml` (id `vd.ddtank.air2`) so both can run at once.

Changes:
- `props.rs` / `out.rs`: `on_properties_changed` sends the player's own 67, then posts `rooms::Msg::ToRoomOthers`. The room task sends the same 67 to the other room members (BaseRoom.SendToAll(pkg, player)).
- `bin/road_proxy.rs`: inject lines `@<user> <code> <hex>` go to that user's connection (map filled at LOGIN decrypt). Lines without a prefix still go to the newest connection.

Tools (scratchpad `p4/`):
- `run.sh <dotnet|rust> <name> <scenario> [snapshot]`: stop game, restore the whole project_player34 snapshot (`db.sh`), start the chosen Road, run the proxy and both clients, wait for the hall, run the scenario, kill clients, dump the DB to `db/<name>.txt` + `.key`.
- `inj.sh`, `show.py` (timeline per user), `hall.py`.
- Snapshot `snap/a1.sql` is the base.

Scenario `scen-a.sh`, run on C# and Rust Road (Rust Fighting in both):
- rstestc1 creates a room. rstestc2 joins, changes team twice, unequips and re-equips its hat (67 broadcast), and readies. The host switches to Match and starts.
- Part 1: 2 humans vs RingStation bots, both suicide (91/17).
- Part 2: rstestc2 makes its own Match room and both start together.

Result:
- Room packets (create/join/team/setup/ready/start) are identical except the random room id. Team change is a no-op in Match rooms in C# too.
- The 67 broadcast reaches rstestc1 with the same lengths and order as C# (377/366/366, then 366/377/377).
- Part 1 game end: the same 3/38/67 packets for both players. rstestc2's DB row is identical (GP 36932, Total 2).
- Differences are all timing, not Road logic:
  - At part 1's end, rstestc1's own 67 and the broadcast 67 come in swapped order (two threads in C#).
  - Part 2 was not a 1v1. Fighting gave each room its own bot in both runs, so the matching did not pair the two humans.
  - After rstestc2's suicide, Rust's game sends 91/100 and C#'s did not. That is Fighting/game state.
  - rstestc1 was still in its part-2 game when the client was killed. C# saved GP -120 / Offer -5 and Rust did not. The escape penalty comes back from Fighting as 49/50 after Road's 83. C# applies it only when it lands while `Quit()` is still inside SaveIntoDatabase, a race in C# too. Rust's save finishes first, so the penalty is lost. A real 2-human mid-game leave is not covered yet.

## Phase 4: social, chat + friends + guild core (2026-12-11)

Ported (`social.rs` and `consortia.rs` are new; `center.rs`, `handlers.rs`, `rooms.rs`, `player.rs`, `world.rs`, `bag.rs`, `lib.rs` and `bin/road.rs` changed):

**Chat**
- 19 SceneChat goes through the rooms task.
  - In a Match room with a game, it becomes battle chat: 19 with client id = game id, then game player id, flag, text.
  - Type 3 is guild chat: IsBanChat check, ConsortiaID appended, sent to the same guild unless the receiver black-listed the sender.
  - Types 9 and 13 do nothing.
  - In a room: SendToTeam when the flag is set, otherwise everyone in the room.
  - In the hall:
    - `xoatrangbi` / `xoadaocu` empty equip slot 78 / prop slot 47.
    - Throttles: 30 s "SceneChatHandler.Fast" (not for xoadaocu); 1 s for type 5.
    - The message goes to every player who has no room and has not black-listed the sender.
- 37 private chat:
  - The nick is looked up with SP_Users_SingleByNickName.
  - The message goes to the target when online and not black-listed, otherwise to Center. The sender gets an echo.
  - Unknown nick: the NoUser message.
- 71 small bugle (category 11, prop 4), 72 big bugle and 73 cross bugle (template 11100):
  - Each removes one item from the stack and commits bag 1, with a 2 s throttle.
  - The packet goes to every player, with the receiver's id as client id.
  - 71/72 also go to Center; 73 does not, as in C#.
- Center relays (in `center.rs`): 10/72/73 broadcast, 19 guild chat, 37 private chat, 38 system message.

**Friends (160 IM)**
- `GamePlayer.friends` is loaded from SP_Users_Friends_All at login.
- 160 add:
  - SP_Users_Friends_Add, then SendAddFriend.
  - The target gets a 166 notify, directly or through Center.
  - The sender gets the Success2 message.
- 161 remove: SP_Users_Friends_Delete.
- 165 state change: sent to Center and applied locally.
- 51 one-on-one talk.
- Online state:
  - `social::change_player_state` sends 160/165 to friends; the packet is built with the first receiver's VIP fields.
  - It runs on login and on Center 4 (offline) / 5 (online).

**Guild core (129, `ConsortiaMgr` loaded at start from SP_Consortia_All + SP_Consortia_Level_All)**
- Subs:
  - 0: apply.
  - 1: create. Needs gold 100000, grade 5 and money 500; sends Center 130.
  - 2: disband, Center 128/2.
  - 3: leave or kick (mail response), Center 128/3.
  - 4: pass apply, Center 128/1 with the full user block.
  - 5: delete apply.
  - 6: riches offer (SP_Consortia_Riches_Add type 5), Center 128/9.
  - 7: apply state.
  - 14 / 15: description / placard.
  - 20: guild chat.
- Center 128 subs 1/2/3/9 and 130 update the online members (`clear_consortia_info` = PlayerInfo.ClearConsortia).
- `consortia::set_consortia_id` mirrors the PlayerInfo.ConsortiaID setter: RichesRob and RichesOffer reset when the old or the new id is 0. Found by the diff, since C# shows RichesRob 0 after create.
- 128/1 after pass apply copies a C# quirk:
  - `PassConsortiaApplyUsers` throws InvalidCastException on `(bool)@tempSex`, because p_tempSex is INT in the MariaDB proc and Sql_DbObject boxes an Int32.
  - Sex, Right, consortiaRepute and LoginName therefore stay false / 0 / 0 / "" in the packet.
  - Rust writes the same defaults (comment in `consortia.rs`).

**Verification.** Scenario `p4/scen-b.sh` (27 injected actions, both clients in the hall) runs from snapshot a1 + `PRE=p4/pre-b.sql` (rstestc1 Gold 200000). It covers:
- Chat: hall chat ×2, the fast-chat check, private chat, unknown nick.
- Friends: add both ways, one-on-one talk, state 2→1, remove, black list, then private chat to the blocking player.
- Guild: create, apply, pass, 129/20 chat, guild scene chat, riches offer 100, description, placard, apply state, leave, re-apply, delete apply, disband.

`p4/cmpfull.py cs-b.jsonl rs-b2.jsonl` pairs every s2c packet per (user, code) after the first injection. Every packet matches byte for byte except:
- date/time bytes (160/51 talk date, 128/1 LastDate);
- the friend's Repute in SendAddFriend (1 in C#, 2 in Rust): the known startup re-rank, both players have the same GP;
- the order between the two clients' connections (Center relays, timing).

DB (`db/cs-b.txt` vs `db/rs-b.txt`, dates masked):
- consortia, consortia_apply_users, consortia_event, sys_users_friends and the gold/money of guild create are identical.
- Rows written only by C#, for the never-before-logged-in rstestc2: questdata, sys_users_record (and record 37 of rstestc1), sys_user_field, sys_user_farm, sys_eat_pets, sys_active_system_data. These are the unported quest/achievement/farm/pet/active subsystems, not social.
- Users' Repute differs (startup re-rank).

Test notes:
- rstestc1's client hits a Flash error on the injected guild pass (`ConsortionModel.deleteOneApplyRecord`, no UI state). This happens with C# and Rust alike. The client hangs, so `run.sh` now also does `pkill -9`. Neither run saved rstestc1 before the dump (State 1), so his row only shows DB-side changes.
- The `rstestc.pw` file had disappeared from the scratchpad. rstestc1's membership password was reset to a new one, stored there and not printed. The old hash is in `p4/snap/rstestc1.oldhash`.

Not ported / known gaps:
- **Guild subs:** guild upgrades (store/shop/smith/level), duty edit/change, ban chat, invite (ConsortiaInvitePass), alliances, mail to all, guild-bag mail on leave, ConsortiaTaskMgr (guild tasks), guild boss/battle, rename.
- **Other social:** academy (apprentice), marry rooms, hot spring.
- **Hooks:** OnUsingItem hooks of the bugles (quests/achievements) and ShowCheckCode.
- **Iteration order:** broadcast order follows `players_snapshot()` (sorted by id), while C# iterates a Dictionary. Same set of packets, possibly a different order between connections.
- **Escape penalty:** the 2-player mid-game leave is not verified (see Phase 3b).

## Phase 5a: quests (2026-12-16)

`quest.rs` ports Game.Server/Quests: QuestMgr (SP_Quest_All / SP_Quest_Condiction_All / SP_Quest_Goods_All, in `Tables`), QuestInventory, BaseQuest and the conditions.
- **Login:** LoadFromDatabase where UpdateItemForUser runs it (178 with every loaded quest), SkipFightPropQuests for old players, and on a new day Restart + a second LoadFromDatabase + OnPlayerLogin. The second load puts every quest in the list twice, with its triggers twice, as C# does.
- **Save:** SaveToDatabase (SP_QuestData_Add) in SaveIntoDatabase after the ranks, and after a finish.
- **Handlers:** 176 add (all the C# checks; any quest already in the list is refused, "Have"), 177 remove, 179 finish (1 s throttle, rewards, QUEST_FINISH back; like C#, also sent when the quest cannot be finished), 181 check (ClientModifyCondition).
- **Finish rewards:** items to their bags (equip / prop / "farm" into the equip bag), fight items unlocking WeaklessGuildProgress steps with their gifts, the overflow by mail, gold, money, GP, riches (with SP_Consortia_Riches_Add), offer, gift tokens, and the GM notice. Not ported: reward buffs (no quest has one), the medal count update on RemoveTemplate 11408.
- **Conditions:** every type's IsCompleted / Reset / event handler. Events run in subscription order through one invocation list (`subs`). Every Value change sends 178 at once outside Begin/CommitChanges, as the C# setter does.
- **Events raised:**
  - GameOver2v2, GameMarryTeam, GameOver (fight 35);
  - AfterKillingLiving (fight 40; the id is the player's own, as in C#, so GameMonsterCondition never counts in PvP);
  - ItemStrengthen, ItemCompose, ItemFusion (store);
  - Paid (shop buy);
  - NewGearEvent (equip moves and same-bag moves);
  - PlayerLogin (new day).
- **Events not raised yet (their C# sources are not ported):** MissionOver / MissionTurnOver / GameKillDrop (PvE, phase 6, the TurnProperty drop items), ItemMelt, ItemInsert, EnterHotSpring, AcademyEvent, MoneyCharge. CropPrimary (49), SeedFoodPet (51, nothing raises it in C#) and AdoptPet (48) are raised since phase 5e. UsingItem (fight props, bugles) and AchievementQuest (230) are raised since phase 5b.
- **86 (QuestOneKeyFinishHandler)** is really "host starts the game"; not ported here.
- **Verification (2026-12-16).** Scenario `q5/run.sh` (scratchpad) runs from the same player-DB snapshot through road-proxy and the AIR client logged in as rstestc1. rstestc1 has ~100 quests and NewDay in the past, so the login goes through Restart + the second load.
  - Injected: 176 [1592, 538, 1595, 1673]; 181 (538, cond 1, 0); 44 buying 4 × shop 6124 for money (Shop conditions); 179 538, 1592, 1595 and 8 (not finishable); 177 1673.
  - `q5/cmp.py`: every s2c packet matches byte for byte, including all the 178s. The only differences are dates, the random edictum ids (75), the unported achievements (228/229) and the client-timed 218.
  - DB (questdata, user row with QuestSite, bags) is identical.
  - Bugs found and fixed: BagType was read as a column (it is computed from CategoryID); a finished quest was missing from the 178 sent after SaveToDatabase; and, unrelated to quests, 75 could carry negative ids.


## Phase 5b: achievements (2026-12-16)

`achievement.rs` ports Game.Server/Achievement: AchievementMgr (SP_Achievement_All / SP_Achievement_Condition_All / SP_Achievement_Reward_All, in `Tables`), AchievementInventory, BaseUserRecord.CreateCondition and the record conditions.
- **Login:** LoadFromDatabase right after the quests' load.
  - InitUserRecord adds the missing record types.
  - 228 + 229 with every record, then 231 when the player has finished achievements. 231 is sent again later in the login, as in C#.
  - Then the conditions subscribe.
- **Record type order:** AchievementMgr.ItemRecordType is a .NET `Hashtable`. Its enumeration order decides the order of the new records and the order of the subscriptions. `NetHashtable` replays the .NET 8 bucket layout (double hashing, expand, enumerate from the last bucket). With today's 90 types (all < 197 buckets) that is descending order.
- **Shared invocation list:** the quest and the achievement conditions sit in one list (`quest::Subs`, an `Arc` shared by `PlayerData::subs` and `QuestInventory`).
  - On a new day, the second quest LoadFromDatabase comes after the achievements. The PlayerLogin 229 therefore lands between the quest 178s, as in C#.
  - The handlers that `std::mem::take` the quest inventory keep the list, so events raised during a quest finish (AddGold, LevelUp, PropertyChanged) still reach the records.
- **Events raised:**
  - PlayerPropertyChanged (OnPropertiesChanged, UpdateFightPower)
  - LevelUp (Level setter, UpdateLevel at login and in RemoveGP)
  - PlayerAddItem: Gold, GiftToken, RichesRob, Medal
  - FightAddOffer
  - FightOneBloodIsWin (fight 35, blood == 1)
  - GameOver (with isSpanArea / isCouple)
  - AfterKillingLiving
  - ItemStrengthen
  - AfterUsingItem (fight props 36, small / big bugle; the quest UsingItem conditions get it too)
  - PlayerLogin
- **Not raised (C# sources not ported):** MissionOver / MissionTurnOver (PvE), EquipCardEvent (cards in UpdatePlayerProperties), PlayerMarry, PlayerDispatches, PlayerSpa, VIPUpgrade, AcademyEvent. C# never raises PlayerQuestFinish, so records 21/22/59 never count.
- **230 (AchievementFinishHandler):** like C#, it trusts the client and does not check CanCompleted.
  - SP_Achievement_Data_Single, then AddAchievementData.
  - Rewards: AddAchievementRank (NewTitleMgr.FindNewTitleByName, SendUserRanks) and AddAchievementPoint (38/67 + PropertyChanged).
  - Then OnAchievementQuest, SaveToDatabase, and 230 back.
  - An unknown id throws in C#, so nothing is sent.
- **Save:** SaveToDatabase (SP_Users_Record_Add, SP_Achievement_Data_Add) after the quests.
- **Fixed on the way (not achievements):** LoadRepute ran before UpdatePlayer. C# saves the player row first, so SP_User_Repute ranks the new FightPower, and Rust sent another Repute in 1 (LOGIN).
- **Verification (2026-12-16):**
  - `tools/road-scenario/run-ach.sh`, rstestc2: no records, new day. Injected 230 5081 (title + points), 5094, 5094 again, and an unknown id.
    - Every 228/229/230/231 is byte for byte the same as C#: the 90 new records, the PlayerLogin / LevelUp / PropertyChanged 229s and their order.
    - DB identical: Sys_Users_Record, AchievementData, Sys_User_Rank, user row.
    - Remaining differences: dates, the random edictum ids (75) and quest RandDobule, and client-timed packets (178 answers to the client's 176s, 18/94, 218).
  - The phase 5a quest scenario (rstestc1) now also matches its 228/229s, including the gold and grade 229s raised during a quest finish. DB identical.

## Phase 5c: daily awards, buffers, active system (2026-12-16)

- **Buffers (`buffer.rs`, BufferList / AbstractBuffer):** buffers are started, not just read.
  - Login (LoadFromDatabase, after the achievements): the user's buffers (SP_User_Buff_All, but not the IsConsortiaBuff1 types 102/104/105/107/109/110) and the guild's (SP_User_Consortia_Buff_All) start inside Begin/CommitChanges, so one 185 + 129/26 goes out when any started. Then Update stops the expired ones (185 + 129/26 each, saved with IsExist 0).
  - Start per class: same-class merge adds ValidDate (11-73), the guild buffers compare Value (101-112), the world boss buffers replace ValidDate (400-406). Types CreateBuffer does not list start nothing.
  - RemoveBuffer leaves the type in m_bufferInfos, so a later Start of that type sends 185 but adds nothing (kept).
  - 129/26 lists every consortia buff template id (SP_Consortia_Buff_Temp_All; the C# capture lists the game DB's 40 rows) with the guild buffer of that id when the player is in a guild.
  - BuffScanTimerProc (every 60 s): BufferList.Update of each player (`bin/road.rs`).
  - Save: every buffer but the IsConsortiaBuff1 types, then the stopped ones.
  - Not modelled: GamePlayer.FightBuffs and the GPAddPlus / OfferAddPlus / CanUseProp / KickProtect fields (the fight derives them from the buffers), the 185 sent to the current room.
- **ItemBoxMgr (`itembox.rs`):** SP_ItemsBox_All and ItemMgr's time boxes (SP_TimeBox_Award_All); CreateItemBox (every IsSelect row plus one random row among the rest) as the 5-ref overload: -100 gold, -200 point, -300 gift token, 11107 exp, -800 honor.
- **Handlers (`daily.rs`):**
  - 5 SyncSystemDate: the packet back with the server time.
  - 13 DailyAward:
    - 0: AwardMgr.AddDailyAward (once a day: DayLoginCount + 1, LastAward, the first type-0 Daily_Award row starts as a buffer of ValidDate minutes) and SP_Users_LastAward.
    - 2: the egg (LastGetEgg, item 112059 into the prop bag).
    - 3: the VIP box (FindItemBoxTypeAndLv(2, VIPLevel), SP_UpdateUserLastVIPPackTime). The handler passes (gold, point, giftToken, medal, exp) to the overload's (gold, point, giftToken, exp, honor): 11107 counts as medals, as in C#.
    - 5: DailyLogList (SP_DailyLogList_Single / SP_DailyLogList_Update; the update SP never inserts).
    - The GM_NOTICE text with the item list ("Name x Count", repeats merged) and its last character replaced by ".".
  - 103 DailyRecord: the rows of SP_DailyRecordInfo_Single, each deleted.
  - 258 NoviceActivityGetAward and 259 FirstRechargeGetAward: event rewards (SP_Get_EventRewardInfo_Type / SP_Get_EventRewardGoods_Type, game DB) by mail (eMailType.Manage), UpdateEventCondition(type, condition, false, awardGot), LastOpenCard throttles of 1.5 s / 0.5 s.
- **PlayerActives (`actives.rs`):** LoadFromDatabase (SP_GetSingleActiveSystem, or the CreateActiveSystemInfo defaults) after the farm bag; SaveToDatabase after Extra (SP_Active_System_Data_Update, or SP_ActiveSystem_Add for a new info). SP_ActiveSystem_Add does not insert UserID, so the row has UserID 0 until the next save updates it by ID; C# behaves the same.
- **Minigames (`actives.rs`):**
  - 87 ChickenBoxHandler, chicken box: enter (SP_GetSingleNewChickenBox, else PayFlushView with 18 distinct CHICKEN_BOX event awards), item list (3), shuffle (5), open card (4 + the item via AddTemplate, 6 when no opens are left), eagle eye (7), flush (paid within 120 min of the last one), show all. Prices from NewChickenOpenCardPrice / NewChickenEagleEyePrice / NewChickenFlushPrice through MoneyDirect (88 when short).
  - 87 lucky star: enter (2500 money, 14 LUCKY_STAR awards with the coin 201193 in slot 0, 21 / 27 top ten / 22 records), turn (one Lucky Star 201192, 7 s cooldown, the Random-weighted draw, 23; the coin pays the pot as ActiveMoney), turn complete (24 + the award item).
  - 84 ActivityPackageHandler, ChickActivation: query, open key (SP_Active_ChickCode), awards (daily / Fri-Sun / Saturday weekly / level) by system mail. ChickActiveData keeps the C# invariant-culture dates.
  - Save: dirty chicken box rows (SP_NewChickenBox_Add / SP_UpdateNewChickenBox), then the flushed ones (Position -1 deletes them).
  - C# quirks kept (all listed in [CSHARP_BUGS_TODO.md](CSHARP_BUGS_TODO.md)): an open card is marked selected before the money check; TURN_COMPLETE compares the template's CategoryID with the coin id (so the coin is given as an item too) and can be repeated; level award 8 looks up Quality 10000, which has no rows; the day checks compare days of the month.
  - Guarded where C# throws: a type with no event awards, too few distinct templates (C# loops forever), START_TURN or TURN_COMPLETE before ENTER_GAME, an award index outside 1-10.
  - Center 90/4 (lucky star record) is sent; the Center has no handler for it.
- **Labyrinth (`labyrinth.rs`, 131):** LoadLabyrinth on the first 131 (SP_GetSingleLabyrinth, else SP_Users_Labyrinth_Add with the defaults), saved by SaveIntoDatabase (SP_UpdateLabyrinthInfo; C# only when the character is dirty).
  - DOUBLE_REWARD (11916), REQUEST_UPDATE (daily reset, clean-out time of 2 min a floor), CLEAN_OUT (WarriorFamRaidDDTPrice gift tokens, starts the 1 s timer), SPEEDED_UP_CLEAN_OUT (WarriorFamRaidPricePerMin a minute through MoneyDirect, every floor left at once), STOP_CLEAN_OUT, RESET_LABYRINTH, TRY_AGAIN.
  - The timer: a tokio task per clean-out that locks the player each second (PlayerActives.UpdateLabyrinthTime); a floor every 120 ticks (WarriorFamRaidTimeRemain for the first after login): exp (AddGP without GPAddPlus), on even floors the 40002 copy drop with the floor's item count plus hard currency, 131 [7]. It stops with the client (C# leaks it).
  - `drop.rs`: DropMgr tables (SP_Drop_Condiction_All / SP_Drop_Item_All) and CopyDrop for Road. DropInfoMgr.CanDrop (the Center's macro drops, 178) is not ported. The test DB has no copy 40002 drop.
  - The floors themselves (UpdateLabyrinth / OutLabyrinth / SendLabyrinthTryAgain) come with PvE (phase 6).
- **300 baoltfunction (`misc.rs`):** the speed-hack check. A 300 less than 4:45 after the last (or after login) sends the message, the system notice (10, this server only), AddLog "Speed", saves, bans 20 min (SP_Admin_ForbidUser) and disconnects; otherwise 300 [0] back.
- **221 UserSendGiftHandler (`misc.rs`):** shop AValue1 x count money, SP_Users_Gift_Add, SP_Users_UpdateCharmGP, the type 55 mail; an online receiver gets charmGP, 67 and the Gift mail response (117 type 4).
- **Not ported yet:** EventLiveInventory (no Event_Live row is current).

### Phase 5d: cards

- **CardInventory (`card.rs`):** capacity 100, bag slots from 5, slots 0-4 hold the equipped copies (Clone: CardID 0, Count 0, a new row at the next save). Load sends one 216 with every card; save updates dirty cards (SP_UpdateUserCard), adds new ones (SP_UserCard_Add, the CardID back), then updates the removed ones (Place -1). The BeginChanges counter is kept per player, so CardDataHandler's early returns stop the 216s as in C#.
- **CardMgr:** SP_Get_CardUpdateCondiction (Level -> row; MaxLevel = row count) and SP_Get_CardUpdateInfo ((Id, Level), first row wins, now with Damage and Guard). UpdatePlayerProperties reads the equipped cards from the bag.
- **216 CardDataHandler:** 0 equip (a Clone, EquipCardEvent, UpdatePlayerProperties) / unequip / move or stack; 1 the free 314101 card; 2 open card boxes from the equip bag (the whole stack, Count + 1-2 per box); 3 level up with every card the player has (the main-branch C#); 4 read only.
- **196 CardResetHandler:** roll (ResetCardCount cards, else ResetMoney; RandomSafe.NextSmallValue(5, NextSmallValue(6, 50)) or 39 with CardResetAlwaysMax), 196 [4, ...]; apply (to the equipped copy too, UpdatePlayerProperties, Msg1).
- **18 GetPlayerCardHandler:** the equipped cards of an online player, else SP_Users_Items_Card_Equip when SP_Users_SingleByUserID finds the player.
- **204 OpenAllCardBoxHandler:** every caddy item removed, 1-2 cards of its Property5 each, the message.
- **EquipCardEvent:** the MissionEquipCard* record conditions (83-87, 91-93, 95) with the C# set / count checks.
- **Not ported:** 183 CardUseHandler (buff / VIP / GP cards, not the card bag).
- **Verification (2026-12-16):** `tools/road-scenario/run-card.sh` (3 cards loaded, a card box in equip slot 31; 216 cmds 2, 3, 0 equip / equip again / unequip / move, 196 roll + apply, 18 self and offline, 216 cmd 1, 204 with an empty caddy, 216 cmd 4, then the early-return leak and two moves that send nothing). DB identical. All 60 packets after the first injection, and the login 216 (9th packet), match in code, length and order; the values differ only where C# draws: the box card count, the reset rolls, and the record totals (229) that follow the stats.
- **Labyrinth / gift / speed-hack verification (2026-12-16):** `tools/road-scenario/run-laby.sh` (131 2,1,3,4,5,6,6,9,7; 221 to RsCenter and to self; 300 right after login, which bans). DB identical (labyrinth row, money, gift tokens, GP / Grade / hardCurrency, the 11916s, Sys_Users_Gift, charmGP, the gift mail, the logs, the ban). Packets identical in code, length and order apart from the timer's 131 [2] ticks (one more in the Rust run: 5 s wait). The 300 that passes (no ban) needs a 5-minute wait and was not run.
- **Minigame verification (2026-12-16):** `tools/road-scenario/run-minigame.sh`. DB identical apart from the two lucky star items, whose template and count come from the draw. All 74 non-message packets after the first injection match in code, length and order, except three 64s whose length depends on the item drawn. The 117s of the award mails arrive at different times (Center round trip).
- **Fixed on the way (all mail paths):** PlayerBussiness.SendMail calls CenterServiceClient.MailNotice(ReceiverID) after SP_Mail_Send, and the Center sends 117 to an online receiver. `mail::send_mail` did not, so every mail sent by the Rust Road missed that 117.
- **Verification (2026-12-16):** `tools/road-scenario/run-daily.sh`, rstestc2 (13 with 0/0/2/2/3/5, 103, 258 (1,1) and (1,2), 259, 5).
  - DB identical: User_Buff, the new Sys_Active_System_Data row, DailyLogList, event process, user row (DayLoginCount, LastAward, LastGetEgg), bags, the reward mails.
  - Packets: every 3/64/103/117/129-26/185/258/5 matches C# apart from date bytes. The 117 of MailNotice reaches the client just after the handler's message instead of just before it (Center round-trip timing).
  - Remaining differences, as before: the random edictum ids (75), quest RandDobule, client-timed 178/218/18/94.

### Phase 5e: pets

- **PetInventory (`pet.rs`):** 20 pets, 8 adoptable. The pets sit in an arena and the slots hold indices, so GamePlayer.Pet (the equipped pet of the last UpdatePlayerProperties) keeps C#'s reference semantics (a released pet stays the fight pet until the next recompute).
  - Load: the adopt list, the eat pets, then the pets inside Begin/CommitChanges (one 68/1), with the old-to-new BaseProp migration for pets without BaseProp.
  - Save (SaveIntoDatabase, saveAdopt): SP_UserPet_Update / SP_User_Add_Pet (ID back), the new adopt pets, SP_Sys_Eat_Pets_Add/Update, then the removed pets.
  - IsDirty follows C#: only AddUserPet / AddUserAdoptPet / AddEatPets clear it.
- **PetMgr / PetMoePropertyMgr tables** (8 SPs, first row of a key wins). They provide CreatePet (5 draws), BuildProp, UpdateEvolution / GetEvolutionPropArr (NextDouble grows), GetPetSkillByKindID (kind 12 special case), ActiveEquipSkill, GetLevel / GetGP, and CreateAdoptList from drop 613 (`drop::pet_drop`, eDropType.Trminhpc).
- **BaseProp:** Json.NET output written by hand: declaration order, IsDirty last, null strings, the C# escaping. In `run-pet.sh` the Rust BaseProp equals C#'s character for character apart from the random values.
  - eQPets writes `"Template":null` where Json.NET dumps the whole ItemTemplateInfo. That field is never read back.
- **68 handlers:** 1 view (online or DB, 20 per packet, the C# SendPetInfo without a skill count), 2 add, 4 feed, 5 refresh, 6 adopt, 7 equip skill, 8 release, 9 rename, 17 fight, 18 revert, 20/21 pet equips, 22 rising star, 23 evolution, 33 eat pets. The grade < 25 gate (Msg23) comes first.
- **Elsewhere:**
  - UpdatePlayerProperties adds the pet totals, PetFightProperty(evolutionGrade) and the moe levels of the pet's equips. The moe guard goes into GetBaseDefence as HoGiap.
  - Also fixed: the equipped cards' Property4/5 + Damage/Guard in GetBaseAttack/GetBaseDefence, missed in 5d.
  - The fight-server player (64) and SendRoomPlayerAdd (94/4) carry the pet.
  - GameStart runs ReduceHunger for each player.
  - AdoptPet raises the AdoptPetCondition (48) quest event.
- **Not ported:**
  - UpdatePetFiveKillSlot on a VIP level-up (VIP level-ups are not ported).
- **Verification (2026-12-17):** `tools/road-scenario/run-pet.sh`, rstestc2 at grade 30, 22 injected 68s.
  - DB identical apart from the random grows/stats and the adopted pet (random list): sys_users_pet rows, BaseProp structure, adoptpetlist, sys_eat_pets, money / petScore / evolution, the goods.
  - All 116 packets after the first injection match in code and order. Three 68s differ in length only by the random adopted pet's name.
  - The run also shows the C# feed-from-prop-bag exploit: the food is not used up.

### Phase 5e: farm

- **PlayerFarm (`farm.rs`):** UserFarmInfo + 30 UserFieldInfo slots. Login loads SP_Get_SingleFarm / SP_Get_SingleFields, or CreateFarm (8 fields, 100 years, the pet_config PayFieldMoney / PayAutoMoney, buyExpRemainNum 20). Save: SP_Users_Farm_Update/Add and SP_Users_Fields_Update/Add. As in C# the farm and every field are rewritten on each save (the DB load sets IsDirty, only the Add SPs clear it).
- **81 handlers** (a static lock mirrors FarmProcessor._syncStop): 1 enter farm (own: crop helper stop check, the first/daily adopt list; friend: the live farm of an online owner, the DB or the "Null" placeholder otherwise, ViFarms), 2 grow, 4 gain (own crop by mail on overflow; steal from a friend with GainCount > 9), 6 pay field, 7 kill crop, 8 helper pay, 9 helper switch (stop mails the crops), 16 exit, 18 fast forward. Unknown sub-types print the C# error lines.
- **68/19 BuyPetExpItem** (in `farm.rs`): pet_exp_item_price, item 334102, buyExpRemainNum.
- **GamePlayer.farm_status / vi_farms** are atomics so the friend-farm code can read another player without taking their data lock.
- **Integer math** keeps C#'s wrap-around and `(int)double` overflow to int.MinValue; DateTime.AddDays outside years 1-9999 throws as in C#.
- **Verification (2026-12-17):** `tools/road-scenario/run-farm.sh`, rstestc2 at grade 30 with two seed stacks and three prepared fields on user 1; 22 injected packets (own farm, grow, fast forward, gain, kill, pay field, 68/19, helper on/pay/off, friend farm, four steals, exit, unknown sub-type).
  - DB identical (farm, fields, adopt list, user row, goods, mails).
  - All packets match in code, order and bytes apart from dates and the 117 Center timing.
  - The first run showed C#'s inverted steal check (only a growing crop can be stolen); Rust keeps it, logged in CSHARP_BUGS_TODO.md.

### Phase 5f: LittleGame (166)

- **`little_game.rs`:** LittleGameWorldMgr (map.data points, LittleGameBoguConfig, BoguGenerator, open/close, the 60 s spawn timer), the Bogu objects (mover and catching timers, Escaping), PlayerLittleGameInfo with the TriggeredQueue semantics (each DidEnqueue subscription sends the queue head and dequeues; a duplicate EnterWorld subscribes twice), and the 166 sub-types 2/3/4/32/33/64/65/66. ScenariObjects keeps .NET Dictionary enumeration order (freed slots reused last-freed first).
- GameServer.LittleGameScan runs every minute (open at LittleGameStartHourse, close after LittleGameTimeSpendingHours, the 5-minute notices); login sends 80 when open; Quit removes the player. Randoms come from World.rng (C#'s shared Det generator). The GM commands Open/Close are dead code in C# (no dispatcher) and are not ported.
- Other players' public fields in LoadComplete come from a snapshot each player refreshes on its own 166 packets.
- **Verification (2026-12-17):** `tools/road-scenario/run-littlegame.sh` (rstestc2, game opened by the scan). Score identical (200). Every packet sequence (inhale/uninhale actions, normalbogu/bogugiveup, livingDie + remove + property update, the removed bogu's Escaping 10 s later, the double subscription's duplicated action, empty 96 and InvalidOperationException) matches C#'s model; the runs differ in when the scan opened the game relative to the first EnterWorld (C# opened earlier) and in the random bogu positions/models.

### Phase 5f: WorldBoss room (102)

- **`world_boss.rs`:** BaseWorldBossRoom (state, player list with .NET Dictionary order, ranking), SendOpenWorldBoss (login), the WORLDBOSS_CMD sub-types 32 ENTER_WORLDBOSSROOM, 33 LEAVE_ROOM, 34 ADDPLAYERS, 35 MOVE, 36 STAUTS, 37 REQUEST_REVIVE, 38 BUFF_BUY (one at a time, like WorldBossProcessor._syncStop), the Center packets 79/80/81/82/83/85, and Quit's RemovePlayer. `rooms::leave_room` is `CurrentRoom.RemovePlayerUnsafe` from these handlers.
- C# never opens the world boss: the WorldBossScan1/2 timers are commented out and no Center sends WORLD_BOSS_START (80). So the room keeps its constructor state and creating a WordBossFight room (94/0 type 14) always fails. The scan, UpdateRank / ReduceBlood (PvE damage) and the open path of the room create need the PvE engine (phase 6).
- GamePlayer.X / Y / States are kept per player in the room state (only these handlers change them; marry rooms and hot spring are not ported). Other players' fields in ViewOtherPlayerRoom come from a snapshot each player refreshes on its own 102 packets.
- FightBuffs (buffer.rs): only the 402 / 403 money buffers' stacking is modelled, because it changes the saved buffer; ClearFightBuffOneMatch runs on LEAVE_ROOM, after the buffer load and on game over.
- **Verification (2026-12-17):** `tools/road-scenario/run-worldboss.sh` (rstestc2, 5000 money). DB identical (Money 220, buffer 403 Value 400 / ValidCount 2). Every packet identical but the timestamps (CANENTER, RANKING, ENTER, MOVE, the status updates, the NullReferenceException of status 3 without a room, revives, the 185 buffer updates, EXIT + SceneRemovePlayer, KeyNotFoundException for sub-type 99).

## Phase 6a: Freedom PvP games run by Road (2026-12-17)

- **`games.rs`:** Road's GameMgr. A std thread "GameMgr" (40 ms loop, C# pacing) owns the `game-logic` games; other threads hand it closures (`games::run`). `setup` loads the engine managers (MapMgr, ItemMgr, BallMgr, BallConfigMgr, DropMgr, PropItemMgr, WindMgr, LanguageMgr) at "GameMgr.Start()". `start_freedom` is StartGameAction's Freedom branch: the room's players become RoadPlayers, red = CurrentRoomTeam 1, then StartPVPGame (MapMgr map, `new PVPGame`, Prepare). The game's GameStopped reaches the room task as `Msg::LocalGameStopped`.
- **`road_player.rs`:** `RoadPlayer: IGamePlayer`. The PlayerInfo / items / buffs snapshot is decoded from the room's SendAddRoom packet (64), so the engine sees what Fighting sees. The side effects (AddGP, RemoveGP, AddGold, AddOffer, RemoveOffer, money, gift tokens, template items into the fight bag or the mail, ClearFightBag / ClearTempBag, OnGameOver, KillingLiving, UsePropItem, RemoveHealstone, SendTCP / messages) call the Road functions on the player's data. The game thread blocks on the player's data lock. After each one, the live fields (GP, Grade, Money, Offer, Win, Total) are copied back into the snapshot, because C#'s engine reads the live `PlayerCharacter` (GAME_OVER writes GP after AddGP). PvE-only calls log "not ported".
- **Rooms:** `ProxyGame.local`. GAME_CMD goes to `game.ProcessData` on the game thread. RemovePlayerUnsafe while playing calls `m_game.RemovePlayer(player, isKick)` and waits for the game thread, because C# runs it inline on the room thread. StartGame(null) now also sends the host the `RoomType.ToString()` translation first, like C#. `Msg::SetGamePlayerId` is GamePlayer.GamePlayerId (Parameter1 of the player's GAME_CMD packets).
- **Deadlock rule:** no tokio task waits on the game thread (or on the room task) while it holds a player's data lock.
- **SCENE_STATE (251):** sub-type 1 is RoomMgr.EnterWaitingRoom; it was missing, and the client sends it when it leaves a game room. Sub-type 0 is for marry rooms (not ported).
- **Verification (2026-12-17):** `tools/road-scenario/run-freedom.sh`, two AIR clients (rstestc1 creates a Freedom room, rstestc2 quick-joins, gets ready, the host starts; the clients load the map and play turns on their own; rstestc2 leaves after 60 s).
  - Results: DB identical (GP after the win / the leave penalty, Win/Total). GAME_OVER identical. The leave messages, the 38/67 updates and the room packets are identical, in C#'s order.
  - Expected differences: the WindMgr vane PNGs (cosmetic, as in Fighting), random map / positions, and how many turns fit in the window.
  - Not a port difference: in C# the leave message to the other player and the game's RemovePlayerAction output race, because C# calls RemovePlayer from the room thread while the game thread runs.
- **Not covered by the scenario yet:** item drops / boxes in Freedom, kills (KillingLiving quest events), fight props, the healstone, kicking during a game, logout during a game.

## Phase 6b: PvE games run by Road (2026-12-17)

- **`games.rs`:** `start_pve` is StartGameAction's PvE half plus GameMgr.StartPVEGame: the room's players (and the ally bots) become RoadPlayers, PveInfo by id (or by room type for copy 0 / 100000), `BaseGame::new_pve` with the null map, `setup_missions` by the game script, `prepare`. `mission_start` is PVEGame.MissionStart(host). `remove_player` takes the new host: C# resets the new host's `Ready` before the game's RemovePlayer. `syn_date()` is GameMgr's tick stamp (negative = WaitingPveRestart). `game_scripts::register_all()` runs at init.
- **Refusal (Rust only):** a PvE room whose game script (`BaseGame::get_script(info, hard)`) is not registered is refused at start with the C# "not ported" path, because a missing mission script panics in PrepareNewSession (C# bug, see CSHARP_BUGS_TODO). WordBossFight (14) and ConsortiaBoss (17) are always refused (their room flow is not ported). Exploration (2) and Boss (3) do nothing but SendUpdateCurrentRoom, as in C#.
- **`rooms.rs`:** StartGameAction's PvE branch (`IsPVE` + Academy): WaitingPveRestart when syn_date < 0, UpdatePveRoomTimeMode (Simple 3, Normal 2, Hard/Terror 1), ally bots for Dungeon (`min(AllyBotCount, 4 - fighters)`, names from VirtualName), the add-room packet, then `games::start_pve`. Packet 82 (GAME_MISSION_START) is StartGameMissionAction. GameStart checks IsFightLabPermission / IsPvePermission (a C# exception = the handler's error). SetupChange reads the Labyrinth floor. `Msg::UpdateBarrier` / `Msg::ResetRoom` are the room parts of GamePlayer.UpdateBarrier / ResetRoom.
- **`pve_bot_player.rs`:** PveBotPlayer (the host's clone, auto bot, no rewards); `create_pve_ally_bots`.
- **`road_player.rs`:** Set/IsPvePermission, Set/IsFightLabPermission (with the FightLabUserDrop rewards: prop bag, else mail), OnMissionOver (quest MissionOver, MissionTurnOver on a win), OnKillingBoss (no subscriber in C#), UpdateBarrier, ResetRoom, PVERewardNotice (SendSysNotice), AddHonor, LogAddMoney (empty), UpdateLabyrinth / OutLabyrinth (`labyrinth.rs`), ProcessLabyrinthAward (live `d.laby.process_award`).
- **Starting FightLab 1001 from a client:** create a room of type 5 (94/0), SetupChange (94/2) with map 1001 and a hard level 0..2, GameStart; after loading, the client's 82 starts the mission (FLSS102 / FLNS112 / FLHS122 on map 1133 / 1134).
- **Tests:** `game-scripts/tests/fight_lab_1001.rs` (engine only: prepare, session, mission start, the first turns of FLSS102). No scenario against C# yet.
- **Not covered:**
  - IGamePlayer methods still stubbed (log or no-op): UsePayBuff, UpdatePveResult, ConsortiaFight / SendConsortiaFight, RemoveMedal, the Elite methods, AddDamageScores, UpdatePublicPlayer (tempStyle), AllWorldDameBoss / WorldbossBood (0), MissionFullOver (ConsortiaTask, not ported).
  - Map 13 dungeon tickets, GameKillDrop (TurnPropertyCondition), SendItemNotice of UpdateLabyrinth's items.
  - Joining a running PvE game (EnterRoomAction with PVEGame / SessionPrepared) and PvE invitations.
  - Every dungeon other than FightLab 1001 (no scripts yet), so Labyrinth / Freshman / Academy dungeons are refused by the script check.
