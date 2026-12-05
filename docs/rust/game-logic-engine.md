# DDTank 4.1 battle engine (Game.Logic as driven by Fighting.Server): reference for the Rust port

Scope: `Game.Logic` (net8.0) running inside `Fighting.Server`, which only ever runs `BattleGame : PVPGame` (see 5.1).
Paths without a project prefix are in `Game.Logic/`. Line numbers are from the current `main` (commit bee61e2).
Everything below comes from reading the code; nothing was executed.

Conventions used in this doc:
- "queue" = `BaseGame.m_actions` (the action queue).
- "now()" = `TickHelper.GetTickCount()` (`TickHelper.cs:9-12`), a monotonic millisecond clock (Stopwatch based).
- "tick" = the `long tick` argument of `BaseGame.Update(tick)`, sampled by the GameMgr loop **once per loop iteration**.
- RNG streams A..F are defined in section 4.1.

---

## 1. Game loop & timing

### 1.1 Class chain and lifecycle state machine

`AbstractGame` (`AbstractGame.cs`) → `BaseGame` (`BaseGame.cs`) → `PVPGame` (`PVPGame.cs`) → `Fighting.Server.Games.BattleGame` (`Fighting.Server/Games/BattleGame.cs:11`).

- `AbstractGame` holds `Id`, `m_roomType`, `m_gameType`, `m_mapType` (Match/EliteGame* → `PairUp`, else `Normal`, L61-74), `m_timeType`; events `GameStarted`, `GameStopped` (L29-31). `Start()`/`Stop()` just raise them (L77-89). `Dispose` is once-only via `Interlocked` (L122-128).
- `BattleGame` only overrides packet routing (`SendToAll` → both `ProxyRoom`s, `SendToTeam` → team 1 = red room, else blue room, L28-50) and `RemovePlayer` (also removes from the ProxyRoom, L52-74). **No battle logic**. Note: BattleGame passes `roomBlue.RoomId` as `roomId` (L22).
- `eGameState` (`eGameState.cs`): `Inited, Prepared, Loading, GameStartMovie, GameStart, Playing, GameOverMovie, PrepareGameOver, GameOver, TryAgain, Stopped, SessionPrepared, ALLSessionStopped, Waiting` (values 0..13). **PVP uses only Inited → Prepared → Loading → Playing → GameOver → Stopped.**

How Fighting.Server creates a game (`Fighting.Server/Rooms/ProxyRoomMgr.cs:331-350` → `Fighting.Server/Games/GameMgr.cs:199-222`):
1. `mapIndex = MapMgr.GetMapIndex(0, 0, serverId)` (ThreadSafeRandom draw, section 4), `roomType = Match`, `gameType` = the rooms' common type (else `Free`), **`timeType = 2`** (hard-coded, L340).
2. `GameMgr.StartBattleGame`: `MapMgr.CloneMap(MapMgr.GetMapIndex(mapIndex, (byte)roomType, serverId))` (`mapIndex` is now non-zero and valid, so no second draw), `new BattleGame(m_gameId++, ...)`, add to `m_games`, **`game.Prepare()` on the matchmaking thread**, `SendStartMessage` (chat/buff packets).

Constructor work, in order (`BaseGame.cs:232-282`, then `PVPGame.cs:84-142`):
- `BaseGame`: `m_random = new Random()` (stream A, L241), `PhysicalId = 0`, `Cards = new int[9]` (21 for Dungeon), `m_gameState = Inited`.
- `PVPGame`: `GameProperties.Refresh()` (DB reload, L87). For each red player then each blue player: `new Player(gp, PhysicalId++, this, team(1 red / 2 blue), hp)`, `fp.Reset()`, `fp.Direction = (m_random.Next(0,1)==0) ? 1 : -1` (always 1, but **consumes one stream-A sample per player**), `fp.Config = new PlayerConfig()`, `AddPlayer` (adds to `m_players` dict, and to `m_turnQueue` if `Weapon != null && !IsViewer`, `BaseGame.cs:370-380`). Any player with Grade <= 9 sets `FrozenWind = true` (wind is always 0, no draws); Grade <= 15 sets `FreeFatal = true` (L103-111, L128-136). Team average levels are floats.

State transitions. All of them go through `CheckPVPGameStateAction` (`Actions/CheckPVPGameStateAction.cs:19-65`), which switches on `GameState` when its time comes:

| State when the action runs | Call | What happens |
|---|---|---|
| `Inited` | `PVPGame.Prepare()` (L663-671) | Normally called directly by GameMgr instead. Sends GAME_CREATE (91/101, `BaseGame.SendCreateGame` L2037-2144), sets `Prepared`, `CheckState(0)`. |
| `Prepared` | `StartLoading()` (L868-878) | `ClearWaitTimer`, send 91/103 (`SendStartLoading(60)`, L2916-2945: map id, loading files, pet skill pics), `VaneLoading()` (one 91/241 wind-pic packet per WindMgr entry), **enqueue `WaitPlayerLoadingAction(this, 61000)`**, set `Loading`. |
| `Loading` | `if (IsAllComplete()) StartGame()` (L797-866) | `IsAllComplete` = every player in `m_players` has `LoadingProcess >= 100` (`BaseGame.cs:1629-1639`). |
| `Playing` | if `CurrentPlayer == null \|\| !CurrentPlayer.IsAttacking`: `if (TurnIndex >= 100 && RoomType == Match) GameOver();` then `if (CanGameOver()) GameOver(); else NextTurn();` | `NextTurn` returns immediately if `GameOver` already ran (state check, L618). |
| `GameOver` | `Stop()` (L880-900) | Auto-`TakeCard` for players with `CanTakeOut > 0`, clear `m_players`, set `Stopped`, raise `GameStopped` (ProxyRoom handler `Fighting.Server/Rooms/ProxyRoom.cs:192`). |

`StartGame` details (L797-866). The order matters for RNG and packets:
1. `m_gameState = Playing`, `ClearWaitTimer()`, send 91/131 SYNC_LIFETIME.
2. `mapPos = MapMgr.GetMapRandomPos(mapId)` (ThreadSafeRandom `Next(2)`: whether the PosX/PosX1 lists are swapped between teams; returns **copies** of the lists, `MapMgr.cs:88-114`).
3. For each player in `GetAllFightingPlayers()` (m_players order, excluding viewers): `Load_Kill_Suit` (DB, message only); `player.Reset()` (2nd full reset, see 3.2); `GetPlayerPoint(mapPos, team)` = `list = team==1 ? PosX : PosX1; idx = m_random.Next(list.Count); remove it` (`BaseGame.cs:1541-1548`); `SetXY`; `m_map.AddPhysical(player)`; `player.StartMoving()` (snap down to ground, or die if there is no ground, `Player.cs:2681-2705`); `player.StartGame()` (empty); then write the per-player block of packet 91/99.
4. `pkg.WriteDateTime(DateTime.Now)`, send. Viewers `Die()`. `VaneLoading()` again. **`WaitTime(playerCount * 1000)`**. `OnGameStarted()`, which raises `GameStarted`; that completes `WaitPlayerLoadingAction` (`Actions/WaitPlayerLoadingAction.cs:18-22`).

`GameOver` (L330-562). Only the battle-relevant parts:
- Sets `GameOver` and `ClearWaitTimer`; `CurrentTurnTotalDamage = 0`. `winTeam` = team of the first living player in m_players order; if none, `CurrentPlayer.Team`.
- Reward maths (doubles, `Math.Ceiling`, a second `new Random()` stream, `DateTime.Now` gold time) only feed the 91/100 GAME_OVER packet and IGamePlayer calls. They do not affect battle state.
- Then `OnGameOverLog`, **`WaitTime(20000)`**, `OnGameOverred()`. The queue drains, and 20 s later `CheckState` → `Stop()`.

### 1.2 `BaseGame.Update(long tick)`: the whole scheduler (`BaseGame.cs:3174-3216`)

```
Update(tick):
  if (m_passTick >= tick) return;          // paused (Pause/Resume, L1813-1818, L1915-1918)
  m_lifeTime++;                             // counts Updates; written into Parameter2 of every SendToAll packet (L2982-2985)
  if (GameState == Stopped) return;
  temp = clone(m_actions); m_actions.Clear();      // under lock(m_actions)
  CurrentActionCount = temp.Count;
  if (temp.Count > 0):
      left = []
      foreach action in temp (in order):
          try { action.Execute(this, tick); if (!action.IsFinished(tick)) left.Add(action); }
          catch (Exception) { log }          // an exception drops that action
      AddAction(left)                        // appended AFTER whatever was enqueued during this Update
  else if (m_waitTimer < tick):
      CheckState(0)                          // PVPGame override: AddAction(new CheckPVPGameStateAction(0)) (PVPGame.cs:325-328)
```

Consequences the Rust scheduler must reproduce exactly:
- An action enqueued during Update N, even with delay 0, executes at Update N+1 at the earliest. Its deadline is `now() + delay` taken **at construction**, which can be later than tick N+1 if the loop jittered.
- Queue order after Update N is `[actions enqueued during N (in enqueue order)] ++ [unfinished carry-overs (in their previous order)]`.
- The idle check (`CheckState(0)`) only happens on an Update whose snapshot was **empty**. The state machine therefore advances on the Update **after** the queue empties, and only once `m_waitTimer < tick` (strict). `CheckPVPGameStateAction(0)` itself then runs on the next Update. So the minimum latency from "queue empty" to NextTurn is two Updates (2 × 40 ms).
- `m_waitTimer` is only raised by `WaitTime(d)`: `m_waitTimer = max(m_waitTimer, now() + d); long_1 = m_waitTimer` (L3239-3243). It is reset to 0 by `ClearWaitTimer()` (L595-598) in `StartLoading`, `StartGame`, `NextTurn` and `GameOver`.
- `Pause(t)`: `m_passTick = max(m_passTick, now() + t)`. In PVP it is only called by `ProxyPlayer.UsePropItem` (`Fighting.Server/GameObjects/ProxyPlayer.cs:587-592`, 500 ms). `Resume()` sets it to 0 from the network thread (`Fighting.Server/ServerClient.cs:114`).

`IAction` (`Actions/IAction.cs`): `void Execute(BaseGame, long tick); bool IsFinished(long tick);`

`BaseAction` (`Actions/BaseAction.cs`), the base of almost all actions:
- ctor `(delay, finishDelay=0)`: `m_tick = now() + delay; m_finishDelay = finishDelay; m_finishTick = long.MaxValue`.
- `Execute`: `if (m_tick <= tick && m_finishTick == long.MaxValue) ExecuteImp(game, tick)`. The default `ExecuteImp` calls `Finish(tick)`.
- `Finish(t)`: `m_finishTick = t + m_finishDelay`. `IsFinished(t)`: `m_finishTick <= t`.
- **So an action with `finishDelay > 0` stays in the queue for `finishDelay` ms after it executed, and that blocks the idle check (turn progression).** This is how FightAchievement (1500), LivingSay (1000 by default), LivingDie/DieByBomb (1000) and LivingFalling (2000) visibly delay the next turn.

GameMgr loop (`Fighting.Server/Games/GameMgr.cs:70-99`, `THREAD_INTERVAL = 40`, L279): one thread; `tick = now()` per iteration; `Update(tick)` for every game (a copy of `m_games.Values`); then the stopped-game sweep every 60 s. It sleeps the remaining budget (accumulated debt, see 4.2).

### 1.3 Action catalogue (`Actions/`, 53 files)

Construction sites from a grep for `new X(` over Game.Logic + Fighting.Server. "PVP?" = reachable in a Fighting.Server battle.

| Action | Base (delay, finishDelay) | Effect of Execute | Created at | PVP? |
|---|---|---|---|---|
| `CheckPVPGameStateAction` | IAction; `m_tick = now()+delay`; finishes on first run with `m_tick <= tick` | state machine (1.1) | `BaseGame.cs:768`, `PVPGame.cs:327` (`CheckState`) | yes, core |
| `WaitPlayerLoadingAction` | IAction; deadline `now()+maxTime`; subscribes `GameStarted` | after the deadline, if still `Loading`: `SendPlayerRemove` + `RemovePlayer` for every player with `LoadingProcess < 100`, then `CheckState(0)` | `PVPGame.cs:875` (61000) | yes |
| `WaitLivingAttackingAction` | BaseAction(delay); subscribes `living.EndAttacking` → `Finish(now())` | at the deadline, if `game.TurnIndex == m_turnIndex && living.IsAttacking`: `StopAttacking()` + `CheckState(0)` (turn timeout) | `PVPGame.cs:652` with delay `(m_timeType + 20) * 1000` = **22000 ms** in Fighting | yes, core |
| `ProcessPacketAction` | IAction; always finished | `if (!player.IsActive) return; type = ReadByte(); CommandMgr.LoadCommandHandler(type)?.HandleCommand(game, player, pkt)` (exceptions logged) | `BaseGame.cs:1835` (`ProcessData`) | yes, core |
| `RemovePlayerAction` | IAction | `player.DeadLink()` (`IsActive = false`; `Die()` if living) | `BaseGame.cs:1900` | yes |
| `LivingDieAction` | (delay, 1000) | `living.Die(sendClient)` | `Living.cs:869` `Die(delay)` | rare (effects) |
| `LivingDieByBombAction` | (0, 1000) | `living.OnDieByBomb()` (virtual, empty in Player) | `Living.cs:1886, 2176` (lethal damage) | yes |
| `LivingAddBloodAction` (file name `LivingAddBloodAction .cs`, with a space) | (delay, 0) | `AddBlood(v, type)` | `Living.cs:692` | effects |
| `LivingDelayEffectAction` | (delay) | `effect.Start(living)` | `Living.cs:696` `AddEffect(e, delay)` | effects |
| `LivingDelayPetEffectAction` | (delay) | `petEffect.Start(living)` | `Living.cs:701` `AddPetEffect(e, delay)`, used by most AE pet skills with delay 0 | pets |
| `LivingAfterShootedFrozen` | (delay, 0) | `OnAfterTakedFrozen()` | `Living.cs:706`, `SimpleBomb.cs:157` (NPC only) | PVE |
| `LivingAfterShootedAction` | (delay, 0) | `OnAfterTakedBomb(); OnAfterTakeDamage(owner)` (both virtual, empty for Player) | `Living.cs:711` (`SendAfterShootedAction`, **called for every bombed living**, `SimpleBomb.cs:345`), `SimpleBomb.cs:320` | yes (no-op for players, but it occupies the queue until its time) |
| `LivingBeforeShootedAction` | ((int)((lifeTime+0.5f)*700f), 0) | `OnBeforeTakedBomb()` (empty for Player) | `SimpleBomb.cs:267` | yes (no-op) |
| `LivingAfterHealAction` | (delay, 0) | `target.OnHeal(blood)` | `SimpleBomb.cs:239` (NPC helpers) | PVE |
| `FightAchievementAction` | (delay, **1500**) | 91/238 only if Match/Freedom | `Living.cs:2143, 2174`, `SimpleBomb.cs:516, 528, 539`, `Player.cs:2476`, `Spells/FightingSpell/BreachDefenceSpell.cs:15/20`, `PE1435.cs:67` | yes, and it **delays the turn** |
| `LivingSayAction` | (delay, finishTime, default 1000) | 91/59 | equip effects on proc (`Effects/*`), `Living.Say` | yes |
| `PhysicalObjDoAction` | (delay, movieTime) | set `CurrentAction` + 91 play-action packet | `PhysicalObj.cs:89` | rare |
| `GhostMoveAction` | (0, 1000) | moves a dead player toward `TargetPoint`. The `m_v.Normalize(2)` return value is **discarded**, so the step is the full vector. | `Player.cs:2677` (`StartGhostMoving` in `PrepareNewTurn`) | yes (dead players) |
| `PlayerSpeedMultAction` | (0, delay) | `SpeedMultX(18)`, step by `m_v`. `Normalize(20)` is also discarded. | `Player.cs:2733` | pet skills |
| `LivingFallingAction` | (delay, 2000) | per execution: `SetXY(toX, Y+speed)` until it reaches `toY`, then die if out of map, optional callback | `Living.cs:952, 960, 981`, `Player.cs:2966` | rare in PVP (Player snaps instantly, 2.4) |
| `LivingShootAction` | (delay) | bots/NPC: `GetShootForceAndAngle` then `ShootImp` | `Living.cs:1917` (`ShootPoint`) | AutoBot only |
| `LivingCallFunctionAction` / `CallFunctionAction` | (delay) | invoke a callback | `Living.cs:801, 808` | bot, effects |
| `LivingChangeDirectionAction` | (delay) | `Direction = d` | `Living.cs:840, 852` | bot |
| `LivingSealAction` / `LivingOffSealAction` | (delay, 2000/1000) | add/stop `SealEffect` | `Living.cs:1662, 1667, 1947` | effects |
| `LivingBeatAction`, `LivingBeatDirectAction`, `LivingBoltMoveAction`, `LivingJumpAction`, `LivingMoveToAction`, `LivingFlyToAction`, `LivingPlayeMovieAction`, `LivingRangeAttackingAction` | | NPC/boss AI movement and attacks | `Living.cs` | PVE (reachable only from AI) |
| `CheckPVEGameStateAction`, `FocusAction`, `FocusFreeAction` | | | `PVEGame.cs` | PVE |
| Never constructed: `BotBuffItemsAction`, `BotShootAction`, `GameShowCardAction`, `LivingCreateChildAction`, `LivingDirectSetXYAction`, `LivingMoveToAction2`, `LivingRotateTurnAction`, `LivingUpdatePropertyAction`, `LivingWalkToAction`, `LockFocusAction`, `PlayBackgroundSoundAction`, `PlaySoundAction`, `PlayerMoveAction`, `ShowBloodItem` | | | none | dead |

### 1.4 Turn advance: `PVPGame.NextTurn()` (`PVPGame.cs:616-661`)

Exact order (each step can draw from stream A or raise events):
1. Return if not `Playing`. `ClearWaitTimer()`.
2. `ClearDiedPhysicals()` (`BaseGame.cs:554-588`): removes non-living entries from `m_livings` (+`Dispose`) and **from `m_turnQueue` (dead players leave the turn queue here)**. Then, iterating `m_map.GetAllPhysicalSafe()` (HashSet order), it removes every non-living, non-Player physics from the map (spent `SimpleBomb`s, picked boxes). Removal order defines HashSet free-list reuse (4.3).
3. `CheckBox()` (L652-667): boxes with `!IsLiving` are removed from `m_tempBox` and from the map (91/53 packet).
4. `m_turnIndex++`.
5. `newBoxes = CreateBox()` (L692-764):
   - `num1 = m_players.Count + 2`.
   - If `CurrentTurnTotalDamage > 0`: `num2 = m_random.Next(1,3)`, clamp so that `tempBox.Count + num2 <= num1`, and if `num2 > 0` call `DropInventory.BoxDrop(roomType, ref info)` (ThreadSafeRandom static stream). `CurrentTurnTotalDamage` is the **last** hit's damage (`Living.cs:1293`). In PVP it is reset only in `GameOver`, so after the first hit this branch runs every turn.
   - Dead players (`IsActive && !IsLiving`): `m_random.Next(diedCount)` (value unused). Then `CreateGhostPoints()` if `m_tempGhostPoints.Count < num1`: `DrawCirclePoints(BackroundHeight, 30, BackroundHeight-180, center)` (L669-683, `Math.Cos/Sin`, `(int)` truncation). Fisher-Yates-like swap shuffle (one `Next(count)` per index). `num5 = died + num1 - CheckGhostBox()`. If `count > num5`, then for each of `num5`: `type = {2,3}[Next(2)]`, `pt = Next(count)` → `AddGhostBox` (map add only, **not sent here**).
   - If `info != null`: shuffle `m_tempPoints` (bomb trajectory sample points, 2.3) the same way, then create `min(info.Count, tempPoints.Count)` item boxes (`num2` is effectively ignored). `m_tempPoints` and `m_tempGhostPoints` are cleared.
   - Box ids come from `PhysicalId++`. Box rect is `(-15,-15,30,30)` (`Phy/Object/Box.cs`).
6. `foreach (Physics p in m_map.GetAllPhysicalSafe()) p.PrepareNewTurn()`, in HashSet order. `Player.PrepareNewTurn` (`Player.cs:2105-2147`): clear `ItemFightBag`; `TotalHitTargetCount++` if `CurrentIsHitTarget`; `m_energy = (int)Agility/30 + 240 (+ConsortionAddEnergy)`; reset pet/skill flags; `m_shootCount = 1`, `m_ballCount = 1`; `m_flyCoolDown--`; `SetCurrentWeapon(MainWeapon)` (may send 91/20 CHANGE_BALL); reset to the main ball; `StartGhostMoving` if dead; `SpeedMultX(3)` unless `PetEffects.StopMoving` (sends 91/41 "speedX"); then `Living.PrepareNewTurn` (`Living.cs:1570-1586`): `CurrentDamagePlus = CurrentShootMinus = 1f`, `IgnoreArmor = ControlBall = NoHoleTurn = CurrentIsHitTarget = false`, `AddedValueEffect = 1`, `Prop1 = Prop2 = 0`, `lastShots.Clear()`, and **raises `BeginNextTurn`**.
7. `LastTurnLiving = current`. `m_currentLiving = (turnIndex == 1 ? FindFirstHumanAgainstBot() : null) ?? FindNextTurnedLiving()`.
   - `FindAllTurnLiving()` (L1060-1071): `m_turnQueue` entries that are (`Player && IsLiving && IsActive`) or (`SimpleBoss && Config.IsTurn && IsLiving`).
   - `FindNextTurnedLiving()` (L491-513): `idx = m_random.Next(list.Count)` (**always one draw**, even for 1 candidate), `cand = list[idx]`, then a scan `for i: if (list[i].Delay < cand.Delay && list[i].IsLiving) cand = list[i]` (strict `<`), then `cand.TurnNum++`. Ties keep the random candidate only if it is already minimal; otherwise the first minimal element in list order wins. **An empty list returns null and NextTurn then throws an NRE at L633.** Normally unreachable because `CanGameOver` runs first.
   - `FindFirstHumanAgainstBot()` (L598-614): only when an AutoBot plays. LINQ `OrderBy(Delay)` (stable), no draw.
8. Wind: `if (current.VaneOpen) UpdateWind(GetNextWind(), false)`. `VaneOpen = Grade >= 9` (`Player.cs:439/2232`). `GetNextWind` (L1463-1488):
   ```
   if FrozenWind: return 0f                      // no draws
   num = (int)(Wind * 10f)                       // float multiply, truncation
   if num > m_nextWind: num2 = num - Next(11); (inner re-target is dead code)
   else:                num2 = num + Next(11); if num >= m_nextWind (i.e. ==): m_nextWind = Next(-40, 40)
   return (float)num2 / 10f
   ```
   `m_nextWind` starts at 0 and `map.wind` starts at 0f. `UpdateWind` (L3218-3228) assigns only if `!m_confineWind && wind != new`. No packet here: the wind goes out in 91/6.
9. If `current` is a Player whose nick equals `ContinuousRunningPlayer`: a chat message to everyone (`ContinuousRunningPlayer` is set to the current nick at the end of every NextTurn, L659, so this fires whenever the same player acts twice in a row).
10. `MinusDelays(current.Delay)`: subtract from **every** `m_turnQueue` entry (L1773-1779).
11. `current.PrepareSelfTurn()`:
    - `TurnedLiving.PrepareSelfTurn` (`Phy/Object/TurnedLiving.cs`): `DefaultDelay = m_delay`; if `IsFrost || BlockTurn`: `AddDelay(GetTurnDelay())`.
    - `Living.PrepareSelfTurn`: `AttackGemLimit--`, `DefendGemLimit--` if > 0; **raises `BeginSelfTurn`** (frost/continue-blood effects count down here).
    - `Player.PrepareSelfTurn` (`Player.cs:2149-2167`): `m_useitemCount = 0`, `DefaultDelay = m_delay`, `m_flyCoolDown--`, send 91/4 to that player only, decrement pet-skill cooldowns.
12. If `!current.IsFrost && current.IsLiving`: `current.StartAttacking()`, then send 91/6 TURN (`SendGameNextTurn`, L2190-2238: wind as `(int)((double)Wind*10.0)`, vane bytes, `getTurnTime()` (timeType 2 → 10), new boxes, every player's state, `TurnIndex`), then enqueue `WaitLivingAttackingAction(current, turnIndex, (timeType+20)*1000)`.
    - `Player.StartAttacking` (`Player.cs:2627-2645`): heal stone (dead in Fighting: `!IsSpecialPVE()` is false for Match/Freedom, and `ProxyPlayer.RemoveHealstone()` returns false), **`AddDelay(GetTurnDelay())`**, then `Living.StartAttacking`: `m_isAttacking = true`, raises `BeginAttacking`.
    - A frozen current living gets no TURN packet and no timeout action. The queue is then empty, so the next idle check immediately advances again.
13. `ContinuousRunningPlayer = (current as Player).PlayerDetail...` (NRE for a non-Player; impossible in PVP). `OnBeginNewTurn()` raises game `BeginNewTurn` (no subscribers in Fighting).

Delay bookkeeping summary (`TurnedLiving.m_delay`):
- `Reset`: `m_delay = GetTurnDelay() = (int)(1600.0 - 1200.0*Agility/(Agility+1200.0) + Attack/10.0)` (double maths, truncation; `TurnedLiving.cs`).
- Turn start: `MinusDelays(min)`, then `+GetTurnDelay()` in `StartAttacking` (+ again in PrepareSelfTurn if frozen/blocked).
- `FireTag` (cmd 96) → `PrepareShoot(speedTime)` (`Player.cs:2169-2178`): `AddDelay(min(speedTime, GetTurnWaitTime()) * 20)`. **`GetTurnWaitTime()` returns `m_timeType` (= 2)**, so this adds at most 40. It is skipped when `GameProperties.BotMatchIgnoreAimTime && HasAutoBot`. Also `TotalShootCount++`.
- After the last shot: `AddDelay(ball.Delay + weapon.Property8)` (gold weapons use `GoldEquip.Property8`), `Player.cs:2496`.
- Skip (cmd 12): `AddDelay(100)` (`Player.cs:2555`). Props: `m_delay += Property5` (`UseItem(item)`, L2779) or `AddDelay(Property5)` (`UseItem(item, place)`, L2796; for a dead user it is added to `CurrentLiving`). Second weapon: `m_delay += Property5` (L2844).
- `AddDelay` (`TurnedLiving.cs`) is `m_delay += v`, except in PVE.

### 1.5 End-to-end: one shot

1. **Transport.** The client's packet arrives at Game.Server, which forwards it to Fighting.Server as code 2. `ServerClient.OnRecvPacket` → `HanleSendToGame` (`Fighting.Server/ServerClient.cs:410-418`): `game = GameMgr.FindGame(pkg.ClientID)`, `inner = pkg.ReadPacket()`, `game.ProcessData(inner)`. The inner packet is code 91 with `Parameter1 = Player.Id` (the in-game physical id). `BaseGame.ProcessData` (L1830-1837) enqueues `ProcessPacketAction(player, inner)` from the **network thread**.
2. **Dispatch (next Update).** `ProcessPacketAction.Execute`: `if (!player.IsActive) return;` read the `eTankCmdType` byte → `CommandMgr.LoadCommandHandler(code)` → `HandleCommand(game, player, pkt)`.
3. **Aim.** cmd 96 `FireTagCommand` (`Cmd/FireTagCommand.cs`): if attacking, echo the packet to all (with `Parameter1 = player.Id`), send 91/131 SYNC_LIFETIME; `if (ReadBoolean()) PrepareShoot(ReadByte())`.
4. **Fire.** cmd 2 `FireCommand` (`Cmd/FireCommand.cs:19-85`): if attacking, read `x, y` (the **shot origin, trusted from the client**), `CheckShootPoint` (always true), read `force, angle`. The auto-aim branch for `aimUsers` is dead (the list is empty). Then `player.Shoot(x, y, force, angle)`.
5. **`Player.Shoot`** (`Player.cs:2417-2547`):
   - `if (game.FreeFatal && Grade <= 15) new FatalEffect(0, 15112004).Start(this)` (constructing it **re-seeds stream B**).
   - If `m_shootCount == 1`: `PetEffects.ActivePetHit = true`.
   - If `m_shootCount > 0`: `EffectTrigger = false`; raise **`PlayerShoot`** (gem procs: stream B draws); ball id = current ball; if `m_ballCount == 1 && !IsSpecialSkill && m_isBombOrIgnoreArmor == 0` then prop 20002 → multi-ball id, prop 20008 → add-wound id; raise **`PlayerAnyShellThrow`**, then **`BeforePlayerShoot`**; special skill: `ControlBall = false`, `SpecialSkillDelay = 2000`; item 10020 → `IgnoreArmor = true`, item 10022 → ball 4 (nuke); a CURE ball type forces `m_ballCount = 1` and `ShootCount = 1`.
   - **`ShootImp(id, x, y, force, angle, m_ballCount, ShootCount)`** (`Living.cs:1761-1870`):
     - Build packet 91/2 with wind `(int)((double)map.wind*10.0)` and vanes.
     - For `i in 0..bombCount`: `i==1`: ×0.9, angle −5; `i==2`: ×1.1, angle +5. `vx = (int)(force*k*Math.Cos((angle+da)/180.0*Math.PI))`, `vy = (int)(force*k*Math.Sin(...))` (doubles, truncation).
     - `new SimpleBomb(PhysicalId++, type, this, game, ballInfo, tile, ControlBall, angle)`, `SetXY(x,y)`, `setSpeedXY(vx,vy)`, `totalShotTurn` bookkeeping, **`m_map.AddPhysical(bomb)`** (this computes the forces with the *current* wind, 2.3), **`bomb.StartMoving()`**. This simulates the **entire flight and explosion synchronously**, damage included, before the next bomb is created. So bomb i+1 sees the terrain dug by bomb i, and the HP changes from bomb i.
     - Append the bomb's block (ids, origin, velocity, ball id, particles, `Radii*1000/4`, `(int)Power*1000`, then the `BombAction` list: `TimeInt, Type, P1..P4`). `num2 = max(lifeTime)`.
     - Pet-attack block (from the first bomb's `PetActions`). Send to all.
     - `LastLifeTimeShoot = (int)((num2 + 2f + (float)(bombCount/3)) * 1000f) + PetEffects.Delay + SpecialSkillDelay` (int division inside, float maths). **`WaitTime(LastLifeTimeShoot)`**.
   - On success: undo the 10020/10022 flags; `m_shootCount--`. If `m_shootCount <= 0 || !IsLiving`: `StopAttacking()` (raises **`EndAttacking`**, which completes `WaitLivingAttackingAction`); `AddDelay(...)`; `AddDander(20)`; `AddPetMP(10)`; `m_prop = 0`; `FireDrop` rewards (ThreadSafeRandom); raise **`PlayerCompleteShoot`**. Always raise **`AfterPlayerShooted`** (`m_useitemCount = 9999`, then the event).
6. **Idle.** The queue drains (FightAchievement and other finish-delays included). Once `m_waitTimer < tick` on an empty-snapshot Update → `CheckState(0)` → next Update `CheckPVPGameStateAction` → `GameOver()` or `NextTurn()`.

Flight and explosion internals: see 2.3 and 2.5. Damage formula: see 2.6.

Other inputs and their handlers are in 3.6.

---

## 2. Physics

### 2.1 Numeric types (exact)

| Quantity | Type | Where |
|---|---|---|
| Positions `m_x, m_y` | `int` | `Physics.cs:21-23` |
| Bomb integrator state `EulerVector.x0` (pos), `x1` (vel), `x2` (acc) | `float` | `Phy/Maths/EulerVector.cs` |
| Bomb mass/gravity/wind/air factors, `m_arf, m_gf, m_wf` | `float` (from `int` BallInfo/MapInfo fields) | `BombObject.cs:10-26, 165-173` |
| `Map.wind` | `float` | `Map.cs:25-35`; `gravity => (float)MapInfo.Weight`, `airResistance => (float)MapInfo.DragIndex` (both `int` in DB) |
| `SimpleBomb.m_lifeTime` | `float`, `+= 0.04f` per step | `SimpleBomb.cs:559` |
| `BombAction.Time` | `float`; `TimeInt = (int)Math.Round(Time * 1000f)` | `Phy/Actions/BombAction.cs` |
| Stats `BaseDamage, BaseGuard, Defence, Attack, Agility, Lucky` | `double` | `Living.cs` fields |
| `CurrentDamagePlus`, `CurrentShootMinus` | `float` (multiplied in float by props/skills: `*= 0.6f`, `*= 0.5f`, `*= (float)ball.Power`, `+= Property2/100f`) | `Living.cs`, `Spells/FightingSpell/*`, `Cmd/StuntCommand.cs` |
| Blood, delay, dander, energy | `int` | |
| `BallInfo.Power`, `SpinVA` | `double`; other BallInfo fields are `int` | `SqlDataProvider/Data/BallInfo.cs` |

### 2.2 Map data (`MapMgr.cs`, `Phy/Maps/Map.cs`, `Phy/Maps/Tile.cs`)

Loading (`MapMgr.LoadMap`, L202-283), from DB `SP_Maps_All` (`MapInfo`) plus files relative to the process cwd:
- Spawn points: `MapInfo.PosX` / `PosX1` strings `"x,y|x,y|..."` (empty entries skipped) → `MapPoint.PosX` / `PosX1` (`List<Point>`). A map without `PosX` is skipped entirely.
- `map/<id>/fore.map` → `Tile(path, digable: true)` = layer1 (diggable ground). `map/<id>/dead.map` → `Tile(path, digable: false)` = layer2 (indestructible). Either may be absent, but not both. In the repo they are under `GameData/map/<id>/` (217 `fore.map` files).
- `_serverMap`: from `MapBussiness.GetAllServerMap()`, `OpenMap` comma list per ServerID (used by `GetMapIndex`).
- Each game gets `MapMgr.CloneMap(id)` = `new Map(info, layer1.Clone(), layer2.Clone())` (byte arrays copied, `wind = 0f`, empty physics set, new `random_0`).

**Tile / bomb-shape binary format** (`Tile(string file, bool)`, `Tile.cs:66-81`). Little-endian:
```
int32 width
int32 height
byte  data[(width/8 + 1) * height]     // row stride _bw = width/8 + 1 (integer division; always >= 1 padding bit)
pixel (x,y) solid  <=>  data[y*_bw + x/8] & (0x80 >> (x % 8)) != 0       // MSB = leftmost
```
Example: `GameData/map/1069/fore.map` header `dc08 0000 4605 0000` = 2268 × 1350; 284 × 1350 + 8 = 383408 bytes. Bomb crater shapes use the same format: `bomb/<ballId>.bomb` (`BallMgr.cs:115-136`, only for balls with `HasTunnel`; 2060 files in `GameData/bomb`). A missing file gives a null shape, and digging is then a no-op.

`Map` queries:
- `IsEmpty(x,y)` = layer1 empty (or absent) **and** layer2 empty (or absent). `Tile.IsEmpty` returns true outside `[0,w)×[0,h)` (`Tile.cs:266-278`).
- `IsRectangleEmpty(rect)`: for each layer `IsRectangleEmptyQuick`, which does `rect.Intersect(tile._rect)` and then tests only the **4 corners** `(Left,Top), (Right,Top), (Left,Bottom), (Right,Bottom)`, with `Right = X+Width` and `Bottom = Y+Height` (one past the edge). If the intersection is empty, `Rectangle.Intersect` yields `Rectangle.Empty` and the corners all become `(0,0)` (`Tile.cs:299-304`).
- `IsOutMap(x,y)` = `x < 0 || x > Width || y > Height` (**y < 0 is in-map**; x == Width is in-map) (`Map.cs:280-287`).
- `FindYLineNotEmptyPointDown(x, y, h)` (L104-125): clamp `x` to `[0, W-1]`, `y` to `>= 0`; if `y+h >= H` then `h = H-y-1`; scan `num = 0..h-1`: stop at the first `y` where `!IsEmpty(x-1,y) || !IsEmpty(x+1,y)` (**the column x itself is not tested**); else `Point.Empty`. The 2-arg overload uses `h = Bound.Height`. Callers test `Point.Empty`/`IsEmpty` = `(0,0)`, so a genuine hit at (0,0) is indistinguishable from no hit.
- `FindNextWalkPoint(Down)` (L148-220): `x2 = x + dir*stepX` (reject outside `[0,W]`), then `FindYLineNotEmptyPointDown(x2, y-stepY-1, W or H)`, reject if `|p.Y - y| > stepY`.
- Physics registry: `HashSet<Physics> hashSet_0` (`AddPhysical` calls `SetMap(this)` then adds; `RemovePhysical` calls `SetMap(null)` then removes). **Enumeration order = .NET HashSet slot order (insertion, with LIFO reuse of removed slots)**; see 4.3. Every spatial query iterates it: `FindPhysicalObjects`, `FindHitByHitPiont`, `FindPlayers(...)`, `FindLivings`, `FindNearestEnemy`, `GetAllPhysicalSafe`, ...
- `Rectangle` semantics are System.Drawing's: `Intersect` → `x1 = max(X), x2 = min(Right), y1, y2`; if `x2 >= x1 && y2 >= y1` then `(x1, y1, x2-x1, y2-y1)` else `Empty` (zero-size results allowed). `IntersectsWith(r) = r.X < X+W && X < r.X+r.W && r.Y < Y+H && Y < r.Y+r.H` (a zero-size rect *can* intersect if its point is strictly inside). `Offset` adds.

### 2.3 Bomb flight (`BombObject.cs`, `SimpleBomb.cs:551-597`, `EulerVector.cs`)

Setup:
- `BombObject(id, mass=Mass, gravityFactor=Weight, windFactor=Wind, airResitFactor=DragIndex)`; rect `(-3,-3,6,6)`.
- `SetXY` also sets `vx.x0 = x, vy.x0 = y`; `setSpeedXY` sets `x1`.
- `SetMap` → `UpdateAGW()`: `m_arf = map.airResistance * airResitFactor`, `m_gf = map.gravity * gravityFactor * mass` (left to right, float), `m_wf = map.wind * windFactor`. **The wind is read when the bomb is added to the map.**

Loop (`StartMoving`):
```
base.StartMoving()                 // m_isMoving = (m_map != null)
m_actions = []; m_petActions = []
while (m_isMoving && m_isLiving):
    m_lifeTime += 0.04f
    // CompleteNextMovePoint(0.04f): ComputeOneEulerStep on x with (m, m_arf, m_wf), on y with (m, m_arf, m_gf):
    //    x2 = (f - af*x1) / m;  x1 += x2*dt;  x0 += x1*dt        (all float, semi-implicit Euler)
    p = ((int)vx.x0, (int)vy.x0)                                   // truncation toward zero
    MoveTo(p.X, p.Y)
    if m_isLiving:
        if Math.Round((double)(m_lifeTime*100f)) % 40.0 == 0.0 && p.Y > 0: game.AddTempPoint(p)   // box spawn candidates, every 0.4 s
        if m_controled && vY > 0f:                                 // "shoot straight" homing (ShootStraightSpell)
            target = map.FindNearestEnemy(m_x, m_y, 150.0, owner)  // Physics.Distance (point), HashSet order, strict <
            if target: v = (target.X-m_x, target.Y-m_y) (boss: dmg-rect based); v = v.Normalize(1000)  // int Point
                       setSpeedXY(v); UpdateForceFactor(0,0,0); m_controled = false; action CHANGE_SPEED
    if m_bombed: m_bombed = false; BombImp()
```
`MoveTo(px, py)` (`BombObject.cs:93-144`), a swept collision along the segment:
```
if (px,py) == (m_x,m_y): return
dx = px-m_x; dy = py-m_y
major axis = x if |dx| > |dy| else y; n = |major|; s = major/n (±1)
for i = 1; i <= n; i += 3:                           // samples every 3 px; the endpoint itself is NOT tested unless hit by the stride
    pt = on-line point: by X: (m_x + i*s, (x-x1)*(y2-y1)/(x2-x1) + y1)   // int maths, C# truncating division
                        by Y: ((y-y1)*(x2-x1)/(y2-y1) + x1, m_y + i*s)
    rect = (-3,-3,6,6) offset by pt
    hits = map.FindPhysicalObjects(rect, this)     // IsLiving && != this; Bound or Bound1 (offset) IntersectsWith rect
    if hits: SetXY(pt); CollideObjects(hits)
    elif !map.IsRectangleEmpty(rect): SetXY(pt); CollideGround()
    elif map.IsOutMap(pt): SetXY(pt); FlyoutMap()
    if !m_isLiving || !m_isMoving: return
SetXY(px, py)
```
Note: `x1, y1` in the line formula are the position at the **start** of this MoveTo (the `m_x/m_y` fields are only updated on a collision; the loop reads the fields, and those are unchanged on the non-collision path).

`SimpleBomb` overrides:
- `CollideObjects(list)`: for every hit physics, `phy.CollidedByObject(this)`, then action `PICK(phy.Id)`. The order is HashSet order.
  - `Living.CollidedByObject` → `bomb.Bomb()`. `Player` additionally raises `CollidByObject`.
  - `PhysicalObj` → `Bomb()` unless `CanPenetrate`.
  - **`Box` → `owner.PickBox(box)`, no bomb (it passes through)**. `Player.PickBox` (`Player.cs:2099-2103`, `Living.cs:1524-1545`): ghost boxes add psychic; item boxes die, send 91/49, `OpenBox`.
- `CollideGround()` → `StopMoving(); Bomb()`.
- `FlyoutMap()` → action `FLY_OUT`, `StopMoving()`, `Die()` (no explosion).
- `Bomb()`: `StopMoving(); m_isLiving = false; m_bombed = true`.

### 2.4 Living movement and falling (server side)

- Players move client-side. cmd 9 `MoveStartCommand` (`Cmd/MoveStartCommand.cs`): if attacking, read `recording, type, x, y, dir, isLiving, turn`. The turn check is an empty `if`. Echo 91/9 move. If `type <= 1`: **`player.SetXY(x, y)` (trusted)**, then `player.StartMoving()` (snap to ground or die). If `player.Y - y > 1 || IsLiving != isLiving`, send a correction move (type 3).
- `Player.SetXY` (`Player.cs:2383-2415`): when living and `!LimitEnergy`, it assigns and raises `PlayerBeginMoving` if x changed. The energy deduction `m_energy -= Math.Abs(m_x - x)` happens **after** assignment, so it is always 0 (bug: no server-side energy check). Box pickup by contact only happens for dead or `LimitEnergy` players.
- `Player.StartMoving()` (L2681-2705): `p = FindYLineNotEmptyPointDown(m_x, m_y)`. If empty: `m_y = Ground.Height`, `m_syncAtTime = false`, `Die()`; else snap `(m_x, m_y) = p`. **Instant, no falling action.**
- `Player.StartMoving(delay, speed)` (L2707-2728, used after explosions with `(int)((lifeTime+1f)*1000f), 12`): the same snap, then `Living.StartMoving(delay, speed)` (if `IsEmpty(X,Y)` → `FallFrom` → maybe `LivingFallingAction`; then `Physics.StartMoving`), then `Die()` if there was no ground.
- `Player.Die()` (L671-678): `m_y -= 70` then `Living.Die()`.

### 2.5 Explosion: `SimpleBomb.BombImp()` (`SimpleBomb.cs:89-416`)

1. `around = map.FindHitByHitPiont((X,Y), m_radius)`: every living `Living` with `BoundDistance(p) < radius`, in HashSet order. `BoundDistance` (`Living.cs:778-795`) samples the **perimeter** of `Bound` offset by (X,Y) every 10 px (top/bottom edges for `i = X..=X+W step 10`, left/right edges for `j = Y..=Y+H step 10`), with int-squared `Math.Sqrt`, and takes the min. It is not a true point-rectangle distance (the inside is not 0). Player `Bound = (-15,-20,30,30)` (`Player.cs:417`).
2. For each in `around`: Player → raise `BeforeBomb`. If `IsNoHole || NoHoleTurn` → `NoHoleTurn = true` and, if not a special ball, `digMap = false`. `SyncAtTime = false`. `owner.SyncAtTime = false`. (With `SyncAtTime == false` the HP/dander/frost setters send no packets: the information travels in BombActions instead.)
3. `if (digMap) map.Dig(m_x, m_y, m_shape, null)`. Action `BOMB(x, y, digMap?1:0)`.
4. `switch (m_type)`. `BallMgr.GetBallType` (`BallMgr.cs:45-72`): 1/56/99 FORZEN, 3 FLY, 5/59/64/97/98/120/10009 CURE, 110/117 WORLDCUP, 128/129 CATCHINSECT, else Normal. WORLDCUP and CATCHINSECT fall into the default branch.
   - **FORZEN** (players): `new IceFronzeEffect(2).Start(t)` → action `FORZEN(t.Id)` (if the effect already exists, its count is reset to 2 and Start returns true). No damage.
   - **FLY** (teleport): if `m_y > 10 && m_lifeTime > 0.04f`: if `!IsEmpty(x,y)`, step back by `PointF(-vX,-vY).Normalize(5f)` (float/double mix, `(int)` truncation); `owner.SetXY`; `owner.StartMoving()` (snap/die); actions `TRANSLATE`, `START_MOVE`; raise `PlayerAnyShellThrow`.
   - **CURE**: `factor = map.FindPlayers(p, radius) ? 0.4 : 1.0` (true iff **>= 2** living players have `BoundDistance < radius`). For ball 10009 (pet): `AddBloodPercent*MaxBlood/100 * max(1, (int)Math.Round(lifeTime))`; same team heals, enemies are damaged via `AddBlood(-v,1)`. Otherwise: `(int)(SecondWeapon.Property7 * Math.Pow(1.1, StrengthenLevel) * factor) + ConsortionAddBloodGunCount + IncreaseAngelicPoint`, which heals **every Player in range, enemies included**. Actions `CURE`. Raises `PlayerShootCure` (if not 10009), and `PlayerAnyShellThrow` **once per target** (inside the loop).
   - **default** (damage), for each `p2` in `around`:
     - skip if `owner.IsFriendly(p2)` (players: false), or (owner Player and `p2.Config.IsHelper`), or (non-Player and `!CanTakeDamage`);
     - enqueue `LivingBeforeShootedAction(owner, p2, (int)((lifeTime+0.5f)*700f))`;
     - `p2.OnMakeDamage(p2)` raises `p2.BeginAttacked(p2)`;
     - `damage = this.MakeDamage(p2)` (2.6; returns 0 if `p2.Distance(bomb) >= radius`, where `Distance` is to the damage rect, which for Players is `(0,0,0,0)`, so it is the point distance to (X,Y));
     - if `damage != 0`:
       - `critical = owner.MakeCriticalDamage(p2, damage)` (**stream A draw**);
       - `owner.OnTakedDamage(owner, ref damage, ref critical)` raises the owner's `TakePlayerDamage` (outgoing-damage modifiers);
       - `if (p2.TakeDamage(owner, ref damage, ref critical, "Fire"))` → action `KILL_PLAYER(id, dmg+crit, crit==0?1:2, blood)`, else `UNFORZEN(id)` (a frozen target takes no damage but loses frost, see below);
       - for a Player target: dander adjusted by the owner's `ConsortionReduceDander`, action `DANDER`;
     - `damage == 0` → nothing for players (no crit draw);
     - if still living: `p2.StartMoving((int)((lifeTime+1f)*1000f), 12)` → action `START_MOVE(id, X, Y, alive)`;
     - `p2.SendAfterShootedAction((int)(((double)lifeTime + 1.0) * 1000.0))` (double maths here).
   - Then the pet attack: `aroundPet = FindHitByHitPiont(p, 80)`. Only if owner is a Player with `ShootCount == 1` and `PetBaseAtt != 0`. Empty → `NULLSHOOT`. For each target ≠ owner (shielded or keep-life at 1 HP → `NULLSHOOT`): `MakePetDamage` (2.6, no distance falloff) `* PetBaseAtt / 100` (int), `MakeCriticalDamage` (**stream A draw**), owner `TakePetDamage` event, `OnMakeDamageEvent`, `PetTakeDamage` (no `TakeDamage` events, kill if <= 0 unless KeepLife or same team) → action `PET`.
5. `Die()` (bomb). `finally`: restore `SyncAtTime = true` for the owner and all of `around`.

### 2.6 Damage formulas (exact operation order)

`SimpleBomb.MakeDamage(target)` (`SimpleBomb.cs:479-549`), with all values double unless noted:
```
if ((!CanTakeDamage || HaveShield) && target is NPC/Boss) return 0
bd = owner.BaseDamage; bg = target.BaseGuard; df = target.Defence; at = owner.Attack
if target.AddArmor && target.DeputyWeapon != null: a = (int)getHertAddition(DeputyWeapon); bg += a; df += a
if owner.IgnoreArmor || target.Config.CancelGuard: bg = 0; df = 0
dp = owner.CurrentDamagePlus (float); sm = owner.CurrentShootMinus (float)
DR1 = 0.95 * (bg - 3*Grade) / (500.0 + bg - 3*Grade)            // 3*owner.Grade is int, then converted to double
DR2 = (df - owner.Lucky >= 0) ? 0.95*(df - Lucky)/(600.0 + df - Lucky) : 0.0
DR3 = (double)owner.FightBuffers.WorldBossAddDamage * (1.0 - (bg/200.0 + df*0.003))
dmg = (DR3 + bd*(1.0 + at*0.001)*(1.0 - (DR1 + DR2 - DR1*DR2))) * (double)dp * (double)sm
dist = target.Distance(new Point(X,Y))                              // see 2.5
if dist < radius:
    dmg *= 1.0 - dist / radius / 4.0
    (fight-achievement bookkeeping: lastShots dict, AddedValueEffect++, FightAchievementAction enqueues)
    return dmg < 0 ? 1 : (int)dmg
return 0
```
`getHertAddition(item) = Math.Round(P7 * Math.Pow(1.1, StrengthenLevel) - P7) + P7` (banker's rounding; `Living.cs:998-1007`).

`MakePetDamage` (`SimpleBomb.cs:439-467`) is the same, except: `DR2 = (df - Lucky >= 0) ? ... : 0.357 + df*1E-05`, there is no `CancelGuard`, there is no distance term, and a non-player helper returns 0.

`Living.MakeCriticalDamage(target, base)` (`Living.cs:722-737`):
```
if Lucky*45.0/(800.0 + Lucky) + (double)PetEffects.CritRate >= (double)game.Random.Next(100):
    red = target.ReduceCritFisrtGem + target.ReduceCritSecondGem + target.PetEffects.ReduceCritValue
    c = (int)((0.5 + Lucky*0.00015) * (double)base); c = c*(100 - red)/100 (int); c += FightBuffers.ConsortionAddCritical (if > 0)
    return c
return 0
```
Note the `>=`: with `Next(100) == 0` it always crits when the chance is >= 0.

`Player.TakeDamage` → `Living.TakeDamage` (`Player.cs:2736-2759`, `Living.cs:2117-2188`):
```
Player: if (source == this || source.Team == Team) && dmg+crit >= blood: dmg = blood-1; crit = 0      // friendly fire cannot kill
Living:
  result = false
  if !IsFrost && blood > 0:
     if (source != this || source.Team == Team): raise BeforeTakeDamage(this, source, ref dmg, ref crit); raise BeginAttacked(this)   // condition is always true
     total = max(dmg+crit, 0)
     if this is Player && total != 0: total -= total * PlayerCharacter.ReduceDamePlus / 100           // int
     blood -= total
     if crit > 0 && both players && this != source: enqueue FightAchievementAction(CharacterExplosion, 1200)
     if SyncAtTime: 91/11 HEALTH(type 1, blood, total)        // suppressed inside BombImp
     raise AfterKilledByLiving(this, source, dmg, crit)
     if blood <= 0 && Config.KeepLife: blood = 1
     if blood <= 0 (and not FightFootballTime): [crit kill achievement]; enqueue LivingDieByBombAction(this,0); Die(); OnDie()
     source.OnAfterKillingLiving(this, dmg, crit)       // stats; CurrentTurnTotalDamage = dmg+crit; game.TotalHurt; raise source.AfterKillingLiving; Player: IGamePlayer.OnKillingLiving, CalculatePlayerOffer
     result = true
  EffectList.StopEffect(IceFronzeEffect); StopEffect(HideEffect); StopEffect(NoHoleEffect)    // even when frozen (frozen → unfreeze, no damage)
Player (after): if IsLiving: AddDander((dmg*2/5 + 5)/2)      // int; uses dmg after ref changes, excludes crit
                Save_Life pay buff: gated by !IsSpecialPVE() → never in Match/Freedom
```
`Living.Die()` (`Living.cs:897-919`): if `blood > 0` set 0 and send HEALTH(6); if living: `StopAttacking` (raises `EndAttacking`), `Physics.Die` (`m_isLiving = false`), raise `Died`, `OnDie()`, `CheckState(0)`.

### 2.7 Terrain digging (`Tile.Dig/Remove`, `Tile.cs:85-264`)

- `Map.Dig(cx, cy, shape, null)` calls `Dig` on both layers, but layer2 is `digable == false` → no-op. `border` is always null, so `Add` (an empty stub) is never reached.
- `Tile.Dig`: `x1 = cx - shape.Width/2`, `y1 = cy - shape.Height/2` (C# int division, truncating), then `Remove(x1, y1, shape)` clears every map bit that is set in the shape.
- `Remove` has two code paths (port both **verbatim**, including their quirks):
  - `rect = shape.Bound.Offset(x,y).Intersect(map._rect)`; skip if `Width == 0 || Height == 0`; `rect.Offset(-x,-y)`; `cx = rect.X/8`, `cx2 = (rect.X+x)/8`, `cy = rect.Y`, `cw = rect.Width/8 + 1`, `ch = rect.Height`.
  - **`rect.X == 0`** (shape not clipped on the left): if `cw + cx2 < _bw` then `cw++` and clamp to `shape._bw`. `b = (rect.X+x) % 8`. For each row j, with `l_bits = 0` at the row start, and for `i < cw`: `src = shape[(j+cy)*sbw + i + cx]`; `r = src >> b`; `t = data[(j+y+cy)*_bw + i + cx2]`; `t &= ~(t & r)`; if `l != 0` then `t &= ~(t & l)`; store `(byte)t`; `l = src << (8 - b)` (int, not masked to 8 bits; the higher bits are harmless because `t` is a byte).
  - **else** (clipped on the left): `b = rect.X % 8`. Per byte: `l = src << b`; `r = (i < cw-1) ? shape[off+1] >> (8-b) : 0`; `t &= ~(t & l)`; if `r != 0` then `t &= ~(t & r)`.
  - **Row-wrap quirk**: `i + cx2` can reach `_bw`, which writes into the first byte of the **next row**. On the last row that index is past the end of the array, which throws `IndexOutOfRangeException`. The throw propagates out of `BombImp`→`StartMoving`→`ShootImp`→`Shoot`→`FireCommand` and is swallowed by `ProcessPacketAction`, so the shot packet is never sent and the turn continues with partial state. Rust must reproduce this (or detect and report it in replay).

### 2.8 Floating-point and integer subtleties the port must reproduce

1. **float vs double are mixed deliberately.** Bomb integration, `m_lifeTime`, wind and `CurrentDamagePlus`/`ShootMinus` are float32. Stats and damage are double. Rust: use `f32`/`f64` exactly where C# does. Each C# promotion point (float→double) is an `as f64` at that exact spot, e.g. `(double)dp * (double)sm` at the end of the damage formula, and `Math.Round(m_lifeTime * 100f)` = `round_ties_even((lt * 100f32) as f64)`.
2. **No FMA, no extended precision.** RyuJIT x64/arm64 emits scalar SSE/NEON ops and does not contract `a*b+c`. Rust must not use `mul_add` or fast-math. The Euler step order is `x2 = (f - af*x1)/m; x1 += x2*dt; x0 += x1*dt`.
3. **`Math.Round` = banker's rounding** (`MidpointRounding.ToEven`) on double: `BombAction.TimeInt`, `getHertAddition`, `Math.Round(m_lifeTime)` (ball 10009), `Math.Round((lt+1f)*1000f)`. Rust: `f64::round_ties_even`. Not `round()`.
4. **`(int)` casts truncate toward zero.** For NaN/out-of-range, .NET 8 on x64 gives `int.MinValue`, while ARM64 and Rust `as` saturate (NaN → 0). This only matters on degenerate input (e.g. a `0/0` in `Normalize` of a zero vector: `Point.Normalize` with length 0 gives NaN → `int.MinValue` on x64).
5. **Wind display vs internal wind.** Internally `(int)(Wind * 10f)` (float multiply; `GetNextWind`, `SendGameUpdateWind`). Packets 91/6 and 91/2 use `(int)((double)Wind * 10.0)`. For example wind `0.7f` (= 0.69999998807…) gives 7 internally but **6** in the TURN/FIRE packets.
6. **Integer division and modulo** are C#-truncating (same as Rust `/` and `%` on i32). Examples: `bombCount/3`, `(x-x1)*(y2-y1)/(x2-x1)`, `Width/2`, `dmg*2/5`, `c*(100-red)/100`. **Shift counts** are masked to 5 bits: `CanAddEffect(0)` computes `1 << -1` = `1 << 31`. Use `wrapping_shl`.
7. **Transcendentals**: `Math.Cos/Sin` (shot velocity decomposition; truncated to int, so a 1-ulp difference can flip a value), `Math.Pow(1.1, n)`, `Math.Atan` (bots), `Math.Sqrt` (correctly rounded, so it is safe). .NET calls the platform C runtime (glibc on Linux). To be bit-exact, link Rust against the **same libm** (glibc `cos`/`sin`/`pow`) and run the verification on the same OS. A pure-Rust `libm` crate is not guaranteed to match.
8. **`Math.Sqrt(int)`**: the operands are int products (`(i - p.X)*(i - p.X) + ...`), computed in int32 (wrapping on overflow; unreachable for map-sized values), then converted to double.
9. **`Point.Normalize(len)`** (`Phy/Maths/PointHelper.cs:32-36`): `(int)((double)(X*len)/Length())`. The int multiply happens first. Several call sites **discard the return value** (`GhostMoveAction`, `PlayerSpeedMultAction`, `Player.StartGhostMoving`), so the vector stays unnormalized.
10. **`Rectangle`/`Point.Empty`** semantics as in 2.2. `Point.Empty == (0,0)`.

---

## 3. Object model

### 3.1 Inheritance

```
Physics (Phy/Object/Physics.cs)                 id, x, y (int), m_isLiving, m_isMoving, m_map, m_rect (default -5,-5,10,10), m_rectBomb (0,0,0,0)
├── BombObject → SimpleBomb                      projectile (2.3)
├── PhysicalObj (PhysicalObj.cs)                 name/model/action/scale/rotation/type, ActionMapping, CanPenetrate, m_game
│   ├── Box            rect (-15,-15,30,30); Type 1 = item box, 2/3 = ghost (psychic) box; CollidedByObject → owner.PickBox
│   ├── Ball           PVE "six ball"
│   ├── Layer / LayerTop / TransmissionGate    PVE scenery
├── Board                                        PVE
└── Living (Living.cs)
    ├── SimpleNpc                                PVE
    └── TurnedLiving (TurnedLiving.cs)           delay, dander, psychic, petMP
        ├── Player (Player.cs)                   the only Living in PVP
        └── SimpleBoss → SimpleWingBoss          PVE
```
Delegates (`Phy/Object/*.cs`, `GameEventHandle.cs`):
- `LivingEventHandle(Living)`
- `LivingTakedDamageEventHandle(Living living, Living source, ref int damageAmount, ref int criticalAmount)`
- `PlayerEventHandle(Player)`
- `PlayerSecondWeaponEventHandle(Player, int)`
- `PlayerMissionEventHandle(GSPacketIn)`
- `TurnedLivingEventHandle(TurnedLiving)` (unused)
- `LivingCallBack()`, `LivingCallBackHandle(Living)`
- `GameEventHandle(AbstractGame)`
- `Living.KillLivingEventHanlde(Living living, Living target, int damage, int critical)`
- `Living.LivingMakeDamageEventHandle(Living, Living)`
- `BaseGame.GameNpcDieEventHandle(int)`
- `BaseGame.GameOverLogEventHandle(...)` (13 args)

C# event semantics to reproduce: handlers run in subscription order. Invocation iterates a **snapshot** of the delegate list taken at raise time, so handlers added or removed during the raise do not affect the current raise. `-=` removes the **last** matching (target, method) entry.

### 3.2 Key state

**Living** (`Living.cs:20-160` fields, ctor L622-665). Defaults: `BaseDamage = BaseGuard = Defence = Attack = Agility = Lucky = 10.0`, `Grade = 1`, `MaxBeatDis = 100`, `m_syncAtTime = true`, `m_doAction = -1`.
- identity: `Id` (= physical id), `m_team`, `m_name`, `m_modelId`, `m_type`, `m_game`
- combat: `m_blood`, `m_maxBlood`, `BaseDamage`, `BaseGuard`, `Defence`, `Attack`, `Agility`, `Lucky`, `Grade`, `CurrentDamagePlus`/`CurrentShootMinus` (float), `IgnoreArmor`, `AddArmor`, `ControlBall`, `ReduceCritFisrtGem/SecondGem`, `AttackGemLimit`/`DefendGemLimit` (gem proc cooldowns), `FightBuffers` (`FightBufferInfo`: consortia/world-boss buffs), `PetEffects` (`PetEffectInfo`: pet modifiers, `CritRate`, `PetBaseAtt`, `Delay`, `CurrentUseSkill`, …)
- flags with packet-sending setters (when `m_syncAtTime`): `IsFrost` (91/33), `IsHide` (91/35), `IsNoHole` (91/82), `Direction` (also flips the rects, `ReSetRectWithDir`), `State`, `SetSeal2`
- per-turn: `NoHoleTurn`, `CurrentIsHitTarget`, `AddedValueEffect`, `Prop1`, `Prop2`, `totalShotTurn`, `lastShots` (dict), `EffectTrigger`, `PetEffectTrigger`
- totals: `TotalHurt`, `TotalKill`, `TotalShootCount`, `TotalHitTargetCount`, `TotalCure`, `TotalDameLiving`, `TurnNum`
- shapes: `m_rect` (Bound), `m_rectBomb` (Bound1), `m_demageRect` (0,0,0,0 unless set; for players it stays 0, so `Distance` is the point distance), `FireX/FireY`
- containers: `EffectList` (immunity from ctor; 0 for players), `PetEffectList`, `CardEffectList`, `Config` (`LivingConfig`)
- `rand` (never used)

**TurnedLiving**: `m_delay` (`Delay`), `DefaultDelay`, `m_dander` (cap 200 via `SetDander`, which sends 91/14 if synced), `m_psychic` (ctor 999; `Player.Reset` sets 0), `PetMP` (ctor 10) / `PetMaxMP` (100).

**Player** (`Player.cs:22-160`, ctor L414-509, `Reset` L2208-2336):
- links: `m_player` (`IGamePlayer`, i.e. `ProxyPlayer` in Fighting), `m_weapon`, `m_DeputyWeapon`, `m_Healstone`, `m_pet`
- ball ids: `m_mainBallId`, `m_spBallId`, `m_AddWoundBallId`, `m_MultiBallId`, from `BallConfigMgr.FindBall(weapon TemplateID)` (gold weapon if `IsValidGoldItem()` at ctor / `isGold` in `SetCurrentWeapon`); `m_currentBall`. **`ItemInfo.isGold` is itself `IsValidGoldItem()` (`SqlDataProvider/Data/ItemInfo.cs:731`, which reads `DateTime.Now`)**, and it is evaluated again in every `PrepareNewTurn → SetCurrentWeapon` (`Player.cs:2368`) and in the post-shot delay (`Player.cs:2496`). The `Reset` path (L2240) ignores gold entirely. So a gold upgrade that expires mid-battle changes the ball ids and delays: freeze "now" in replay.
- turn: `m_shootCount`, `m_ballCount`, `m_energy`, `m_flyCoolDown` (ctor 2), `m_useitemCount` (>= 999 locks pet skills; set to 9999 by shooting), `m_prop`/`Prop`, `m_isBombOrIgnoreArmor`, `ItemFightBag`, `propsBloqueados`, `CanFly`, `LimitEnergy`, `m_isActive` (false after leaving), `m_loadingProcess`, `TargetPoint` (ghost), `MOVE_SPEED`, `speedMultiplier`
- rewards: `CanTakeOut`, `FinishTakeCard`, `GainGP`, `GainOffer`, `KilledPunishmentOffer`
- `_petSkillCd` (`Dictionary<int, PetSkillInfo>`, **shared PetSkillInfo objects from PetMgr are mutated** via `.Turn`!), `petFightPropertyInfo`, `m_bufferPoint` (Agility pay buff)
- `Reset()` is called **twice** (PVPGame ctor and StartGame). Each call does: `EffectList.StopAllEffect()`, `CardEffectList.StopAllEffect()` (pet effects are **not** stopped), dander 0, PetMP 10, psychic 0, `InitFightBuffer`, `InitCardBuffer` (card set effects), recompute stats from `PlayerCharacter` and buffs (order L2245-2300), `m_currentBall = main`, zero totals, `InitBuffer(EquipEffect)` (re-creates every gem effect, which re-seeds stream B each time), `ResetSkillCd`, raise `PlayerBeforeReset` (mid-way, L2253) and `PlayerAfterReset` (L2331), then `TurnedLiving.Reset` (→ `Living.Reset`: blood = max, flags cleared, totals 0; then `m_delay = GetTurnDelay()`).

### 3.3 Events: complete list

**AbstractGame / BaseGame**

| Event | Signature | Raised at | Order relative to other logic | Subscribers in PVP |
|---|---|---|---|---|
| `GameStarted` | `GameEventHandle` | `AbstractGame.cs:134-140` via `PVPGame.StartGame` end (L865) | after the start packet, `VaneLoading` and `WaitTime` | `WaitPlayerLoadingAction` |
| `GameStopped` | `GameEventHandle` | `AbstractGame.Stop` via `PVPGame.Stop` end (L899) | after `m_players.Clear()` | `ProxyRoom.method_1` (`Fighting.Server/Rooms/ProxyRoom.cs:192`) |
| `BeginNewTurn` | `GameEventHandle` | `PVPGame.NextTurn` last line (L660) | after everything in 1.4 | none |
| `GameOverred` | `GameEventHandle` | `PVPGame.GameOver` last line (L561) | after `WaitTime(20000)` | none |
| `GameOverLog` | `GameOverLogEventHandle` | `PVPGame.cs:559` | before `WaitTime` | none |
| `GameNpcDie` | `GameNpcDieEventHandle` | never raised | | |

**Living** (declared at `Living.cs:565-597, 2273-2291`). In the "Raised at" column, "via X" means the raise is wrapped in X.

| Event | Signature | Raised at | Typical subscribers |
|---|---|---|---|
| `BeginNextTurn` | LivingEventHandle | `Living.PrepareNewTurn` (L1585), the last step of each physics object's PrepareNewTurn, in HashSet order, before the next living is chosen | 66 effects (turn counters) |
| `BeginSelfTurn` | LivingEventHandle | `Living.PrepareSelfTurn` (L1592), after the gem-limit decrements and after `MinusDelays`/frost delay, before `StartAttacking` | 164 (`IceFronze`, `ContinueReduceBlood`, pet CEs) |
| `BeginAttacking` | LivingEventHandle | `StartAttacking` (L1964), after `m_isAttacking = true` and, for Player, after `AddDelay(GetTurnDelay())` | 3 |
| `EndAttacking` | LivingEventHandle | `StopAttacking` (L2011), after `m_isAttacking = false` | `WaitLivingAttackingAction` |
| `BeginAttacked` | LivingEventHandle | `StartAttacked` (L1952) from `TakeDamage` (after `BeforeTakeDamage`), from `Beat`; and `OnMakeDamage(Living)` (L2212-2218) from `SimpleBomb.cs:268` **before** `MakeDamage` | 4 |
| `BeforeTakeDamage` | LivingTakedDamageEventHandle (living=target, source) | `OnBeforeTakedDamage` from `TakeDamage` (L2128) before HP is reduced; also `Beat` / `PlayerBeat` (L749, 1554), `BeforeTakedDamage` (L2017) | 31 (defence gems, reflect, avoid) |
| `TakePlayerDamage` | LivingTakedDamageEventHandle | `OnTakedDamage` (L1402) on the **attacker** (`SimpleBomb.cs:273`, `owner.OnTakedDamage(owner, …)`), after the crit roll, before `target.TakeDamage` | 8 (outgoing damage modifiers) |
| `TakePetDamage` | LivingTakedDamageEventHandle | `OnTakedPetDamage` on the attacker before pet damage (`SimpleBomb.cs:379`) | pets |
| `OnMakeDamageEvent` | LivingTakedDamageEventHandle (**invoked as (target, source)**) | `OnMakeDamage(source, target, ref, ref)` (L2220-2224), pet path only (`SimpleBomb.cs:381`) | |
| `AfterKilledByLiving` | KillLivingEventHanlde (this=target, source) | `OnAfterTakedDamage` (L1314) inside `TakeDamage`/`ShareDamage`, after HP is reduced and the HEALTH packet is sent, **before the death check** | 26 |
| `AfterKillingLiving` | KillLivingEventHanlde (this=attacker, target) | `OnAfterKillingLiving` (L1283-1299) at the end of `TakeDamage`, after death processing | 25 |
| `Died` | LivingEventHandle | `OnDied` (L1354) in `Die()`, after `m_isLiving = false`, before `OnDie()` and `CheckState(0)` | 1 |
| `BeginUseProp` | LivingEventHandle | `Player.UseItem(item, place)` end (`Player.cs:2811`) | 2 |
| `PropUseItem` | LivingEventHandle | `OnPropUseItem` from `PropUseCommand.cs:67, 88` | |
| `BeforeMakeDamage`, `AfterMakeDamage` | LivingMakeDamageEventHandle | never raised | |

**Player** (`Player.cs:140, 378-412, 2027`):

| Event | Raised at (file:line), order |
|---|---|
| `PlayerShoot` | `Shoot` L2430, the first event of a shot (gem attack procs) |
| `PlayerAnyShellThrow` | `Shoot` L2443 (before `BeforePlayerShoot`); also inside BombImp for FLY (`SimpleBomb.cs:180`) and CURE (L247, per target) |
| `BeforePlayerShoot` | `Shoot` L2444 |
| `PlayerCompleteShoot` | `Shoot` L2539, after delay/dander/drop, when the shot count is exhausted |
| `AfterPlayerShooted` | `Shoot` L2542 (`OnAfterPlayerShoot`, which first sets `m_useitemCount = 9999`), the last event of every successful `Shoot` |
| `BeforeBomb` | `OnBeforeBomb` from `BombImp` L96, once per player in the blast list before any digging or damage |
| `CollidByObject` | `CollidedByObject` L601, after `Bomb()` |
| `LoadingCompleted` | `LoadingProcess` setter when it reaches >= 100 (L294) |
| `PlayerBeginMoving` | `SetXY` via `OnPlayerMoving` (L1995-2001) |
| `PlayerShootCure` | BombImp CURE (`SimpleBomb.cs:245`) |
| `PlayerBuffSkillPet` | `PetUseKill` L2594, after the MP cost and `CurrentUseSkill` set and packet 91/144 |
| `PlayerAfterBuffSkillPet` | `PetUseKill` L2597, after the cooldown is set |
| `PlayerClearBuffSkillPet` | only `PVEGame.cs:832, 1075`: **never in PVP**, so CE pet effects that stop on it live until their own counters end |
| `PlayerCure` / `PlayerGuard` | `UseSecondWeapon` L2840 / L2835 |
| `PlayerUseSecondWeapon` | `UseSecondWeapon` L2851 (last) |
| `PlayerSkip` | `Skip` L2558 (before `TurnedLiving.Skip` → `StopAttacking` → `CheckState`) |
| `PlayerBeforeReset` / `PlayerAfterReset` | `Reset` L2253 / L2331 |
| `MissionEventHandle` | PVE only |

### 3.4 Effects

There are three parallel systems, all built the same way:

| | Abstract | Player-only base | List | Type enum | Files |
|---|---|---|---|---|---|
| equip/prop/status | `Effects/AbstractEffect.cs` | `Effects/BasePlayerEffect.cs` | `Effects/EffectList.cs` (`Living.EffectList`) | `eEffectType` | 48 |
| pet skills | `PetEffects/AbstractPetEffect.cs` | `PetEffects/BasePetEffect.cs` | `PetEffects/PetEffectList.cs` | `ePetEffectType` | 395 (AE active 176, PE passive 78, CE continue 137, + AE.cs/CE.cs bases) |
| card sets | `CardEffect/AbstractCardEffect.cs` | `CardEffect/BaseCardEffect.cs` | `CardEffect/CardEffectList.cs` | `eCardEffectType` | 30 |

Mechanics (identical across the three, differences noted):
- `Start(living)`: `m_living = living; return living.XList.Add(this)`. The `Base*` variant returns false (and does nothing) unless `living is Player`.
- `List.Add(e)`: if `CanAddEffect(e.TypeValue)`, append to the `ArrayList`, call `e.OnAttached(owner)`, then `OnEffectsChanged` (whose `UpdateChangedEffects` is empty, so this is a no-op). `CanAddEffect`: Effect ids `0..40`, pet/card ids `0..999`: `((1 << (id-1)) & immunity) == 0`, otherwise true. Players have immunity 0, so it is always true. (An EffectList refusal on type 9 for a SimpleBoss sets `State = 0`: PVE.)
- `Stop()`: `List.Remove(this)` (ArrayList `IndexOf` by reference, `RemoveAt`, then `OnRemoved(owner)`). It returns false if the effect is not present.
- `BasePlayerEffect`/`BasePetEffect`/`BaseCardEffect` seal `OnAttached`/`OnRemoved`(/`OnPaused`) and forward to `OnAttachedToPlayer(Player)` / `OnRemovedFromPlayer(Player)`. That is where effects subscribe and unsubscribe their event handlers (3.3), so **effect order in the list = handler subscription order = proc order**.
- `StopEffect(Type)`: snapshot `GetAllOfType` (exact runtime type), `BeginChanges`, `Stop` each, `CommitChanges`. `StopAllEffect()`: snapshot array, `Stop` each, then `Clear()`.
- `Pause` (pet/card only): calls `OnPaused` without removing.
- **Stacking/replacement is not in the list. Each effect class overrides `Start`** (46/48 Effects, 30/30 card, 391/391 pet do) with `existing = living.XList.GetOfType(myType)` (the first match by enum type):
  - **refresh**: `existing.m_count = m_count; return true` (e.g. `IceFronzeEffect`, `ContinueReduceBloodEffect`, `SealEffect`, `HideEffect`, `NoHoleEffect`);
  - **max probability**: `existing.m_probability = max(...)` (e.g. `AddDefenceEffect`, `ArmorPiercerEquipEffect`, …, and all AE/CE pet effects);
  - **buggy no-op**: assigns the max to **its own** (discarded) field and returns true, so the existing effect is unchanged: `AddAttackEffect`, `AddBloodEffect`, `AddBombEquipEffect`, `AddDamageEffect`, `AddDanderEquipEffect`, `AddGuardTurnEffect`;
  - in every case a second instance of the same type is **never added**, and `Start` returns true.
- Equip gems are created from `IGamePlayer.EquipEffect` (template ids) in `Player.InitBuffer` (`Player.cs:680-767`), via `ItemTemplate.Property3` switch 1..26 → effect class with `(Property4, Property5)`.
- Pet effects are created **once** in the Player ctor `InitPetSkillEffect` (L769+), a switch over the `ElementIDs` of each equipped skill. Unknown ids print to the console. Active ones (AE) usually subscribe to `PlayerBuffSkillPet` and enqueue a CE via `AddPetEffect(..., 0)` → `LivingDelayPetEffectAction`, which **starts on the next Update**.
- Card effects: `Player.InitCardBuffer` (L1534-1600+) picks the *last* matching buff while iterating `CardBuffMgr.GetAllCard()` (Dictionary order), then starts one of `AntCave/WeaponMaster/Divine/Lucky` effects.
- Constructing any `AbstractEffect` re-assigns the shared static `rand` (stream B, section 4). `AbstractPetEffect`/`AbstractCardEffect` get a per-instance `rand`. `AbstractPetEffect`'s ctor also looks up `PetMgr.FindPetSkillElement(int.Parse(ElementID))`.

### 3.5 Spells (`Spells/`)

- `ISpellHandler.Execute(BaseGame, Player, ItemTemplateInfo)`. The `[SpellAttibute(type)]` attribute registers it.
- `SpellMgr.OnScriptCompiled` (a `[ScriptLoadedEvent]`, fired by `FightServer.cs:227` `GameEventMgr.RegisterGlobalEvents`) scans the Game.Logic assembly. `ExecuteSpell` = `handles[item.Property1].Execute(...)`, with exceptions (including a missing key) logged and swallowed.
- **Caller quirk**: `Player.UseItem` passes `m_game.CurrentLiving as Player` as the player, not the user (`Player.cs:2781, 2804`).
- Registry:

| Code | Handler | Effect |
|---|---|---|
| 1 | AddLifeSpell | `Property2` 0: heal self `Property3` (+`ConsortionAddSpellCount`), or heal the current teammate if dead; 1: heal all living teammates |
| 2 | FrostSpell | `SetBall(1)` |
| 3 | HideSpell | `HideEffect(Property3)` on self or team |
| 5 | CarrySpell | `SetBall(3)` (fly) |
| 6 | BeckonSpell | empty |
| 7 | VaneSpell | `UpdateWind(-Wind, true)` |
| 8 | BreachDefenceSpell | `IgnoreArmor = true` + achievement action |
| 9 | NoHoleSpell | `NoHoleEffect(Property3)` |
| 10 | ABombSpell | `SetBall(4)` |
| 11 | AttackUpSpell | `AddDander(Property2)` |
| 12 | ShootStraightSpell | `ControlBall = true; CurrentShootMinus *= 0.5f` |
| 13 | AddWoudSpell | `CurrentDamagePlus += Property2/100f` |
| 14 | AddAttackSpell | `ShootCount += Property2`, `ShootMinus *= 0.6f` (if 2) else `0.9f`; for balls 1/3/5 with item 10001/10002 → `ShootCount = 1` |
| 15 | AddBallSpell | `CurrentDamagePlus *= 0.5f; BallCount = Property2` (balls 1/3/5 with 10003 → 1) |
| 30 | SealSpell | `SealEffect(Property3)` |

### 3.6 Commands (`Cmd/`)

- `ICommandHandler.HandleCommand(BaseGame, Player, GSPacketIn)`. `[GameCommand(code, desc)]` registers it.
- `CommandMgr.OnScriptCompiled` (`[ScriptLoadedEvent]`) scans the assembly with reflection: classes implementing `Game.Logic.Cmd.ICommandHandler` that carry the attribute, one instance per code (`Dictionary<int, ICommandHandler>`; a duplicate code would throw).
- `LoadCommandHandler(code)` → handler or null (logged). The code is the first byte of the inner 91 packet.
- Handler instances are singletons shared across games (state-free except `FireCommand.aimUsers`, which is static and empty).

| Code | Handler | PVP behaviour |
|---|---|---|
| 2 FIRE | FireCommand | if attacking: read x, y, force, angle → `Shoot` (1.5) |
| 7 DIRECTION | DirectionCommand | `Direction = ReadInt()` (no attacking check), echo 91/7 |
| 9 MOVESTART | MoveStartCommand | 2.4 |
| 10 MOVESTOP | MoveStopCommand | no-op |
| 12 SKIPNEXT | SkipNextCommandP | if attacking: `Skip(ReadByte())` (91/12 to self, `m_prop = 0`, `AddDelay(100)`, `AddDander(20)`, `AddPetMP(10)`, `PlayerSkip`, `StopAttacking`, `CheckState(0)`), then `PetEffects.CritRate = 0` |
| 15 STUNT | StuntCommand | if attacking: `UseSpecialSkill()` (if `m_useitemCount <= 15`: set 9999; if `Dander >= 200`: special ball, `m_ballCount = ball.Amount`, `SetDander(0)`); then **always** `CurrentShootMinus *= (float)CurrentBall.Power` (even when no special was activated) |
| 16 LOAD | LoadCommand | `LoadingProcess = ReadInt()`; while Loading: if >= 100 `CheckState(0)`; echo 91/16 |
| 17 SUICIDE | SuicideCommand | if living and Playing: echo, `Die()`, `CheckState(0)` |
| 32 PROP | PropUseCommand | needs Playing and not sealed. bag 2 must be a 10001-10022 item, bag 1 a 10001-10008 item; `CheckCanUseItem` (per-turn combos, `ItemFightBag`), `CanUseItem`; `OnPropUseItem`; 10001-10003 → `CanFly = false`; `IGamePlayer.UsePropItem` (**ProxyPlayer: sends a request to Game.Server, `Pause(500)`, returns false**). Bag 2 then calls `UsePropItem` again (second request + pause) and returns. Bag 1: if in `PropItemMgr.PropBag` → `UseItem(item, place)` locally + `Prop`/`Prop1`/`Prop2` bookkeeping (10001 and 10004 return early on most paths). The tail (10015/10016 → `ShootCount = BallCount = 1`; 10020/10022 → `IsBombOrIgnoreAemor`; CategoryID 17 → `ShootCount = 1`) is only reached when bag 1 + PropBag + template 10001/10004 with `Prop >= 2*id`. The bag-2 item is actually applied when Game.Server answers with Fighting packet 36 → `HandlePlayerUsingProp` → `game.Resume(); player.UseItem(template)` **on the network thread** (`ServerClient.cs:107-124`). |
| 40 AIRPLANE | FlyCommand | if attacking: `UseFlySkill` (`SetBall(3)` if `CanFly`) |
| 49 PICK | PickCommand | `OpenBox(ReadInt())` |
| 54 GHOST_TARGET | SetGhostTargetCommand | dead: set `TargetPoint` |
| 84 USE_DEPUTY_WEAPON | SecondWeaponCommand | `UseSecondWeapon()` (guard effect or cure weapon), reply 91/84 |
| 96 FIRE_TAG | FireTagCommand | 1.5 step 3 |
| 98 TAKE_CARD | TakeCardCommand | post-game card flip (`DropInventory.CardDrop`) |
| 114 PAYMENT_TAKE_CARD | PaymentTakeCardCommand | paid flip |
| 143 BOT_COMMAND | BotCommand | AutoBot AI: target selection, chat, props via `CallFuction`, `ShootPoint(..., 1001, 10001, ...)` → `LivingShootAction` → `GetShootForceAndAngle` + `ShootImp`. Uses its own `new Random()` instances. |
| 144 PET_SKILL | PetKillCommand | Playing and pet not sealed: `PetUseKill(skillId, type)` |
| 149 GAME_TRUSTEESHIP | GameTrusteeshipCommand | reply only |
| 23, 25, 97, 99, 116, 130, 133, 137, 138 | MissionEvent / UpdatePlayStep / WannaLead / General / MissionPrepare / BossTakeCard / PassDrama / TransmissionGate / SelectObject | no-ops or PVE |
| 119 | TryAgainCommand | PVE |

Fighting.Server-level inputs that **bypass the queue** (they run on the network thread): code 36 `HandlePlayerUsingProp` (`Resume` + `UseItem(template)`), code 83 `HandlePlayerExit` (`RemovePlayer`: immediate removal from `m_players` and `m_turnQueue`, then `RemovePlayerAction` queued; `PVPGame.RemovePlayer` applies penalties and, if only one team remains, `CurrentLiving.StopAttacking()` + `CheckState(0)`). A replay harness must inject these at Update boundaries (4.8).


---

## 4. Nondeterminism inventory

Paths are relative to the repo root unless they start with `Game.Logic/` omitted. Bare paths like `BaseGame.cs:499` are in `Game.Logic/`.
"PVP?" says whether the site runs inside a Fighting.Server PVP/BattleGame battle.

### 4.0 Random number generators: what algorithm actually runs

The process is .NET 8 (`<TargetFramework>net8.0` in every csproj). `System.Random` picks its implementation in its constructor:

| Construction | Impl in .NET 6+ | Notes |
|---|---|---|
| `new Random()` (exact type `Random`) | `XoshiroImpl` (xoshiro256** on 64-bit), seeded from OS entropy | **Every RNG in the battle code is built this way today**, so production is unreproducible. Note: `XoshiroImpl.Next(min,max)` with `max-min <= 1` returns `min` **without consuming** state. |
| `new Random(seed)` (exact type `Random`) | `Net5CompatSeedImpl` = the legacy .NET Framework Knuth subtractive generator | This is what a deterministic harness gets. Rust must port this one. |
| subclass of `Random`, any ctor | `Net5CompatDerivedImpl`, which calls the virtual `Sample()`/`Next()` of the subclass | Relevant to the proxy proposal in 4.8, where every virtual is overridden. |

Algorithm for `Net5CompatSeedImpl` (port it bit-exactly):
```
init(seed): sub = (seed == int.MinValue) ? int.MaxValue : abs(seed)
  mj = 161803398 - sub; SeedArray[55] = mj; mk = 1; ii = 0
  for i in 1..55: ii += 21; if ii >= 55: ii -= 55
                  SeedArray[ii] = mk; mk = mj - mk; if mk < 0: mk += int.MaxValue; mj = SeedArray[ii]
  repeat 4 times: for i in 1..56: n = i + 30; if n >= 55: n -= 55
                  SeedArray[i] -= SeedArray[1 + n]; if SeedArray[i] < 0: SeedArray[i] += int.MaxValue
  inext = 0; inextp = 21
InternalSample(): if ++inext >= 56: inext = 1;  if ++inextp >= 56: inextp = 1
  r = SeedArray[inext] - SeedArray[inextp]; if r == int.MaxValue: r--; if r < 0: r += int.MaxValue
  SeedArray[inext] = r; return r
Sample()      = InternalSample() * (1.0 / int.MaxValue)          // double
Next()        = InternalSample()
Next(max)     = (int)(Sample() * max)                            // truncation
Next(min,max) = range = (long)max - min
                range <= int.MaxValue ? (int)(Sample() * range) + min
                                      : (int)((long)(LargeSample() * range) + min)
LargeSample() = r = InternalSample(); if InternalSample() % 2 == 0: r = -r
                d = r; d += int.MaxValue - 1; d /= 2.0 * int.MaxValue - 1; return d
NextDouble()  = Sample()
NextBytes(b)  = each b[i] = (byte)InternalSample()
```
Always one draw per `Next(min,max)`, even when `max - min == 1`. So `Next(0,1)` consumes a sample and returns 0. This matters at `PVPGame.cs:98/123`.

`ThreadSafeRandom` (`Bussiness/ThreadSafeRandom.cs`) wraps `System.Random`:
- an instance field `random = new Random()` (L8), with `Next*` under `lock(random)` (L12-34);
- a process-wide static `randomStatic = new Random()` (L10), with `NextStatic*` under `lock(randomStatic)` (L36-66);
- `Shuffer`, `ShufferList` and `ShufferStatic` (L68-99) are Fisher-Yates with no lock.

`Bussiness/RandomSafe.cs` exists but nothing in Game.Logic or Fighting.Server references it.

### 4.1 RNG streams used by a PVP battle (all unseeded today)

**Stream A: `BaseGame.m_random`.** It is created per game at `BaseGame.cs:241` and exposed as `BaseGame.Random` (L204). This is the main battle stream. In PVP it is drawn in this order of occurrence:

| Site | What it decides | PVP? |
|---|---|---|
| `PVPGame.cs:98` (red) and `PVPGame.cs:123` (blue): `m_random.Next(0,1)` per player, in the ctor | Initial `Direction`. The result is always `1` (the expression is a bug), but each call **consumes one sample**: N draws for N players, before anything else. | yes |
| `BaseGame.cs:1544` `GetPlayerPoint`, called from `PVPGame.cs:826` once per player in `StartGame` order (`GetAllFightingPlayers()`) | Spawn point index into `MapPoint.PosX`/`PosX1`. The chosen point is removed from the per-game copied list. | yes |
| `BaseGame.cs:699` `CreateBox`: `Next(1,3)`, only if `CurrentTurnTotalDamage > 0` | Number of item boxes (1-2) | yes (NextTurn, `PVPGame.cs:626`) |
| `BaseGame.cs:714`: `Next(diedPlayerCount)`, if any player is dead | Unused value `num3`. It is still consumed. | yes |
| `BaseGame.cs:721` (loop over `m_tempGhostPoints`) | Shuffles the ghost-box points | yes, when there are dead players |
| `BaseGame.cs:736-737`, one pair per ghost box | Ghost box type (2 or 3) and point index | yes |
| `BaseGame.cs:750` (loop over `m_tempPoints`, only if `info != null`) | Shuffles the item-box points | yes |
| `BaseGame.cs:499` `FindNextTurnedLiving` | Random **initial candidate** for the next turn. Then a strict `<` scan over the list for minimum `Delay` among `IsLiving`. Ties at the minimum are kept by the random candidate if it already has the minimum; otherwise the first list element with the minimum wins. The random candidate itself is **not** checked for `IsLiving`. One draw per turn. Turn 1 against an AutoBot uses `FindFirstHumanAgainstBot` instead (`PVPGame.cs:598-614`, LINQ `OrderBy`, which is stable), and that path makes no draw. | yes |
| `BaseGame.cs:1473/1481` `GetNextWind`: `Next(11)`; plus `BaseGame.cs:1476/1484` `Next(-40,40)` | Wind drift and the new wind target. Note: the inner conditions test the *old* `num`, not `num2`. So L1476 (`num <= m_nextWind` inside `num > m_nextWind`) is **never** drawn, and L1484 is drawn only when `num == m_nextWind` exactly. `m_nextWind` starts at 0. Only called if `m_currentLiving.VaneOpen` (`PVPGame.cs:633-636`). If `FrozenWind` (any player with Grade <= 9, `PVPGame.cs:105/130`) it returns 0 **without drawing**. | yes |
| `Living.cs:725` `MakeCriticalDamage`: `m_game.Random.Next(100)`, called from `SimpleBomb.cs:272` and `SimpleBomb.cs:376` once per damaged target | Crit roll | yes, **critical** |
| `BaseGame.cs:1109, 1131, 1153, 1177, 1390, 1503, 3060, 3095, 3132, 3438` (`FindRandomLiving`, `FindRandomPlayer`, `FindRandomPlayer(max)`, `FindRandomPlayerNotLock`, `GetFrostPlayerRadom`, `GetNoHolePlayerRandom`, `Shuffer`, `FindBombPlayerX` x2, `FindRandomEnemy`) | Target selection | PVE/AI scripts only. No caller in Game.Logic PVP code or Fighting.Server. |
| `PVEGame.cs:226, 294, 1338, 1347`; `SimpleBoss.cs:245, 248, 281` | PVE | no |

**Stream B: `AbstractEffect.rand`** (`Effects/AbstractEffect.cs:10`). It is `protected static Random`, and it is **re-assigned `new Random()` in every effect constructor** (L15). It is used for gem and equip-effect proc rolls (`rand.Next(100) < m_probability`):
- `AddAttackEffect.cs:55`, `AddDamageEffect.cs:61`, `AddDefenceEffect.cs:49`, `AddLuckyEffect.cs:56`, `AddAgilityEffect.cs:47`, `AddBloodEffect.cs:45`, `AddBombEquipEffect.cs:58`, `AddDanderEquipEffect.cs:44`, `AddTurnEquipEffect.cs:106`;
- `ArmorPiercerEquipEffect.cs:52` and `AtomBombEquipEffect.cs:43`, each with **two** draws in one `&&` chain. Short-circuit: the second draw happens only if the first passes;
- `AssimilateBloodEffect.cs:56`, `AssimilateDamageEffect.cs:43` (unconditional draw), `AvoidDamageEffect.cs:44`, `ContinueReduceBloodEquipEffect.cs:54`, `ContinueReduceDamageEquipEffect.cs:54`, `FatalEffect.cs:92`, `IceFronzeEquipEffect.cs:45`, `LockDirectionEquipEffect.cs:54`, `MakeCriticalEffect.cs:51`, `NoHoleEquipEffect.cs:47`, `RecoverBloodEffect.cs:46`, `ReduceDamageEffect.cs:44`, `ReduceStrengthEquipEffect.cs:54`, `ReflexDamageEquipEffect.cs:22`, `SealEquipEffect.cs:54`.

Many of these conditions are written `!player.CurrentBall.IsSpecial() && rand.Next(100) < p && ...`, so **the draw only happens when the left operand is true**. Rust must keep the exact short-circuit order. PVP: **yes**. These are equipped-gem procs that fire on every shot or hit.

**Stream C: `AbstractPetEffect.rand`.** One per pet-effect instance, built at `PetEffects/AbstractPetEffect.cs:20`. Used at:
`PE1236.cs:49`, `PE1237.cs:49`, `PE1137.cs:55` (`<= 20`), `PE1430.cs:53`, `PE1431.cs:53`, `PE1435.cs:58`, `CE1172.cs:56`, `CE1173.cs:56`. PVP: yes, when a player brings a pet. Pets are loaded in PVP via `Player.cs:446-456` (`InitPetSkillEffect`).

**Stream D: ad-hoc `new Random()` per call.**
| Site | Affects | PVP? |
|---|---|---|
| `PetEffects/Element/Actives/AE1436.cs:209` | Crit roll of pet skill 1436 (`75000*lucky/(lucky+800) > rd.Next(100000)`) | yes (pet) |
| `Cmd/BotCommand.cs:59, 63, 87, 223` (`rand`, `randchat`, `rd`) and uses at L60, 64, 88, 102, 119, 126, 135, 145, 169, 224, 230, 251 | AutoBot target, chat line, shot mode and aim offsets | yes, in games against an AutoBot (cmd 143) |
| `Actions/LivingRangeAttackingAction.cs:154-155` | NPC range-attack crit | no (PVE, `Living.cs:2254`) |
| `PVPGame.cs:427` and uses at L462-485 | End-of-match gold/exp/gift rewards (Match room) | game-over rewards only, not battle state |
| `PVPGame.cs:50, 52` (static readonly initializers `LeagueMoney_Lose`/`_Win`) | League money. Runs **once at type init**, which is the first `new PVPGame`. | rewards only, but **consumes draws at type-init time** (see 4.8) |
| `PetMgr.cs:34` (static `rand`) at L419, 662; `PetMgr.cs:638` | Pet adopt/create stats | no (Game.Server features) |
| `NpcStatementsMgr.cs:39` at L23, 61 | NPC chat | no |

**Stream E: `Map.random_0`.** Created per map instance (`Phy/Maps/Map.cs:53`). Used in `Map.FindRandomPlayer` (L245) and `Map.FindRandomLiving` (L266), which are called only from `AE1436.cs:81/85`. PVP: yes (pet skill 1436).

**Stream F: `ThreadSafeRandom` instances and statics** (process-global, shared by all concurrent games):
| Site | Affects | PVP? |
|---|---|---|
| `MapMgr.cs:142` (instance). Draws at `MapMgr.cs:82/85` `GetMapIndex` | **Map choice** when index is 0. Fighting.Server always passes 0: `Fighting.Server/Rooms/ProxyRoomMgr.cs:333`, then again inside `GameMgr.StartBattleGame` (`Fighting.Server/Games/GameMgr.cs:203`; a non-zero valid index short-circuits there). With `type = 0`, `(type & info.Type) == 0` always, so it picks uniformly from `_serverMap[serverId]` (L80-82). | yes, but **before** the game exists |
| `MapMgr.cs:99` (only when map index 0 or unknown) and `MapMgr.cs:105` `GetMapRandomPos` (`Next(2)`), called once per game at `PVPGame.cs:807` | **Which side (PosX vs PosX1) each team spawns on** | yes |
| `MapMgr.cs:127` `GetPVEMapRandomPos` (index 0 only) | Used by `BaseGame.GetPlayerPoint(team)` (L1537), which `AE1288.cs:57` (pet teleport skill) calls | yes (pet 1288), rare |
| `ThreadSafeRandom.NextStatic` in `DropInventory.cs:279`, `:291`, `:376` (`GetDropItems` / `GetRandomUnrepeatArray`), reached through `BoxDrop` (L51) from `BaseGame.cs:706` | **Contents of item boxes** dropped each turn: drop round, item pick, count | yes |
| `DropInventory.cs:198, 208` (`FireDrop`), from `Player.cs:2512` | Fire drop items | yes (if a drop is configured for the room type) |
| `DropInventory.cs:444` `RandomSortList` (instance `random`, L17), via `CardDrop` → `PVPGame.cs:168` | Post-game card flip rewards | post-game only |
| `DropInventory.cs:333, 345, 485` | Pet drops / FightLab | no |
| `WindMgr.cs:96-97` (instance, created L245) and `WindMgr.cs:110` (`NextStatic`) | Font and rotation of the wind-vane PNGs generated at `WindMgr.Init` | cosmetic, at startup |
| `Actions/LivingBeatDirectAction.cs:76` (`NextStatic(100)`) | NPC melee crit | no (PVE) |
| `PveInfoMgr.cs:114`, `MissionInfoMgr.cs:19`, `NPCInfoMgr.cs:19`, `ExerciseMgr.cs:158`, `PropItemMgr.cs:72` | Not drawn in PVP (`PropItemMgr.random` is never used) | no |

Constructed but **never drawn**:
- `Living.rand` (`Living.cs:144` / `:658`, one per Living);
- `Player.rand` (`Player.cs:126`, never even assigned);
- `AbstractCardEffect.rand` (`CardEffect/AbstractCardEffect.cs:13/27`).

These allocations do not touch any shared state (xoshiro is seeded from the OS), so they can be ignored. In the proxy scheme of 4.8 they also consume nothing.

### 4.2 Wall clock: `TickHelper`, `DateTime.Now`

`TickHelper.GetTickCount()` (`TickHelper.cs:9-12`) is `Stopwatch.GetTimestamp() / (Stopwatch.Frequency/1000)`, a monotonic value in ms. It is used as both the game clock and the action clock:

| Site | Role |
|---|---|
| `Fighting.Server/Games/GameMgr.cs:73-98` | Game loop. `tick = TickHelper` read **once at the top of each iteration** and passed to every `BaseGame.Update(tick)` (L76-79, L112). `THREAD_INTERVAL = 40` ms (L279). The loop sleeps the remaining budget, so if an iteration overruns it does not sleep, and it logs once the backlog reaches -1000 ms. The tick spacing is therefore jittery (about 40 ms, sometimes more). Stopped games are swept every 60000 ms (L121-151, `int_3`). |
| `Actions/BaseAction.cs:18` | `m_tick = TickHelper.GetTickCount() + delay` at **construction**. It is compared later against the `tick` argument of `Update` (L23). The two clocks differ: an action built during Update N with delay 0 has `m_tick` slightly greater than the tick of Update N. It runs no earlier than Update N+1 anyway (see 4.4). |
| `Actions/CheckPVPGameStateAction.cs:16` | `m_tick += TickHelper + delay` (the field starts at 0, so this is `=`) |
| `Actions/CheckPVEGameStateAction.cs:11` | PVE |
| `Actions/WaitLivingAttackingAction.cs:32` | `Finish(TickHelper.GetTickCount())`. Called from the `EndAttacking` event handler, which may fire inside Update or on a network thread. |
| `Actions/WaitPlayerLoadingAction.cs:14` | Loading timeout deadline (`maxTime`) |
| `BaseGame.cs:3241` `WaitTime` | `m_waitTimer = max(m_waitTimer, TickHelper + delay)`. `Update` (L3212) calls `CheckState(0)` when the action list is empty and `m_waitTimer < tick`. **This drives turn timeouts and state progression.** |
| `BaseGame.cs:1815` `Pause` | `m_passTick = max(m_passTick, TickHelper + time)`. `Update` returns early while `m_passTick >= tick` (L3176). `Resume` (L1915-1918) sets it to 0 and is called from the network thread (`ServerClient.cs:115`). |
| `BaseGame.cs:1621` `GetWaitTimerLeft` | Used only by Game.Server PVE mission scripts |
| `Fighting.Server/Rooms/ProxyRoomMgr.cs:80-108` | Matchmaking thread, which decides who fights whom and when (outside the battle) |

`DateTime.Now` (and implicit "today"):
| Site | Affects | PVP battle? |
|---|---|---|
| `Phy/Object/Player.cs:476` → `SqlDataProvider/Data/ItemInfo.cs:1185` `IsValidGoldItem()` | **Which ball ids the weapon uses** (gold-weapon balls if the gold upgrade is not expired). Read once when the player is set up. | **yes** (initial state) |
| `PVPGame.cs:854` (`pkg.WriteDateTime(DateTime.Now)` in the game-start packet 91/99) | Packet bytes only | yes (packet content) |
| `PVPGame.cs:141` (`beginTime`), `PVPGame.cs:559` (game-over log) | Logs | no |
| `PVPGame.cs:428-455` (`Convert.ToDateTime("HH:mm:ss")` = **today**, compared with `DateTime.Now`) | Gold-time x2 rewards | rewards only |
| `MapMgr.cs:33` `GetWeekDay` | Not used in PVP | no |
| `PVEGame.cs:265, 917, 2071` | PVE | no |
| `SqlDataProvider/Data/ItemInfo.cs:592, 911, 925, 938, 942, 1068, 1194, 1344` | Item validity and creation timestamps. `ItemInfo.CreateFromTemplate` (L911-942) is used by box drops (`DropInventory.cs:293`), so the box `ItemInfo` carries `BeginDate = Now`. Whether it reaches packets depends on how box contents are serialized (see sections 1-3). | box item metadata |

`Environment.TickCount` and `Guid` are not used in Game.Logic or Fighting.Server.

### 4.3 Collection iteration order

The rule that applies here is **.NET Core `Dictionary<K,V>` and `HashSet<T>` enumerate their internal `_entries` array in index order**. Hash codes do not affect enumeration order. Entries are appended in insertion order. `Remove` pushes the slot onto a **LIFO free list**, and the next `Add` reuses the most recently freed slot. Resize copies entries in order.

So enumeration is a pure function of the Add/Remove sequence. That makes it deterministic, but a Rust port must emulate it exactly: a slot vector plus a LIFO free list, not insertion order and not key order.

| Collection | Where | Used for | Matters? |
|---|---|---|---|
| `HashSet<Physics> hashSet_0` | `Phy/Maps/Map.cs:15/52`. Add L294, Remove L303 | **All physics queries:** `FindPhysicalObjects` (L336-354, bomb collision), `FindPlayers`, `FindLivings` (radius damage), `FindHitByHitPiont`, `FindNearestEnemy`, `FindAllNearestEnemy`, `GetAllPhysicalSafe` (`PVPGame.cs:629` `PrepareNewTurn` order), `GetAllLivings`, `GetAllPlayers`, and `FindRandomPlayer`/`FindRandomLiving`, whose candidate order feeds `random_0` | **Yes.** Order of damage application, and therefore crit-roll order on Stream A and gem-proc order on Stream B. The objects removed are dead or picked boxes, and boxes/bombs are added and removed every turn, so slot reuse happens constantly. `Physics` does not override `GetHashCode`/`Equals` (no override anywhere in Game.Logic), so hashing is by reference. That only affects buckets, never order. |
| `Dictionary<int, Player> m_players` | `BaseGame.cs` field. Filled by `AddPlayer` in the PVPGame ctor (red first, then blue). `Remove` at `BaseGame.cs:1885`. Iterated at L920, 953, 1014, 1124, 1144, 1168, 1188, 1214, 1230, 1246, 1267, 1354, 1514, 1845, 1881, 3140, 3280, 3308, 3430 | `GetAllFightPlayers` etc., which give spawn order (`PVPGame.cs:815-826`, so the order of `GetPlayerPoint` draws), packet player order, and game-over processing | yes. Removals happen only when a player leaves, so the order is insertion order minus the removed entries. |
| `List<TurnedLiving> m_turnQueue`, `List<Living> m_livings` | BaseGame | Turn candidates (`FindAllTurnLiving`) | Lists, so ordered |
| `ArrayList m_actions` | `BaseGame.cs:42` | Action queue | ordered (see 4.4) |
| `ArrayList m_effects` | `Effects/EffectList.cs:15`, `PetEffects/PetEffectList.cs:17`, `CardEffect/CardEffectList.cs:13` | Effect order | ordered |
| `Dictionary<int,int> lastShots` | `Living.cs:128` | `SimpleBomb.cs:530` counts distinct targets | order-insensitive |
| `Dictionary<int, PetSkillInfo> _petSkillCd` | `Player.cs:130` | `Player.cs:2160` decrements every entry | order-insensitive |
| `Dictionary<int, List<CardGroupInfo>>` from `CardBuffMgr.GetAllCard()` | `Player.cs:1557-1562` | **Order in which card-set effects are created and `Start`ed** (event subscription order) | deterministic given the same DB load order. Rust must iterate in the same order as the DB rows were loaded. |
| `MapMgr._maps.Keys.ToArray()` | `MapMgr.cs:98/126` | Only used when the map index is 0 or unknown | deterministic given DB order |
| `Dictionary<Player,int>` | `SimpleBoss.cs:25` | PVE | no |
| Multicast `event`s | everywhere | Invoked in subscription order | deterministic |

Sorting:
- **There is no `List.Sort` on delays or any battle key.** The only `Sort` is `PetMgr.cs:377` (`List<int>`, outside battle).
- LINQ `OrderBy` is stable: `PVPGame.cs:607` (first human turn vs bot, ties keep `FindAllTurnLiving` order), `CardBuffMgr.cs:93` (`OrderByDescending(Condition)`, stable), `DropInventory.cs:444` (random key, post-game).
- Matchmaking `OrderBy` at `Fighting.Server/Rooms/ProxyRoomMgr.cs:521` is outside the battle.

### 4.4 Threading and ordering inside `Update`

- **Game thread:** a single `GameMgr` thread updates every game in turn (`GameMgr.cs:101-119`, iterating `GetGames()`, which copies `m_games.Values` in Dictionary slot order).
- **Network threads:** `Game.Base/BaseClient.cs:222-265` uses `SocketAsyncEventArgs` (thread-pool callbacks), which call `ServerClient.OnRecvPacket` (`Fighting.Server/ServerClient.cs:45-84`):
  - `HanleSendToGame` (code 2, L410-418) → `game.ProcessData` → `BaseGame.cs:1830-1837` → `AddAction(new ProcessPacketAction(...))`. This is queued under `lock(m_actions)` and runs on the game thread in the next `Update`. **This is the path for all battle commands** (fire, move, prop, ...).
  - **Direct mutations from the network thread, bypassing the queue:**
    - `HandlePlayerExit` (code 83, L86-105) → `game.RemovePlayer` (mutates `m_players` and `m_turnQueue` immediately at `BaseGame.cs:1876-1902`, then enqueues `RemovePlayerAction`), plus `SendToAll`;
    - `HandlePlayerUsingProp` (code 36, L107-124) → `game.Resume()` and **`player.UseItem(template)`** (`Player.cs:2773-2785`: energy, delay, `SpellMgr.ExecuteSpell`) running concurrently with `Update`;
    - `HandleSysNotice` (3), `HandlePlayerMessage` (19), `HandleConsortiaAlly` (77): packets only.
- **Matchmaking thread:** `ProxyRoomMgr` (`ProxyRoomMgr.cs:77-127`, `PICK_UP_INTERVAL`/`CLEAR_ROOM_INTERVAL`) calls `GameMgr.StartBattleGame`. That runs the `PVPGame` ctor (Stream A direction draws) and `Prepare()` (`PVPGame.cs:663-672`, which adds `CheckPVPGameStateAction`) on the room thread, **after** the game is already in `m_games` (`GameMgr.cs:209-213`). So the first `Update` can race with `Prepare`.
- `lock(m_players)`, `lock(hashSet_0)` and the effect-list locks only give mutual exclusion. They do not order anything.
- **`Update` ordering quirk** (`BaseGame.cs:3174-3216`). The tick snapshots `m_actions` and clears it, then executes the snapshot in order. Each action's `Execute(game, tick)` runs and `IsFinished(tick)` is checked. Unfinished actions are re-appended with `AddAction(left)` **after** the loop. Any action added during this Update (by executing actions, or by the network thread) therefore lands in `m_actions` **before** the carried-over unfinished ones, and runs at the earliest in the next Update. This order is deterministic given the inputs, and the Rust queue must reproduce it.
- `m_lifeTime++` once per Update that is not paused (L3180). It is sent to clients at L2959, so it depends on how many Updates ran (wall-clock jitter).

### 4.5 External state read during a battle (not random, but must be fixed for replay)

- `PVPGame.cs:87` `GameProperties.Refresh()` reloads **all GameProperties from the DB** at every game creation (`Bussiness/GameProperties.cs:361-365`). For example `BotMatchIgnoreAimTime` is read at `Player.cs:2171`, and gold time and rates are read at game over.
- `PVPGame.cs:817` `Load_Kill_Suit`: a DB query per player at StartGame (`PVPGame.cs:711`, `PlayerBussiness.Get_Suit_Manager`). It only affects a chat message. `Living.cs:2020` holds an unused copy.
- `PVPGame.cs:509` `ConsortiaBussiness().ConsortiaRichAdd`: game-over DB write.
- Static managers loaded from the DB or files at FightServer start: MapMgr, BallMgr, BallConfigMgr, ItemMgr, PetMgr, DropMgr/DropInfoMgr, CardBuffMgr, PropItemMgr, WindMgr. The replay must use one frozen snapshot, in the same row order (see 4.3).

### 4.6 Process-global shared state across concurrent games

Several games in one Fighting.Server process share and interleave these:
- `ThreadSafeRandom.randomStatic` (box drops);
- the `MapMgr.random` instance;
- `AbstractEffect.rand` (static, re-assigned whenever any game constructs an effect, so one game's effect construction re-seeds the RNG used by another game's procs);
- `GameMgr.m_gameId` (`GameMgr.cs:184/208`).

Per-game ids (`BaseGame.PhysicalId`, `BaseGame.cs:86/244`) are per instance and therefore fine. **Per-game determinism is impossible in production with more than one concurrent game.** The harness must run one game per process, or reset these globals per game.

### 4.7 Does any of this affect a PVP battle? Summary
| Affects battle outcome | Sites |
|---|---|
| Turn order | Stream A `BaseGame.cs:499` (plus Delay arithmetic) |
| Damage / crit | Stream A `Living.cs:725`; Stream B (all gem procs); Stream C/D/E (pet skills); `Map.hashSet_0` iteration order |
| Wind | Stream A `BaseGame.cs:1473-1484` |
| Boxes | Stream A `BaseGame.cs:699-750`; `randomStatic` in `DropInventory.cs:279/291/376`; `ItemInfo` timestamps |
| Spawn | `MapMgr.cs:105` side swap; Stream A `BaseGame.cs:1544` |
| Map | `MapMgr.cs:82/85` (before game creation) |
| Weapon balls | `DateTime.Now` in `ItemInfo.cs:1185` via `Player.cs:476` |
| Timeouts / turn timer / pause | `TickHelper` at `BaseAction.cs:18`, `BaseGame.cs:3241`, `BaseGame.cs:1815`, `CheckPVPGameStateAction.cs:16`, `WaitPlayerLoadingAction.cs:14`, `WaitLivingAttackingAction.cs:32`; GameMgr loop jitter |
| Bot behaviour | Stream D `BotCommand.cs` |
| Input interleaving | Network thread vs game thread (`ProcessData` queue boundary; direct `UseItem` / `RemovePlayer` / `Resume`) |
| Rewards only | `PVPGame.cs:50/52/427`, `DateTime.Now` at `PVPGame.cs:443-453`, `CardDrop` |

### 4.8 Proposed minimal C# changes (deterministic replay, production unchanged)

Put the hooks in the **lowest assembly**, `SqlDataProvider`, which has no project references. Bussiness, Game.Logic and Fighting.Server all reference it, and `ItemInfo` lives there.

```csharp
// SqlDataProvider/Determinism/Det.cs  (new file)
namespace SqlDataProvider.Determinism {
  public static class Det {
    // null in production => existing behaviour, bit-for-bit.
    public static Random SharedRandom;            // set by harness: new Random(seed)  (Net5CompatSeedImpl)
    public static Func<long> TickSource;          // virtual ms clock
    public static Func<DateTime> NowSource;       // virtual wall time

    public static bool Enabled => SharedRandom != null;
    public static DateTime Now => NowSource != null ? NowSource() : DateTime.Now;

    // Replaces every `new Random()` in battle code.
    public static Random NewRandom() => Enabled ? new SharedProxy() : new Random();

    // Delegates to Det.SharedRandom *at call time* (so objects built before seeding still follow the seed).
    private sealed class SharedProxy : Random {
      static Random S => SharedRandom ?? throw new InvalidOperationException();
      public override int Next() => S.Next();
      public override int Next(int max) => S.Next(max);
      public override int Next(int min, int max) => S.Next(min, max);
      public override double NextDouble() => S.NextDouble();
      public override void NextBytes(byte[] b) => S.NextBytes(b);
      public override void NextBytes(Span<byte> b) => S.NextBytes(b);
      public override long NextInt64() => S.NextInt64();
      public override long NextInt64(long max) => S.NextInt64(max);
      public override long NextInt64(long min, long max) => S.NextInt64(min, max);
      public override float NextSingle() => S.NextSingle();
      protected override double Sample() => S.NextDouble();
    }
  }
}
```

One-line edits. Each one keeps production semantics because the hooks are null in production:

1. **Clock**
   - `Game.Logic/TickHelper.cs:11`: `return Det.TickSource != null ? Det.TickSource() : Stopwatch.GetTimestamp() / StopwatchFrequencyMilliseconds;`. This single change covers `BaseAction`, `CheckPVPGameStateAction`, `WaitTime`, `Pause`, `WaitLivingAttackingAction`, `WaitPlayerLoadingAction`, the GameMgr loop and ProxyRoomMgr.
   - `DateTime.Now` → `Det.Now` at:
     - `SqlDataProvider/Data/ItemInfo.cs:592, 911, 925, 938, 942, 1068, 1185, 1194, 1344`;
     - `Game.Logic/PVPGame.cs:141, 443, 448, 453, 559, 854`;
     - `Game.Logic/MapMgr.cs:33`.
   - `PVPGame.cs:428-439` `Convert.ToDateTime("hh:mm:ss")` → `Det.Now.Date + TimeSpan.Parse(...)` (rewards only, optional).

2. **RNG**
   - Replace `new Random()` with `Det.NewRandom()` at:
     - `BaseGame.cs:241`, `Living.cs:658`, `Effects/AbstractEffect.cs:15`, `PetEffects/AbstractPetEffect.cs:20`, `CardEffect/AbstractCardEffect.cs:27`, `Phy/Maps/Map.cs:53`;
     - `PetEffects/Element/Actives/AE1436.cs:209`, `Actions/LivingRangeAttackingAction.cs:154`, `Cmd/BotCommand.cs:59, 63, 87, 223`;
     - `PVPGame.cs:427`, `PVPGame.cs:50, 52`, `PetMgr.cs:34, 638`, `NpcStatementsMgr.cs:39`.
   - `Bussiness/ThreadSafeRandom.cs:8, 10`: replace both `new Random()` with `Det.NewRandom()`. `MapMgr`, `WindMgr`, `DropInventory` and the other managers build their `ThreadSafeRandom` at `Init`, before seeding. With the call-time lookup in `SharedProxy` (or `Det.Enabled` set from an env var such as `DDT_DET_SEED` in `Det`'s static ctor, before any type init) they still follow the seed.
   - Result: **one shared stream** (Net5Compat, seeded) consumed in program order by every site in 4.1. The Rust port then needs exactly one `DotNetRandom` in the game context, plus the 4.1 call sites in the same order with the same short-circuiting.
   - Alternative, if per-subsystem isolation is preferred later: give each stream its own `new Random(Hash(seed, streamId))`. That requires matching object-construction order for B, C and E, so it is more fragile. Not recommended.

3. **Harness driver** (new test project; no production change). Do not start `GameMgr` or `ProxyRoomMgr` threads. In one thread:
   - Load the manager snapshot. Stub `GameProperties.Refresh` by pointing its DB source at a fixed snapshot, or add `if (Det.Enabled) return;` in `PVPGame.cs:87`'s caller. Stub `Load_Kill_Suit`.
   - Force type init of PVPGame/BaseGame, `ThreadSafeRandom` and every effect class (`RuntimeHelpers.RunClassConstructor`). This makes `PVPGame.cs:50/52` draw before seeding. The alternative is to make those two lazy.
   - Then `Det.SharedRandom = new Random(seed); long now = T0; Det.TickSource = () => now; Det.NowSource = () => Epoch0.AddMilliseconds(now);`.
   - Build `BattleGame` directly with a **fixed map index** (skip the `MapMgr.GetMapIndex` draws) and fake `ProxyRoom`/`IGamePlayer` objects that record outgoing packets. Call `Prepare()`.
   - Loop: `deliver inputs scheduled for this step` (as `game.ProcessData(pkt)`, or the direct `player.UseItem` / `game.RemovePlayer` / `game.Resume` calls that `ServerClient` would make), then `now += 40; game.Update(now);`.
   - Record inputs by **Update index**, not wall time. With a virtual clock, `TickHelper` and the `tick` argument are equal throughout an Update, which removes the `BaseAction` clock skew. The Rust engine should use a single `now` per step.
   - Optional production-safe hardening, not needed for replay: route `HandlePlayerUsingProp`/`HandlePlayerExit` through `AddAction` like `ProcessData`. This **does** change production timing, so leave it out of the minimal set.

### 4.9 Rust-port gotchas surfaced by this inventory
- Port `Net5CompatSeedImpl` exactly, including the `(int)(Sample()*n)` truncation and the consuming `Next(0,1)`.
- Keep short-circuit order in every `cond && rand.Next(100) < p && ...`.
- Emulate .NET `Dictionary`/`HashSet` enumeration with a LIFO free list for `Map.hashSet_0` and `m_players`.
- `FindNextTurnedLiving`: draw first, then strict-`<` scan. The initial candidate is not `IsLiving`-filtered. `TurnNum++` on the winner.
- `GetNextWind`: no draw when `FrozenWind`, and none unless `VaneOpen`. `Next(11)` is always drawn. `Next(-40,40)` is drawn only when `(int)(Wind*10f) == m_nextWind` (L1484); L1476 is dead.
- `CreateBox`: draw order is `Next(1,3)` (only if damage > 0), then `BoxDrop` (`randomStatic` draws inside), then the dead-player block, then the item-point shuffle.
- Actions queued during an Update run next Update, ahead of carried-over unfinished actions.

## 5. Sizing

### 5.1 Can Fighting.Server create a PVEGame?
**No.**
- `Fighting.Server/Games/GameMgr.cs` has only `StartPVPGame` (L175-197, `new PVPGame`) and `StartBattleGame` (L199-222, `new BattleGame`, and `BattleGame : PVPGame`, `Fighting.Server/Games/BattleGame.cs:11`). There is no `StartPVEGame`, and no `PVEGame` reference anywhere under `Fighting.Server/`.
- `Fighting.Server.GameMgr.StartPVPGame` has **no caller**. `Game.Server/Rooms/StartGameAction.cs:49` calls Game.Server's own GameMgr. The only live path is `ProxyRoomMgr.StartMatchGame` (`ProxyRoomMgr.cs:331-350`) → `StartBattleGame`, with `roomType = Match` and `gameType` = the rooms' common type (`Free`/`Guild`/...), `timeType = 2`.
- AutoBot ("startWithNpc", `isBot`) games are also `BattleGame`s between two ProxyRooms, where one side's players are bots (`PlayerCharacter.IsAutoBot`) driven by `BotCommand` (cmd 143, sent by Game.Server's `RingStation/VirtualGamePlayer.cs:389`).
- So in Fighting.Server these are dead code: `PVEGame`, `CheckPVEGameStateAction`, the AI directory, SimpleNpc/SimpleBoss, and the PVEGame branches in Living/commands (`Living.cs:1360-1366, 1460-1519`, `Cmd/MissionEventCommand.cs:11`, `PassDramaCommand.cs:11`, `TryAgainCommand.cs:13`).
- Type checks (`is PVEGame`, `is SimpleBoss`) still exist in shared code. Rust can model them as always false.

### 5.2 Classification legend
- **PVP**: needed for every PVP battle.
- **PVP-cond**: needed in PVP only when the feature is present: pets (PetEffects, 395 files), card sets, AutoBot, box drops.
- **both**: generic Living API, mostly used by PVE AI but reachable from PVP (bot/pet/spell).
- **PVE**: only PVEGame/NPC/boss/mission.
- **unused**: not referenced from Game.Logic or Fighting.Server.
- **infra**: non-simulation.

Notes:
- **CardEffect.** 11 of the 30 card-set effects act in PVP (`is PVPGame` checks): Ares, Divine, FiveGodSoldier2/5, FourArtifacts2/4, Happiness, LegendaryWeapon, Lucky, Pioneer, WeaponMaster. The other 19 are still **constructed and `Start`ed in PVP** by `Player.InitCardBuffer` (`Player.cs:1534+`), but they are gated on `PVEGame` and inert. Rust needs only empty shells for them, kept in the list in the same order.
- **Effects** (48 files): all PVP (equip gems, props, buffs). 27 of them draw from Stream B.
- **PetEffects:** CE 137 files, AE 176, PE 78. Only `AE1038` has a PVEGame branch. 40 AE and 5 PE files check `is PVPGame`. RNG users: CE1172, CE1173, AE1436, PE1137, PE1236, PE1237, PE1430, PE1431, PE1435.
- **Spells** (19 files): all PVP (props via `SpellMgr.ExecuteSpell` from `Player.UseItem` / PropUseCommand).

**Totals by class (lines / files):** PVP 20,703 / 175; PVP-cond 30,104 / 404 (PetEffects alone 27,634 / 391); both 245 / 10; PVE 6,242 / 61; unused 1,045 / 21; infra 51 / 1. Grand total 58,390 lines, 672 files.

Approximate weight inside the large PVP files:
- `PVEGame.cs` (2,304 lines) is fully dropped.
- `BaseGame.cs` (3,453) is roughly 60% PVP.
- `Living.cs` (2,296): Beat/RangeAttack/MoveTo/Jump/Fly/Fall-for-NPC and the PVEGame branches are PVE; the damage/effects/events core is PVP.
- `Player.cs` (2,971) is almost all PVP (some PVE mission events).

### 5.3 Every file in Game.Logic
| File | Lines | Class |
|---|---:|---|
| `AI/ABrain.cs` | 116 | PVE |
| `AI/AMissionControl.cs` | 116 | PVE |
| `AI/APVEGameControl.cs` | 40 | PVE |
| `AI/Game/SimplePVEGameControl.cs` | 7 | PVE |
| `AI/Mission/SimpleMissionControl.cs` | 7 | PVE |
| `AI/Npc/SimpleBrain.cs` | 7 | PVE |
| `AbstractGame.cs` | 150 | PVP |
| `Actions/BaseAction.cs` | 46 | PVP |
| `Actions/BotBuffItemsAction.cs` | 28 | unused |
| `Actions/BotShootAction.cs` | 49 | unused |
| `Actions/CallFunctionAction.cs` | 31 | both |
| `Actions/CheckPVEGameStateAction.cs` | 148 | PVE |
| `Actions/CheckPVPGameStateAction.cs` | 72 | PVP |
| `Actions/FightAchievementAction.cs` | 28 | PVP |
| `Actions/FocusAction.cs` | 24 | PVE |
| `Actions/FocusFreeAction.cs` | 25 | PVE |
| `Actions/GameShowCardAction.cs` | 33 | unused |
| `Actions/GhostMoveAction.cs` | 43 | PVP |
| `Actions/IAction.cs` | 9 | PVP |
| `Actions/LivingAddBloodAction .cs` | 24 | both |
| `Actions/LivingAfterHealAction.cs` | 24 | PVP |
| `Actions/LivingAfterShootedAction.cs` | 23 | PVP |
| `Actions/LivingAfterShootedFrozen.cs` | 19 | PVP |
| `Actions/LivingBeatAction.cs` | 50 | PVE |
| `Actions/LivingBeatDirectAction.cs` | 90 | PVE |
| `Actions/LivingBeforeShootedAction.cs` | 22 | PVP |
| `Actions/LivingBoltMoveAction.cs` | 26 | both |
| `Actions/LivingCallFunctionAction.cs` | 30 | both (BotCommand uses CallFuction) |
| `Actions/LivingChangeDirectionAction.cs` | 22 | both |
| `Actions/LivingCreateChildAction.cs` | 21 | unused |
| `Actions/LivingDelayEffectAction.cs` | 24 | PVP |
| `Actions/LivingDelayPetEffectAction.cs` | 24 | PVP-cond (pets) |
| `Actions/LivingDieAction.cs` | 23 | PVP |
| `Actions/LivingDieByBombAction.cs` | 22 | PVP |
| `Actions/LivingDirectSetXYAction.cs` | 25 | unused |
| `Actions/LivingFallingAction.cs` | 61 | PVP |
| `Actions/LivingFlyToAction.cs` | 63 | PVE |
| `Actions/LivingJumpAction.cs` | 56 | PVE |
| `Actions/LivingMoveToAction.cs` | 71 | PVE |
| `Actions/LivingMoveToAction2.cs` | 72 | unused |
| `Actions/LivingOffSealAction.cs` | 24 | both |
| `Actions/LivingPlayeMovieAction.cs` | 22 | both |
| `Actions/LivingRangeAttackingAction.cs` | 159 | PVE |
| `Actions/LivingRotateTurnAction.cs` | 28 | unused |
| `Actions/LivingSayAction.cs` | 25 | PVP (gem-effect chat bubble) |
| `Actions/LivingSealAction.cs` | 27 | both |
| `Actions/LivingShootAction.cs` | 79 | PVP-cond (Living.ShootPoint: BotCommand / pet skills; NPC shots in PVE) |
| `Actions/LivingUpdatePropertyAction.cs` | 25 | unused |
| `Actions/LivingWalkToAction.cs` | 62 | unused |
| `Actions/LockFocusAction.cs` | 19 | unused |
| `Actions/PhysicalObjDoAction.cs` | 25 | both |
| `Actions/PlayBackgroundSoundAction.cs` | 19 | unused |
| `Actions/PlaySoundAction.cs` | 19 | unused |
| `Actions/PlayerMoveAction.cs` | 43 | unused (only commented/unused ref) |
| `Actions/PlayerSpeedMultAction.cs` | 43 | PVP |
| `Actions/ProcessPacketAction.cs` | 57 | PVP |
| `Actions/RemovePlayerAction.cs` | 28 | PVP |
| `Actions/ShowBloodItem.cs` | 19 | unused |
| `Actions/WaitLivingAttackingAction.cs` | 35 | PVP |
| `Actions/WaitPlayerLoadingAction.cs` | 51 | PVP |
| `AddMoneyType.cs` | 51 | infra (rewards enum) |
| `BallConfigMgr.cs` | 82 | PVP (data: weapon->ball ids) |
| `BallMgr.cs` | 138 | PVP (data: BallInfo + bomb/*.bomb crater tiles) |
| `BaseGame.cs` | 3453 | PVP (~60%; FindRandom*/FindBombPlayerX/Shuffer/ClearAllNpc/m_tempBall/loading files are PVE) |
| `CardBuffMgr.cs` | 163 | PVP-cond (card sets) |
| `CardEffect/AbstractCardEffect.cs` | 72 | PVP |
| `CardEffect/BaseCardEffect.cs` | 59 | PVP |
| `CardEffect/CardEffectInfo.cs` | 7 | PVP |
| `CardEffect/CardEffectList.cs` | 181 | PVP |
| `CardEffect/Effects/AntCaveEffect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/AresEffect.cs` | 60 | PVP |
| `CardEffect/Effects/DivineEffect.cs` | 60 | PVP |
| `CardEffect/Effects/EvilTribe3Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/EvilTribe5Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/FiveGodSoldier2Effect.cs` | 71 | PVP |
| `CardEffect/Effects/FiveGodSoldier5Effect.cs` | 82 | PVP |
| `CardEffect/Effects/FourArtifacts2Effect.cs` | 60 | PVP |
| `CardEffect/Effects/FourArtifacts4Effect.cs` | 66 | PVP |
| `CardEffect/Effects/Goblin2Effect.cs` | 55 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/Goblin4Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/Goblin5Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluKingdom2Effect.cs` | 52 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluKingdom4Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting2Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting4Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/GuluSportsMeeting5Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/HappinessEffect.cs` | 60 | PVP |
| `CardEffect/Effects/LegendaryWeaponEffect.cs` | 66 | PVP |
| `CardEffect/Effects/LuckyEffect.cs` | 66 | PVP |
| `CardEffect/Effects/PioneerEffect.cs` | 60 | PVP |
| `CardEffect/Effects/RunRunChicken2Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/RunRunChicken4Effect.cs` | 56 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/ShadowDevil2Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/ShadowDevil4Effect.cs` | 54 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/TimeVortex3Effect.cs` | 66 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/TimeVortex5Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WarriorsArena3Effect.cs` | 60 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WarriorsArena5Effect.cs` | 67 | PVE (attached in PVP by Player.InitCardBuffer but inert: gated on PVEGame) |
| `CardEffect/Effects/WeaponMasterEffect.cs` | 66 | PVP |
| `CardEffect/eCardEffectType.cs` | 36 | PVP |
| `Cmd/BossTakeCardCommand.cs` | 25 | PVE (130) |
| `Cmd/BotCommand.cs` | 277 | PVP-cond (143 AutoBot) |
| `Cmd/CommandMgr.cs` | 56 | PVP |
| `Cmd/DirectionCommand.cs` | 15 | PVP (7) |
| `Cmd/FireCommand.cs` | 85 | PVP (2) |
| `Cmd/FireTagCommand.cs` | 24 | PVP (96) |
| `Cmd/FlyCommand.cs` | 17 | PVP (40) |
| `Cmd/GameCommandAttribute.cs` | 21 | PVP |
| `Cmd/GameTrusteeshipCommand.cs` | 25 | PVP (149) |
| `Cmd/GeneralCommand.cs` | 14 | both (99) |
| `Cmd/ICommandHandler.cs` | 10 | PVP |
| `Cmd/LoadCommand.cs` | 27 | PVP |
| `Cmd/MissionEventCommand.cs` | 17 | PVE |
| `Cmd/MissionPrepareCommand.cs` | 22 | PVE |
| `Cmd/MissionStartCommand.cs` | 17 | PVE (no [GameCommand] attr: never registered) |
| `Cmd/MoveStartCommand.cs` | 40 | PVP |
| `Cmd/MoveStopCommand.cs` | 13 | PVP (10) |
| `Cmd/PassDramaCommand.cs` | 19 | PVE |
| `Cmd/PaymentTakeCardCommand.cs` | 47 | PVP (114 post-game) |
| `Cmd/PetKillCommand.cs` | 19 | PVP-cond (144 pets) |
| `Cmd/PickCommand.cs` | 14 | PVP (49 box pick) |
| `Cmd/PropUseCommand.cs` | 141 | PVP (32) |
| `Cmd/SecondWeaponCommand.cs` | 18 | PVP (84) |
| `Cmd/SelectObjectCommand.cs` | 15 | PVE (138; BaseGame.SelectObject is empty) |
| `Cmd/SetGhostTargetCommand.cs` | 18 | PVP (54) |
| `Cmd/SkipNextCommandP.cs` | 18 | PVP (12) |
| `Cmd/StuntCommand.cs` | 18 | PVP (15) |
| `Cmd/SuicideCommand.cs` | 20 | PVP (17) |
| `Cmd/TakeCardCommand.cs` | 25 | PVP (98 post-game) |
| `Cmd/TransmissionGateCommand.cs` | 18 | PVE |
| `Cmd/TryAgainCommand.cs` | 98 | PVE |
| `Cmd/UpdatePlayStep.cs` | 19 | PVE (25) |
| `Cmd/WannaLeadCommand.cs` | 13 | PVE (97) |
| `DropInfoMgr.cs` | 50 | PVP-cond (box drops) |
| `DropInventory.cs` | 504 | PVP-cond (BoxDrop L51 + CardDrop L67 + helpers; rest PVE/quests) |
| `Effects/AbstractEffect.cs` | 57 | PVP |
| `Effects/AddAgilityEffect.cs` | 57 | PVP |
| `Effects/AddAttackEffect.cs` | 68 | PVP |
| `Effects/AddBloodEffect.cs` | 54 | PVP |
| `Effects/AddBloodTurnEffect.cs` | 52 | PVP |
| `Effects/AddBombEquipEffect.cs` | 68 | PVP |
| `Effects/AddDamageEffect.cs` | 72 | PVP |
| `Effects/AddDamageTurnEffect.cs` | 67 | PVP |
| `Effects/AddDanderEquipEffect.cs` | 58 | PVP |
| `Effects/AddDefenceEffect.cs` | 61 | PVP |
| `Effects/AddGuardEquipEffect.cs` | 66 | PVP |
| `Effects/AddGuardTurnEffect.cs` | 66 | PVP |
| `Effects/AddLuckyEffect.cs` | 69 | PVP |
| `Effects/AddTargetEffect.cs` | 32 | PVP |
| `Effects/AddTurnEquipEffect.cs` | 116 | PVP |
| `Effects/ArmorPiercerEquipEffect.cs` | 63 | PVP |
| `Effects/AssimilateBloodEffect.cs` | 66 | PVP |
| `Effects/AssimilateDamageEffect.cs` | 67 | PVP |
| `Effects/AtomBombEquipEffect.cs` | 51 | PVP |
| `Effects/AvoidDamageEffect.cs` | 55 | PVP |
| `Effects/BasePlayerEffect.cs` | 45 | PVP |
| `Effects/ContinueReduceBlood.cs` | 63 | PVP |
| `Effects/ContinueReduceBloodEffect.cs` | 66 | PVP |
| `Effects/ContinueReduceBloodEquipEffect.cs` | 64 | PVP |
| `Effects/ContinueReduceDamageEffect.cs` | 55 | PVP |
| `Effects/ContinueReduceDamageEquipEffect.cs` | 64 | PVP |
| `Effects/ContinueReduceGreenBloodEffect.cs` | 69 | PVP |
| `Effects/DamageEffect.cs` | 45 | PVP |
| `Effects/EffectList.cs` | 169 | PVP |
| `Effects/FatalEffect.cs` | 111 | PVP |
| `Effects/GuardEffect.cs` | 45 | PVP |
| `Effects/HideEffect.cs` | 45 | PVP |
| `Effects/IceFronzeEffect.cs` | 45 | PVP |
| `Effects/IceFronzeEquipEffect.cs` | 54 | PVP |
| `Effects/InvinciblyEffect.cs` | 43 | PVP |
| `Effects/LockDirectionEffect.cs` | 45 | PVP |
| `Effects/LockDirectionEquipEffect.cs` | 64 | PVP |
| `Effects/MakeCriticalEffect.cs` | 63 | PVP |
| `Effects/NoHoleEffect.cs` | 47 | PVP |
| `Effects/NoHoleEquipEffect.cs` | 70 | PVP |
| `Effects/Phongan.cs` | 61 | PVP |
| `Effects/RecoverBloodEffect.cs` | 60 | PVP |
| `Effects/ReduceDamageEffect.cs` | 59 | PVP |
| `Effects/ReduceStrengthEffect.cs` | 58 | PVP |
| `Effects/ReduceStrengthEquipEffect.cs` | 64 | PVP |
| `Effects/ReflexDamageEquipEffect.cs` | 61 | PVP |
| `Effects/SealEffect.cs` | 45 | PVP |
| `Effects/SealEquipEffect.cs` | 64 | PVP |
| `ExerciseMgr.cs` | 335 | unused |
| `FightBufferInfo.cs` | 271 | PVP |
| `GameEventHandle.cs` | 4 | PVP |
| `IGamePlayer.cs` | 177 | PVP |
| `Living.cs` | 2296 | PVP (Beat/RangeAttack/MoveTo/Jump/Fly/PVEGame branches are PVE) |
| `LivingConfig.cs` | 352 | PVE |
| `LoadingFileInfo.cs` | 18 | PVE |
| `LuaMgr.cs` | 45 | unused |
| `MacroDropInfo.cs` | 17 | PVP-cond |
| `MapMgr.cs` | 351 | PVP (map load, GetMapIndex, GetMapRandomPos) |
| `MapPoint.cs` | 36 | PVP |
| `MissionInfoMgr.cs` | 69 | PVE |
| `NPCInfoMgr.cs` | 69 | PVE |
| `NpcStatementsMgr.cs` | 90 | PVE |
| `PVEGame.cs` | 2304 | PVE |
| `PVPGame.cs` | 902 | PVP |
| `PetEffects/AbstractPetEffect.cs` | 79 | PVP-cond (pets) |
| `PetEffects/BasePetEffect.cs` | 45 | PVP-cond (pets) |
| `PetEffects/PetEffectInfo.cs` | 359 | PVP-cond (pets) |
| `PetEffects/PetEffectList.cs` | 188 | PVP-cond (pets) |
| `PetMgr.cs` | 666 | PVP-cond (FindPetSkill/Element/Config/FightProperty; adopt/create pet = unused) |
| `Phy/Actions/ActionType.cs` | 26 | PVP |
| `Phy/Actions/BombAction.cs` | 31 | PVP |
| `Phy/Actions/PetAction.cs` | 31 | unused |
| `Phy/Actions/PetActionType.cs` | 20 | PVP |
| `Phy/Maps/Map.cs` | 604 | PVP |
| `Phy/Maps/Tile.cs` | 329 | PVP |
| `Phy/Maths/EulerVector.cs` | 43 | PVP |
| `Phy/Maths/PointHelper.cs` | 44 | PVP |
| `Phy/Object/Ball.cs` | 28 | PVE |
| `Phy/Object/Board.cs` | 112 | unused |
| `Phy/Object/BombObject.cs` | 183 | PVP |
| `Phy/Object/BombType.cs` | 11 | PVP |
| `Phy/Object/Box.cs` | 67 | PVP |
| `Phy/Object/CanShootInfo.cs` | 24 | unused |
| `Phy/Object/Layer.cs` | 20 | PVE |
| `Phy/Object/LayerTop.cs` | 12 | PVE |
| `Phy/Object/LivingCallBack.cs` | 4 | PVP |
| `Phy/Object/LivingCallBackHandle.cs` | 5 | PVP |
| `Phy/Object/LivingEventHandle.cs` | 4 | PVP |
| `Phy/Object/LivingTakedDamageEventHandle.cs` | 4 | PVP |
| `Phy/Object/PhysicalObj.cs` | 204 | PVP |
| `Phy/Object/Physics.cs` | 200 | PVP |
| `Phy/Object/Player.cs` | 2971 | PVP |
| `Phy/Object/PlayerEventHandle.cs` | 4 | PVP |
| `Phy/Object/PlayerMissionEventHandle.cs` | 6 | PVE |
| `Phy/Object/PlayerSecondWeaponEventHandle.cs` | 4 | PVP |
| `Phy/Object/SimpleBomb.cs` | 598 | PVP |
| `Phy/Object/SimpleBoss.cs` | 449 | PVE |
| `Phy/Object/SimpleNpc.cs` | 267 | PVE |
| `Phy/Object/SimpleWingBoss.cs` | 21 | PVE |
| `Phy/Object/TransmissionGate.cs` | 12 | PVE |
| `Phy/Object/TurnedLiving.cs` | 196 | PVP |
| `Phy/Object/TurnedLivingEventHandle.cs` | 4 | PVP |
| `PlayerConfig.cs` | 32 | PVP |
| `PropItemMgr.cs` | 182 | PVP (prop bag for PropUseCommand) |
| `Protocol/eFightPackageType.cs` | 55 | PVP |
| `PveInfoMgr.cs` | 125 | PVE |
| `Spells/FightingSpell/ABombSpell.cs` | 21 | PVP |
| `Spells/FightingSpell/AddAttackSpell.cs` | 55 | PVP |
| `Spells/FightingSpell/AddBallSpell.cs` | 37 | PVP |
| `Spells/FightingSpell/AddWoudSpell.cs` | 14 | PVP |
| `Spells/FightingSpell/AttackUpSpell.cs` | 14 | PVP |
| `Spells/FightingSpell/BreachDefenceSpell.cs` | 24 | PVP |
| `Spells/FightingSpell/NoHoleSpell.cs` | 22 | PVP |
| `Spells/FightingSpell/SealSpell.cs` | 22 | PVP |
| `Spells/FightingSpell/ShootStraightSpell.cs` | 23 | PVP |
| `Spells/ISpellHandler.cs` | 10 | PVP |
| `Spells/NormalSpell/AddLifeSpell.cs` | 43 | PVP |
| `Spells/NormalSpell/BeckonSpell.cs` | 13 | PVP |
| `Spells/NormalSpell/CarrySpell.cs` | 21 | PVP |
| `Spells/NormalSpell/FrostSpell.cs` | 21 | PVP |
| `Spells/NormalSpell/HideSpell.cs` | 39 | PVP |
| `Spells/NormalSpell/VaneSpell.cs` | 14 | PVP |
| `Spells/SpellAttibute.cs` | 14 | PVP |
| `Spells/SpellMgr.cs` | 70 | PVP |
| `Spells/eSpellType.cs` | 23 | PVP |
| `TickHelper.cs` | 14 | PVP |
| `WindMgr.cs` | 331 | PVP (wind id/pic table; vane PNGs cosmetic) |
| `eBattleRemoveMoneyType.cs` | 9 | PVP (enum) |
| `eEffectType.cs` | 54 | PVP (enum) |
| `eFightAchievementType.cs` | 13 | PVP (enum) |
| `eGameState.cs` | 20 | PVP (enum) |
| `eGameType.cs` | 33 | PVP (enum) |
| `eHardLevel.cs` | 11 | PVE |
| `eLevelLimits.cs` | 9 | PVE |
| `eLivingPictureType.cs` | 27 | unused |
| `eLivingType.cs` | 13 | PVP (enum) |
| `eMap.cs` | 9 | unused |
| `eMapType.cs` | 9 | PVP (enum) |
| `eMirariType.cs` | 24 | PVP (enum) |
| `ePackageType.cs` | 12 | PVP (enum) |
| `ePackageTypeLogic.cs` | 11 | PVP (enum) |
| `ePetEffectType.cs` | 408 | PVP (enum) |
| `eRoomType.cs` | 34 | PVP (enum) |
| `eTankCmdType.cs` | 129 | PVP (enum) |
| `eTeamType.cs` | 6 | PVP (enum) |
| `eWeaponType.cs` | 10 | PVP (enum) |
| `PetEffects/ContinueElement/*` (137 files) | 10449 | PVP-cond (pets) -- per-file list below |
| `PetEffects/Element/Actives/*` (176 files) | 12032 | PVP-cond (pets) -- per-file list below |
| `PetEffects/Element/Passives/*` (78 files) | 5153 | PVP-cond (pets) -- per-file list below |

**`PetEffects/ContinueElement/`** (137 files, 10449 lines): CE 56, CE1017 74, CE1021 72, CE1022 75, CE1023 75, CE1024 75, CE1025 76, CE1038 71, CE1040 75, CE1041 75, CE1042 74, CE1067 90, CE1068 90, CE1092 75, CE1093 75, CE1094 74, CE1095 74, CE1096 74, CE1097 74, CE1098 75, CE1099 74, CE1100 74, CE1101 75, CE1117 76, CE1136 68, CE1150 86, CE1151 86, CE1152 86, CE1153 76, CE1154 77, CE1155 79, CE1156 79, CE1161 64, CE1162 64, CE1170 86, CE1171 86, CE1172 81, CE1173 81, CE1174 69, CE1175 69, CE1176 86, CE1177 86, CE1178 75, CE1179 75, CE1180 75, CE1181 78, CE1182 79, CE1183 78, CE1184 69, CE1185 69, CE1186 71, CE1187 70, CE1194 75, CE1195 75, CE1196 75, CE1197 76, CE1198 76, CE1199 76, CE1201 86, CE1202 85, CE1203 85, CE1204 85, CE1205 85, CE1206 85, CE1207 85, CE1208 64, CE1209 64, CE1210 83, CE1211 82, CE1212 69, CE1213 69, CE1220 75, CE1221 74, CE1222 74, CE1228 84, CE1229 84, CE1230 68, CE1231 79, CE1235 68, CE1238 77, CE1239 78, CE1240 78, CE1243 81, CE1244 81, CE1246 80, CE1247 80, CE1248 79, CE1249 80, CE1250 80, CE1254 86, CE1255 86, CE1256 86, CE1257 75, CE1258 75, CE1259 73, CE1260 73, CE1266 65, CE1270 80, CE1271 80, CE1281 74, CE1282 75, CE1283 75, CE1287 72, CE1300 70, CE1301 70, CE1304 65, CE1305 65, CE1310 78, CE1331 75, CE1332 75, CE1333 75, CE1334 76, CE1335 75, CE1336 68, CE1337 68, CE1358 76, CE1359 75, CE1360 76, CE1361 84, CE1362 84, CE1363 84, CE1366 75, CE1367 76, CE1368 64, CE1369 71, CE1426 83, CE1432 74, CE1433 74, CE1439 76, CE1440 76, CE1441 75, CE1445 77, CE1446 77, CE1455 87, CE1456 87, CE1459 68, CE1460 69

**`PetEffects/Element/Actives/`** (176 files, 12032 lines): AE 62, AE1017 62, AE1021 62, AE1022 80, AE1023 80, AE1024 80, AE1025 80, AE1036 73, AE1038 63, AE1039 73, AE1040 62, AE1041 62, AE1042 62, AE1056 68, AE1057 68, AE1067 62, AE1068 62, AE1082 63, AE1092 67, AE1093 67, AE1094 67, AE1095 67, AE1096 67, AE1097 67, AE1098 67, AE1099 67, AE1100 68, AE1101 68, AE1117 62, AE1125 73, AE1126 73, AE1127 73, AE1133 73, AE1134 73, AE1136 62, AE1138 73, AE1150 71, AE1151 71, AE1152 71, AE1153 61, AE1154 61, AE1155 61, AE1156 61, AE1161 74, AE1162 74, AE1170 66, AE1171 66, AE1172 61, AE1173 61, AE1174 61, AE1175 61, AE1176 66, AE1177 66, AE1178 62, AE1179 62, AE1180 62, AE1181 89, AE1182 88, AE1183 88, AE1184 62, AE1185 62, AE1186 61, AE1187 61, AE1189 89, AE1194 61, AE1195 61, AE1196 61, AE1197 61, AE1198 62, AE1199 62, AE1201 70, AE1202 70, AE1203 70, AE1204 67, AE1205 67, AE1206 67, AE1207 67, AE1208 68, AE1209 68, AE1210 61, AE1211 61, AE1212 63, AE1213 63, AE1220 67, AE1221 67, AE1222 96, AE1224 69, AE1225 69, AE1226 69, AE1227 69, AE1228 61, AE1229 61, AE1230 62, AE1231 62, AE1238 62, AE1239 62, AE1240 62, AE1243 61, AE1244 61, AE1246 62, AE1247 62, AE1248 62, AE1249 62, AE1250 61, AE1254 70, AE1255 70, AE1256 70, AE1257 67, AE1258 68, AE1259 67, AE1260 66, AE1266 78, AE1267 79, AE1268 81, AE1269 81, AE1270 79, AE1271 79, AE1280 62, AE1281 61, AE1282 61, AE1283 61, AE1288 64, AE1310 62, AE1311 62, AE1323 72, AE1324 72, AE1328 73, AE1329 73, AE1330 73, AE1331 63, AE1332 63, AE1333 63, AE1334 63, AE1335 63, AE1336 63, AE1337 63, AE1339 81, AE1342 66, AE1343 66, AE1344 66, AE1345 66, AE1346 66, AE1347 66, AE1349 89, AE1350 87, AE1358 62, AE1359 62, AE1360 62, AE1361 62, AE1362 62, AE1363 62, AE1364 72, AE1365 72, AE1366 69, AE1367 68, AE1374 69, AE1375 69, AE1418 73, AE1419 73, AE1420 73, AE1421 77, AE1426 66, AE1427 66, AE1432 69, AE1433 66, AE1436 225, AE1439 62, AE1440 62, AE1441 62, AE1442 72, AE1443 74, AE1444 74, AE1445 62, AE1446 62, AE1455 61, AE1456 61

**`PetEffects/Element/Passives/`** (78 files, 5153 lines): PE 57, PE1074 64, PE1075 64, PE1078 65, PE1079 65, PE1107 64, PE1110 62, PE1122 66, PE1123 65, PE1124 65, PE1137 68, PE1139 65, PE1149 65, PE1163 65, PE1164 65, PE1165 64, PE1166 64, PE1190 64, PE1191 64, PE1192 69, PE1193 69, PE1200 61, PE1214 63, PE1215 63, PE1216 56, PE1217 57, PE1223 57, PE1236 70, PE1237 70, PE1241 63, PE1242 63, PE1253 57, PE1261 61, PE1262 61, PE1263 57, PE1264 69, PE1265 69, PE1278 70, PE1279 70, PE1300 70, PE1301 70, PE1304 70, PE1305 70, PE1306 64, PE1307 66, PE1322 62, PE1325 65, PE1326 65, PE1327 65, PE1340 79, PE1341 79, PE1351 58, PE1352 65, PE1355 81, PE1357 80, PE1368 68, PE1369 68, PE1372 77, PE1373 77, PE1376 64, PE1422 68, PE1423 68, PE1424 68, PE1425 68, PE1428 58, PE1429 58, PE1430 61, PE1431 61, PE1435 83, PE1438 66, PE1449 64, PE1450 64, PE1451 64, PE1452 64, PE1457 57, PE1459 78, PE1460 78, PE2438 66

**Totals by class (lines / files):** PVE: 6242 / 61; PVP: 20703 / 175; PVP-cond: 30104 / 404; both: 245 / 10; infra: 51 / 1; unused: 1045 / 21

Grand total: 58390 lines, 672 files.
