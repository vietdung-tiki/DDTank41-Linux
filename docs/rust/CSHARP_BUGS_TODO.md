# C# bugs found during the Rust port (fix after the port)

While porting, the Rust Road copies the C# behaviour, bugs included, so the C#-vs-Rust diffs stay
clean. This file lists the bugs found on the way. Once the port is done, fix them in Rust; also fix
them in C# while it still runs in production.

Each entry: where, what goes wrong, the proposed fix. Add new ones as they turn up (newest phase last).

Severity: **exploit** (players can gain something), **bug** (wrong result), **crash** (exception or
hang in C#; Rust already guards it), **data** (DB / SQL issue).

## Exploits

- [ ] **LittleGame ReportScore (166/64) trusts the client's score**: `Player.AddScore(value)` with any positive value the client sends, for any bogu it is catching. Fix: use the bogu's Score.
- [ ] **Lucky star TURN_COMPLETE can be repeated** (87 cmd 34, `ChickenBoxHandler` / `actives.rs`).
  - Nothing clears `Award` after the reward, so a client that resends 34 gets the last award again each time.
  - Fix: take the award (set `Award = null`) when it is given; ignore 34 without a pending award.
- [ ] **Chicken box card marked selected before the money check** (87 cmd 13).
  - `IsSelected` / `IsBinds` are set before `MoneyDirect`. Without enough money the card stays selected and the player gets nothing for it.
  - Not an exploit for the player, but they lose the card. Fix: set the flags after the payment succeeds.
- [ ] **Labyrinth speed-up is free under a minute** (131 / 4 SPEEDED_UP_CLEAN_OUT). The price is `WarriorFamRaidPricePerMin * (currentRemainTime / 60)`, and `MoneyDirect(0)` succeeds.
  - A CLEAN_OUT sent without REQUEST_UPDATE first keeps remainTime at 0, so every floor left is awarded at once for the gift token price alone.
  - After a finished clean-out (currentFloor = myProgress), CLEAN_OUT + SPEEDED_UP awards the last floor again each time.
  - Fix: compute the remaining time on CLEAN_OUT, round the minutes up, refuse when no floor is left.
- [ ] **Labyrinth CLEAN_OUT charges again while a clean-out runs** (131 / 3). Nothing checks `isCleanOut`; the timer restarts. Fix: refuse when already cleaning out.
- [ ] **Free card from CardDataHandler cmd 1** (216 / 1 `place`). It adds a card 314101 (Count -1) at any empty place, equipped slots included, with nothing paid. Equipped, it adds the template's stats. Fix: drop cmd 1 (or check what the client means by it).
- [ ] **Free pet exp from a non-store bag** (68/4 FeedPet). The food is read from the client's bag type, but `StoreBag.RemoveCountFromStack(item, n)` only removes it when the item really is in the store bag (12). Food in another bag gives its exp and hunger and is never used up. Fix: remove from the item's own bag.
- [ ] **EquipSkillPet accepts any skill id** (68/7). The id is only checked against the other equipped slots, not against the pet's Skill list. Fix: require the skill to be in `pet.Skill`.
- [ ] **EatPet type 1 trusts the client's template id and counts pets several times** (68/33). The points use the `templateID` from the packet (so any star level), and `UpGrade` runs once per pet with the running total, so the first pets count again for each later one. Fix: use the pet's own TemplateID and add each pet's points once.
- [ ] **RefreshPet takes two free-refresh items** (68/5). `PropBag.RemoveTemplate(id, 1)` and then `player.RemoveTemplate(id, 1)`. Fix: remove one.
- [ ] **Plant without a seed** (81/2 GrowFields). The field is planted from the client's template id; `FarmBag.RemoveTemplate(id, 1)` runs afterwards and its failure is ignored. Any template with Property4 can be planted for free, over a growing crop too. Fix: remove the seed first and require an empty field.
- [ ] **Farm helper paid twice, and its harvest is set by the client** (81/9 HelperSwitchField). `MoneyDirect(num4)` runs before the `num3 == -1` check, so a gift-token payment (`-2`) also takes the Money; the seeds come from `RemoveTemplate(seed, haveCount)` whose failure is ignored; `getCount` (the crops mailed when the helper stops) comes from the packet. Fix: pick the currency first, require the seeds, derive the crop count server-side.
- [ ] **PayField trusts the client's rent time** (81/6). Any `payFieldTime` that is not the month value is charged the week price; the field ids are not range-checked (IndexOutOfRangeException after the money is taken). Fix: accept only the two configured times and check the ids before paying.
- [ ] **FarmGropFastforward charges every planted field for one** (81/18). The cost is FastGrowNeedMoney x all planted fields even when only `fieldId` is sped up; an out-of-range `fieldId` throws after the payment. Fix: charge 1 field when `isAllField` is false and check the id first.
- [ ] **BuyPetExpItem with isBand pays nothing when Money is short** (68/19). `MoneyDirect(n, IsAntiMult: true)` checks Money + MoneyLock but `RemoveMoney(n, true, ...)` only takes Money, and returns 0 without failing the purchase. Fix: check Money alone when IsAntiMult.
- [ ] **WorldBoss BUFF_BUY charges twice** (102/38). `MoneyDirect(30)` already removes the money, then `RemoveMoney(30)` takes it again (60 per buy). Fix: drop the second call.
- [ ] **WorldBoss money buffers grow without paying for their strength** (402/403, `WorldBoss*_MoneyBuffBuffer.Start`). FightBuffs holds the buffer's own BufferInfo, so each later buy adds its Value to the saved buffer (ValidCount up to 20); the stacked buffer is saved and loaded at the next login, but only the ValidDate of the latest buy counts. Fix: keep the fight copy separate (or reset Value with ValidDate).

## Bugs

- [ ] **LittleGame RemoveAllBogu skips bogu 1000000000** (`Key > 1000000000`): the first bogu of a session is never respawned, and boguCount is reset to 0 while it is still there (RemoveBogu can push it negative). Fix: `>=`.
- [ ] **LittleGame: a removed bogu keeps its timers**: m_moverTimer is never disposed (moves of dead bogus until the GC collects them; Rust stops it), and the catching timer still fires Escaping 10 s later, broadcasting a "livingUnInhale"/move for a bogu no longer in the world (Rust keeps this).
- [ ] **LittleGame LeaveWorld / Close without being in the world**: RemovePlayer always does `playerCount -= 1`, so a second leave makes it negative (bogus keep moving with nobody inside).
- [ ] **LittleGame EnterWorld twice** subscribes Actions_DidEnqueue twice before ScenariObjects.Add throws: every action is then sent twice and the second dequeue throws on an empty queue.
- [ ] **LittleGame SendLoadComplete** writes every player's actions with the requester's Direction / IsBack.
- [ ] **LittleGame Escaping disposes only the latest catching timer**: two catches within 10 s make the first timer's Escaping cancel the second.
- [ ] **Lucky star coin given as an item** (87 cmd 34). TURN_COMPLETE compares `template.CategoryID` with `coinTemplateID` (201193) instead of `TemplateID`, so the coin is also added to the bag as item 201193. Fix: compare `TemplateID`.
- [ ] **Chick activation level award 8** (84 / 2 / GETAWARD type 12). `qualityArr` holds 10000 instead of 10008, so the level-50 award finds no rows. The bit is still set, so the award is lost. Fix: 10008.
- [ ] **Chick activation day checks use the day of the month** (`EveryDay.Day < DateTime.Now.Day`, same for AfterThreeDays). On the 1st of a month, a claim made on the 31st of the previous month blocks the award (31 < 1 is false). Fix: compare dates.
- [ ] **MoneyDirect with Money and MoneyLock both needed** (`GamePlayer.MoneyDirect` → `RemoveMoney`). The check uses `Money + MoneyLock`, but `RemoveMoney` takes the value from one of them only. When neither covers it alone, nothing is removed and MoneyDirect still returns true. Fix: take from MoneyLock first, then the rest from Money.
- [ ] **VIP box arguments shifted** (13 DailyAward case 3). The handler passes (gold, point, giftToken, medal, exp) to the (gold, point, giftToken, exp, honor) overload, so 11107 counts as medals and exp / honor are mixed up. Fix: pass the arguments in the right order.
- [ ] **RemoveBuffer leaves the type in `m_bufferInfos`** (`BufferList`). A later Start of that type sends 185 but adds nothing. Fix: remove the type from the dictionary too.
- [ ] **Compose consumes the slot-0 item even if it is not a luck stone** (58).
- [ ] **ClearStoreBag mails only the first 5 items** (122 / login, `PlayerInventory.SendAllItemsToMail` `i*5+j` indexing). The other items are lost. Fix: correct the index.
- [ ] **SP_ActiveSystem_Add does not insert UserID.** The new Sys_Active_System_Data row has UserID 0 until the next save updates it by ID. Fix: insert UserID.
- [ ] **GameMonsterCondition never counts in PvP.** AfterKillingLiving (fight 40) passes the player's own id. Check whether that is intended.
- [ ] **PassConsortiaApplyUsers cast** (128/1). `(bool)@tempSex` throws InvalidCastException because p_tempSex is INT in the MariaDB procedure. So Sex, Right, consortiaRepute and LoginName go out as false / 0 / 0 / "". Fix: read it as int, or change the procedure.
- [ ] **The double reward item 11916 is used on every labyrinth floor** (`PlayerActives.method_1`, `GamePlayer.UpdateLabyrinth`). `GetItemByTemplateID(0, 11916) == null || !RemoveTemplate(11916, 1)` removes one whenever the player has it, even with the double reward off. Fix: only take it when `isDoubleAward`.
- [ ] **The clean-out timer is never stopped at logout** (`PlayerActives._labyrinthTimer`). It keeps ticking on the unloaded GamePlayer; its rewards are never saved. The Rust timer ends with the client. Fix: StopLabyrinthTimer in Quit (and save the progress).
- [ ] **Speed-hack check can ban a normal client** (300 `baoltfunction`). TimeCheckHack is set at login, so a client whose first 300 arrives less than 4:45 after login (its timer started before a reconnect, for example) gets a 20-minute ban and a server-wide notice. Fix: ignore the first check after login, or count several early checks before banning.
- [ ] **Gift charm lost for an online receiver when the mail fails** (221). SP_Users_UpdateCharmGP adds charmGP in the DB, but the online receiver's `charmGP` is only raised when SendMail succeeds, and their next save writes the old value. Fix: update the in-memory value whatever the mail result (or send the mail first).
- [ ] **CardDataHandler early returns never commit** (216). `BeginChanges` runs first; `return 0` for cmd 0 with slot == place >= 5, cmd 2 with a bad count or template, cmd 3 with slot < 5 skips `CommitChanges`. The bag's change counter stays raised, so no card change sends 216 again until the next login (checked in `run-card.sh`). Fix: try/finally around the switch.
- [ ] **Card box cmd 2 uses the whole stack** (216 / 2 `slot, count`). `count` is only validated; `RemoveCountFromStack(item, item.Count)` takes every box. Fix: use `count`.
- [ ] **Card level-up spends cards before the info check** (216 / 3). When `CardMgr.GetCardUpdateInfo` has no row, the cards and the GP of that step are already taken. Fix: check first.
- [ ] **MissionEquipCard achievements (83-87, 91-93, 95) almost never count.** `SuitCardEquip(0, 4, id)` searches slots 0-3 only, and `MissionEquipCard()` adds 1 per equipped card whatever its level (at most 5), compared with 3/6/9/12. Only the 3-card set 83 (314101-314103 in slots 0-3, exactly 3 cards equipped) can reach 1. Fix: search slots 0-4, count by level ranges as the code seems to intend.
- [ ] **Cards lost when the card bag is full** (`CardInventory.AddCard`: AddCardTo fails silently). 204 removes the caddy items anyway. Fix: check for room first, or mail the cards.

- [ ] **SendPetInfo has no skill count** (68/1 for UpdatePet). SendUpdateUserPet writes `skills.Length` before the skill pairs; SendPetInfo writes the pairs only, so the client reads the rest of the pet shifted. Fix: write the count.
- [ ] **Stage-2 pets evolve at any level** (`PetMgr.UpdateEvolution`). A TemplateID ending in 2 always goes to +1 on a level-up, even below EvolutionLevel2. Fix: check `lv >= EvolutionLevel2`.
- [ ] **PetRisingStar removes the wrong count** (68/22). At the threshold it removes `(exp - needExp) / Property2` stones, the part that is not needed, instead of `needExp / Property2`; when that is 0 the removal fails and the pet never rises. Fix: remove the needed count.
- [ ] **UpdateUserPet / UpdateEatPets never clear IsDirty**, so every save rewrites every pet and the eat-pets row. Harmless but wasteful. Fix: clear it after a good update.
- [ ] **ReleasePet / AdoptPet on a missing pet** (68/8 / 68/6): ReleasePet still says Msg19 and saves; AdoptPet with an index past the list throws (NullReferenceException) after the checks. Fix: check the slot.
- [ ] **RenamePet / EquipSkillPet with a place outside 0-19** throw IndexOutOfRangeException; RenamePet has already taken the money. Fix: check the place first.
- [ ] **Friends can only steal growing crops** (81/4 GainFriendFields): `if (GetOtherFieldAt(fieldId).isDig()) return false;` has the test the wrong way round, so ripe fields are refused and unripe ones lose a crop. Fix: `!isDig()`.
- [ ] **Farm daily reset never runs** (`Farm.ResetFarmProp` in LoadFromDatabase's new-day block): the farm is loaded later (LoadFarmLand), so `m_farm` is null and isArrange / buyExpRemainNum (pet food purchases, 68/19) never reset. Fix: reset after LoadFarmLand, and on the day change while online.
- [ ] **HelperPayField takes the money and extends nothing** (81/8): it answers with a new blank UserFarmInfo carrying only AutoValidDate; the player's farm is not touched. Fix: add the time to the farm.
- [ ] **The farm helper's crop count grows with time past the end** (CropHelperSwitchField): `num = AutoValidDate*60 - elapsedMs` mixes minutes-ish units with milliseconds, so `(1 - num/num2) * KillCropId / 1000` jumps in steps; it is capped at KillCropId. Fix: compute the elapsed fraction in one unit.
- [ ] **EnterFarm's daily adopt refresh gives the four starter pets again** (81/1): the LastRefreshPet branch calls CreateFirstAdoptList, not CreateAdoptList. Fix: use CreateAdoptList.
- [ ] **UpdateFarm / UpdateFields never clear IsDirty** (as pets): every save rewrites the farm and its fields. Fix: clear after a good update.
- [ ] **PlayerFarmInventory.AddFieldTo / AddOtherFieldTo always return false** (they store the field, then test the slot they just filled), so PlayerFarm's FarmID fix-up never runs. Harmless today. Fix: test before storing.
- [ ] **A visitor keeps getting the owner's farm updates after leaving** (ViFarms is never cleared and the check is `visitor.Farm.Status == visitor.ID`, true in any friend's farm). Fix: remove the visitor on ExitFarm / another farm, or compare with the visited farm id.
- [ ] **WorldBoss Status 3 without a room throws** (102/36): `Player.CurrentRoom.Game` with CurrentRoom null. The status packet has gone out, but States is not set and Center hears nothing. Fix: `CurrentRoom?.Game`.
- [ ] **WorldBoss ViewOtherPlayerRoom throws for a player without a pet** (`p.Pet.PetID`): a player entering the room does not see the players after the first one without a pet. AddPlayer's own ENTER writes PetsID 0. Fix: `p.Pet?.PetID ?? 0`.
- [ ] **WorldBoss RemovePlayer sends EXIT on every logout**: GamePlayer.Quit calls it for everyone, and the EXIT packet goes to the room whether or not the player was in it. Fix: send it only when the remove succeeds.
- [ ] **WorldBoss is dead code**: the WorldBossScan1/2 timers are commented out and no Center sends WORLD_BOSS_START, so the room never opens (login still sends the OPEN packet with the constructor state).
- [ ] **Quitting a PvP game during the results screen costs GP** (PVPGame.RemovePlayer). After GameOver the game waits 20 s (`WaitTime(20000)`) before Stop, and RemovePlayer only skips the penalty in the Loading state. A winner who leaves the room or logs out in those 20 s loses `Grade * 12` GP and gets the "left the game" message. Fix: skip the penalty when `GameState == GameOver`.
- [ ] **BaseGame.FindAllNpcWithID always throws once it finds an NPC** (Game.Logic/BaseGame.cs:827): `living is SimpleNpc && living.NpcInfo.ID == id` reads `Living.NpcInfo` (`m_npcInfo`, Living.cs:176/561), which nothing ever assigns: SimpleNpc and SimpleBoss hide it with their own `new NpcInfo` (SimpleNpc.cs:16/20, SimpleBoss.cs:19/27). So the first living SimpleNpc gives a NullReferenceException. Rust keeps it (6b-3 ports the method with `living.living().npc_info()`). Fix: cast first, `(living as SimpleNpc).NpcInfo.ID`, as the sibling methods do.
- [ ] **PVEGame.PrepareNewSession throws for a mission whose script is missing** (Game.Logic/PVEGame.cs:1668-1672): it subscribes `player.MissionEventHandle += m_missionAI.OnMissionEvent` before the `if (m_missionAI == null) m_missionAI = new SimpleMissionControl()` fallback, so with a null mission AI and at least one player the delegate creation throws (ArgumentException: delegate to an instance method with a null target) and the session never starts. Rust keeps the panic. Fix: move the fallback above the subscription loop.
- [ ] **NPC melee does no damage before the NPC's first turn** (Living.cs:1570): `CurrentDamagePlus` / `CurrentShootMinus` start at 0 and only `PrepareNewTurn` sets them to 1, and `MakeDamage` multiplies by both. A script that has an NPC `Beat` (or `RangeAttacking`) in the same turn it was created deals 0 damage. Rust keeps it. Fix: initialise both to 1 in the Living constructor.
- [ ] **ClearAllChildByID / ClearAllChildByIDs / FindHealthyHelper / FindNearestAdverseNpc throw when m_livings holds a non-SimpleNpc** (BaseGame.cs:438/456/3380/1029): `foreach (SimpleNpc x in m_livings)` casts every element, so a SimpleBoss/Layer living in the list gives InvalidCastException. Rust keeps it. Fix: `OfType<SimpleNpc>()`.
- [ ] **SimpleBomb: a SimpleBoss with a FriendlyBoss ActionStr whose friend is gone throws** (SimpleBomb.cs:290): `p2.Config.FriendlyBoss.SetActionStr(friendlyBoss)` runs before the `friendlyBoss != null` test. Rust keeps it. Fix: test for null first.
- [ ] **Living.PickPhy "shield-6" subtracts 5** (Living.cs:1484) like "shield-5": looks like a copy-paste slip (kept as is).
- [ ] **Any PvE game can give labyrinth rewards** (PVEGame.GameOverMovie, PVEGame.cs:1057, and ShowBigBox, PVEGame.cs:1524). They call `UpdateLabyrinth(SessionId, ...)` for every player whose `ProcessLabyrinthAward` contains the SessionId, without checking that the game is a Labyrinth game. `ProcessLabyrinthAward` is "0-1-...-98" as soon as the labyrinth info was loaded (LabyrinthHandler / InitProcessAward), so a FightLab or dungeon mission also gives labyrinth exp, raises myProgress / currentFloor and, in ShowBigBox, the floor's items and hard currency. Rust keeps it (RoadPlayer reads `d.laby.process_award`). Fix: only in `RoomType == Labyrinth`.
- [ ] **SetFightLabPermission throws for HardLevel Simple (5)** (GamePlayer.cs:3115, called from PVEGame.cs:810 after a FightLab win). `fightlabpermissionChars[hardLevel + 1]` has 4 entries (Easy..Hard), so a FightLab room left at the default HardLevel Simple (`RoomType != Dungeon` -> Simple in RoomSetup) throws IndexOutOfRange in the mission-over code, and the win is not recorded. Rust keeps it (a panic caught by the game loop). Fix: map Simple to Easy, or refuse Simple in FightLab SetupChange.
- [ ] **UpdateLabyrinth past floor 40 throws** (GamePlayer.cs:4387): `labyrinthGolds` has 40 entries for 99 floors, so floor > 40 is IndexOutOfRange (and floor 100 indexes `CreateExps()[99]`). Also `Out.SendLabyrinthUpdataInfo(userLabyrinthInfo.UserID, ...)` is outside the `userLabyrinthInfo != null` test (NullReference). Rust keeps both (Err -> panic on the game thread). Fix: clamp the index; move the send inside the test.
- [ ] **GamePlayer.UpdateBarrier sets `barrierNum` that nothing reads** (GamePlayer.cs:5156). Harmless; Rust does not keep the field.

## Crashes / hangs (Rust already guards these)

- [ ] **Fighting cannot start a game when anyone brings a pet** (Player.cs:454-461): Fighting.Server never loads PetMgr, so `GetPetBaseAtt` / `InitPetSkillEffect` / `FindFightProperty` throw for a player (or a bot copied from one) with a pet, `CreateBattleGame` fails and the room waits forever ("Create battle game error"; seen on dnd 19/12 with 3 ally bots). Rust treats the pet tables as empty: the pet comes along without skills or fight-property bonus. Fix: load PetMgr in Fighting (and port the pet effects).
- [ ] **Chicken box / lucky star award tables with too few distinct templates**: `CreateChickenBoxAward` / `CreateLuckyStartAward` loop forever (they need 18 / 14 distinct TemplateIDs). An empty type throws (`Max()` of an empty list).
- [ ] **START_TURN or TURN_COMPLETE before ENTER_GAME** throws NullReferenceException. START_TURN has already removed the Lucky Star item by then, so the player loses it.
- [ ] **Chick activation GETAWARD type 12 with an index outside 1-10** throws IndexOutOfRangeException.
- [ ] **Fusion (78) with 1-3 items** throws, so the client gets no answer.
- [ ] **Labyrinth floors past 40** (`GamePlayer.labyrinthGolds` has 40 entries, `CreateExps` 99). Floor 41+ throws IndexOutOfRangeException: in the clean-out timer the tick counter stays 0 and then goes negative, so the timer never awards another floor; UpdateLabyrinth (PvE) throws too. Rust reports the same error and stops the same way. Fix: extend the table to 99 floors.
- [ ] **Gift with a shop item whose template is missing** (221). `ItemMgr.FindItemTemplate` returns null after `RemoveMoney`: NullReferenceException, the money is gone and nothing is sent. Fix: check the template before taking the money.

- [ ] **CreateAdoptList loops forever when drop 613 never yields a pet** (68/5 paid refresh, farm entry). Rust stops after 10000 tries and logs it. Fix: bound the loop.
- [ ] **Farm handlers throw on bad ids** (81/2, 81/4, 81/7, 81/18): fields are indexed without range or null checks (GrowField on an unpaid field, stealing from an empty field: NullReferenceException in `FindItemTemplate(0).Property4`). FarmLogicProcessor logs and drops the packet; some throws come after a payment (see Exploits). Rust bails at the same points.
- [ ] **CreatePet throws for star 7+ templates** (`Random.Next(min, max)` with min > max when `1.7 - star*0.1 <= 1`). Fix: clamp.

## Data / SQL

- [ ] **SP_Active_ChickCode** checks `v_count2` but stores the count in `v_count`, so the "already used" branch (2) never fires. The handler's IsKeyOpened check hides it today. Fix: `SELECT COUNT(...) INTO v_count2`.
- [ ] **m_RemoveChickenBoxRewards is never cleared** (PlayerActives). Every save deletes the same rows again (harmless, but the list grows). Rust clears it after the save.
- [ ] **SP_Mail_Delete on MariaDB**: fixed in `Database/mariadb/Project_Player34.routines.sql` (NULLIF of empty Annex). Existing DBs (dnd) still need the procedure re-created.
- [ ] **The labyrinth is only saved when the character is dirty** (`SaveIntoDatabase` writes UpdateLabyrinthInfo inside `if (m_character.IsDirty)`). A labyrinth change without a character change (REQUEST_UPDATE's daily reset, RESET_LABYRINTH, STOP) is lost at logout. Rust writes it on every save.
