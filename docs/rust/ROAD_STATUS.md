# Road.Service (Game.Server) port: status (phase 1, 2026-12-09)

Plan: GAMESERVER_PLAN.md. Phase 1 = skeleton + login + hall.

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
| - | CardInventory (216), QuestInventory, AchievementInventory (SendInitAchievements / 231), EventLiveInventory, pets, avatar collection load | various | **not sent** (phase 5) |
| 4 | farm bag (13) | 64 | ported |
| 5 | SendLoginSuccess | 1 | ported (all fields, incl. weekly rank = position in SP_UserMatch_All_DESC) |
| - | Actives.SendLittleGameActived (only if a little game is open) | - | skipped (never open at login) |
| 6 | SendUpdatePublicPlayer | 67 | ported |
| 7 | SendWeaklessGuildProgress | 15 | ported (Bussiness Base64 quirks, CheckLevelFunction, GAIN_ADDONE, OLD_PLAYER) |
| 8 | SendDateTime | 5 | ported |
| 9 | SendDailyAward | 13 | ported |
| - | LoadMarryMessage | - | not sent (phase 4) |
| 10 | Rank.SendUserRanks | 34 | ported (valid ranks; RankMgr date titles 602/688 added by RankMgr.FindRankDate are not) |
| - | UpdateHonor (honorId != 0), Farm.LoadFarmLand | - | not sent |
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
| - | SendOpenWorldBoss | 102 | **not sent** (world boss room not ported) |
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
  - 176/179/181: ignored (quests, phase 5).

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
