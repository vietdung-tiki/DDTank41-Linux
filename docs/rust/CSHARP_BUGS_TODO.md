# C# bugs found during the Rust port (fix after the port)

While porting, the Rust Road copies the C# behaviour, bugs included, so the C#-vs-Rust diffs stay
clean. This file lists the bugs found on the way. Once the port is done, fix them in Rust; also fix
them in C# while it still runs in production.

Each entry: where, what goes wrong, the proposed fix. Add new ones as they turn up (newest phase last).

Severity: **exploit** (players can gain something), **bug** (wrong result), **crash** (exception or
hang in C#; Rust already guards it), **data** (DB / SQL issue).

## Exploits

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

## Bugs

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

## Crashes / hangs (Rust already guards these)

- [ ] **Chicken box / lucky star award tables with too few distinct templates**: `CreateChickenBoxAward` / `CreateLuckyStartAward` loop forever (they need 18 / 14 distinct TemplateIDs). An empty type throws (`Max()` of an empty list).
- [ ] **START_TURN or TURN_COMPLETE before ENTER_GAME** throws NullReferenceException. START_TURN has already removed the Lucky Star item by then, so the player loses it.
- [ ] **Chick activation GETAWARD type 12 with an index outside 1-10** throws IndexOutOfRangeException.
- [ ] **Fusion (78) with 1-3 items** throws, so the client gets no answer.
- [ ] **Labyrinth floors past 40** (`GamePlayer.labyrinthGolds` has 40 entries, `CreateExps` 99). Floor 41+ throws IndexOutOfRangeException: in the clean-out timer the tick counter stays 0 and then goes negative, so the timer never awards another floor; UpdateLabyrinth (PvE) throws too. Rust reports the same error and stops the same way. Fix: extend the table to 99 floors.
- [ ] **Gift with a shop item whose template is missing** (221). `ItemMgr.FindItemTemplate` returns null after `RemoveMoney`: NullReferenceException, the money is gone and nothing is sent. Fix: check the template before taking the money.

## Data / SQL

- [ ] **SP_Active_ChickCode** checks `v_count2` but stores the count in `v_count`, so the "already used" branch (2) never fires. The handler's IsKeyOpened check hides it today. Fix: `SELECT COUNT(...) INTO v_count2`.
- [ ] **m_RemoveChickenBoxRewards is never cleared** (PlayerActives). Every save deletes the same rows again (harmless, but the list grows). Rust clears it after the save.
- [ ] **SP_Mail_Delete on MariaDB**: fixed in `Database/mariadb/Project_Player34.routines.sql` (NULLIF of empty Annex). Existing DBs (dnd) still need the procedure re-created.
- [ ] **The labyrinth is only saved when the character is dirty** (`SaveIntoDatabase` writes UpdateLabyrinthInfo inside `if (m_character.IsDirty)`). A labyrinth change without a character change (REQUEST_UPDATE's daily reset, RESET_LABYRINTH, STOP) is lost at logout. Rust writes it on every save.
