# Road C# vs Rust scenario (quests, phase 5a)

Scripts used on 2026-12-16 to compare the C# and the Rust Road on the local `ddtrs` stack (docs/rust/ROAD_STATUS.md, "Phase 5a").
The paths point at the session scratchpad they ran from (`$S`); adjust `S` before reuse.

- `q.sh`: runs SQL on `ddtrs-mariadb-1`. The root password is read inside the container.
- `game.sh <dotnet|rust> <image>`: recreates `ddtrs-game-1` with that Road implementation.
  - The settings come from a saved `docker inspect` (`q5/game-inspect.json`).
  - start.sh stops the whole container when one server exits, so the Road cannot be swapped in place.
- `run.sh <dotnet|rust> <label>`: one run of the scenario.
  1. Restores the player-DB snapshot and starts the stack.
  2. Starts road-proxy on 127.0.0.1:16202, in place of the `ddtrs-fwd-road` socat.
  3. Starts the AIR client in adl as rstestc1. The password is in `$S/center/stack/rstestc.pw` and is never printed.
  4. Injects quest packets through `<label>.jsonl.inject`.
  5. Dumps questdata, the user row and the bags into `<label>.db.txt`.
- `cmp.py a.jsonl b.jsonl`: aligns the s2c packets of two runs by code, and decodes 178 when two 178s differ.

## Achievements (phase 5b)

- `run-ach.sh <dotnet|rust> <label>`: the achievement scenario, files in `$S/a5`.
  - Same snapshot and stack as `run.sh` (it calls `q5/game.sh`); the image defaults to `ddtank-game:rs-a5` (`IMG=` to change it).
  - Logs in as rstestc2, who has no Sys_Users_Record rows and a NewDay in the past. So the login creates the 90 records in the Hashtable order and goes through the new-day path, where quests and achievements share the PlayerLogin invocation list.
  - Injects 230 for 5081 (title + 50 points), 5094 (20 points), 5094 again (already done) and 999999 (unknown).
  - Dumps Sys_Users_Record, AchievementData, Sys_User_Rank and the user row into `<label>.db.txt`.

## Daily awards (phase 5c)

- `run-daily.sh <dotnet|rust> <label>`: files in `$S/c5`, image `ddtank-game:rs-c5` by default.
  - rstestc2 again. Before the start: Conditions = 10 for event type 1 (so 258 (1, 1) passes its condition and mails the rewards), and no Sys_Active_System_Data row (the login creates one).
  - Injects 13 with 0, 0, 2, 2, 3, 5 (daily buffer twice, egg twice, VIP box, daily log), 103, 258 (1, 1) and (1, 2), 259 and 5.
  - Dumps User_Buff, the last Sys_Active_System_Data rows, DailyLogList, the event process, the user row, the bags, the mails and DailyRecordInfo into `<label>.db.txt`.

## Minigames (phase 5c)

- `run-minigame.sh <dotnet|rust> <label>`: files in `$S/c6`, image `ddtank-game:rs-c6` by default.
  - rstestc2 with Money 100000, 3 Lucky Stars (201192) in the prop bag and an unused chick code TESTCHICK00001.
  - Injects 87: enter chicken box (10), shuffle (15), open card 0 twice (13), eagle eye 1 (11), paid flush (14), show all (12), lucky star enter (31), turn (33) + complete (34), a turn inside the 7 s cooldown, another turn + complete, close (32).
  - Then 84 ChickActivation: query, open key, daily award twice, level award 1, an unavailable award, query.
  - Dumps Sys_Active_System_Data, a New_ChickenBox_Data summary, ChickActive_Number, money, bags, mails and the event process into `<label>.db.txt`.
  - The awards are random, so compare with `seq.py <label>.jsonl` (one line per packet after the first injection): codes, lengths and order must match; item ids and counts will not.


## Labyrinth, gift, speed-hack (phase 5c)

`run-laby.sh <dotnet|rust> <label>`: rstestc2 with a labyrinth row (progress 4, last date yesterday), 3 x 11916 in the prop bag, 10000 gift tokens. Injects 131 (2, 1, 3, wait 5 s, 4, 5, 6, 6, 9, 7), 221 to RsCenter and to self, then 300 right after login (bans for 20 minutes: restore `q5/snap-player.sql` afterwards).

## Cards (phase 5d)

`run-card.sh <dotnet|rust> <label>`: rstestc2 with three cards (314102 x50 at 6, 314103 level 21 at 7 and its equipped copy at 0) and a card box 20101 x3 in equip slot 31. Injects 216 (2, 3, 0 ...), 196 (0 then 1), 18 (self, RsCenter), 216 cmd 1, 204, 216 cmd 4, then the early return (216 0 [5,5]) and moves that no longer send 216.

- `run-pet.sh <dotnet|rust> <label>`: pets (68 sub-types 1, 2, 4, 5, 6, 7, 8, 9, 17, 18, 20-23, 33) for rstestc2 at grade 30, with an egg, food, a pet hammer and the stones in the bags.
- `run-farm.sh <dotnet|rust> <label>`: the farm (81 sub-types 1, 2, 4, 6, 7, 8, 9, 16, 18 and an unknown one) and pet 68/19 for rstestc2 at grade 30, with seeds in the farm bag; steals from the offline user 1's farm (fields set up in the DB).
- `run-littlegame.sh`: LittleGame 166 (opened by LittleGameScan at the current hour; start before minute 53).
- `run-worldboss.sh`: the world boss room, WORLDBOSS_CMD 102 sub-types 32-38 (the boss itself never opens).
- `bg-adl.sh <app id> <user> <pw file> <log>`: starts the AIR client in the background. It uses a copy of app.xml with a normal window at x = -3000 (off-screen), then gives the focus back to the app that was in front. adl runs one instance per app id.
- `run-freedom.sh`: a Freedom game run by Road (phase 6a). Two background AIR clients: rstestc1 (`vd.ddtank.air`) and rstestc2 (`vd.ddtank.air2`). Injection uses `@<user>`. Compare the DB dumps, and the s2c sequences per connection after the first 94 injection.
- `run-fightlab.sh`: a FightLab (room type 5) PvE game on map 1001, run by Road (phase 6b). One background client, rstestc1. The client cannot open the FightLib scene for an injected room, so the script injects what that scene sends: 82 `01` (StartGameMission), then 91 sub 0x10 loading 100. The player never shoots; each turn lasts about 30 s. `HARD=` sets the hard level, `WAIT=` the time before leaving (default 300 s).
