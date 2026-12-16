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

## Crashes / hangs (Rust already guards these)

- [ ] **Chicken box / lucky star award tables with too few distinct templates**: `CreateChickenBoxAward` / `CreateLuckyStartAward` loop forever (they need 18 / 14 distinct TemplateIDs). An empty type throws (`Max()` of an empty list).
- [ ] **START_TURN or TURN_COMPLETE before ENTER_GAME** throws NullReferenceException. START_TURN has already removed the Lucky Star item by then, so the player loses it.
- [ ] **Chick activation GETAWARD type 12 with an index outside 1-10** throws IndexOutOfRangeException.
- [ ] **Fusion (78) with 1-3 items** throws, so the client gets no answer.

## Data / SQL

- [ ] **SP_Active_ChickCode** checks `v_count2` but stores the count in `v_count`, so the "already used" branch (2) never fires. The handler's IsKeyOpened check hides it today. Fix: `SELECT COUNT(...) INTO v_count2`.
- [ ] **m_RemoveChickenBoxRewards is never cleared** (PlayerActives). Every save deletes the same rows again (harmless, but the list grows). Rust clears it after the save.
- [ ] **SP_Mail_Delete on MariaDB**: fixed in `Database/mariadb/Project_Player34.routines.sql` (NULLIF of empty Annex). Existing DBs (dnd) still need the procedure re-created.
