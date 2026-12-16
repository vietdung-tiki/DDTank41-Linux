//! The player's database writes (PlayerBussiness): UpdatePlayer, UpdateUserTexpInfo,
//! UpdateUserMatchInfo, the bags' UpdateGoods, ranks, extra, buffers, event process, and
//! GamePlayer.SaveIntoDatabase which runs them (login, the DBAutosaveInterval timer, Quit).
//! Quests are saved after the ranks. Achievement, pet, farm, actives and avatar saves are not ported (those inventories
//! are not loaded yet).

use ddt_core::{DbName, P};

use crate::item::Inventory;
use crate::player::{vip_next_level_days_needed, EventProcess, PlayerData};
use crate::world::World;

async fn call(world: &World, proc_: &str, params: &[(&str, P)]) -> Option<ddt_core::ProcResult> {
    match world.db.call(DbName::Player, proc_, params).await {
        Ok(r) => Some(r),
        Err(e) => {
            tracing::error!("{proc_}: {e:#}");
            None
        }
    }
}

/// PlayerBussiness.UpdatePlayer (SP_Users_Update); AntiAddiction and CheckCount come back.
pub async fn update_player(world: &World, d: &mut PlayerData) {
    let r = &d.row;
    if r.i32("Grade") < 1 || r.i32("UserID") <= 0 {
        return;
    }
    let s = |k: &str| -> P { P::Str(r.str(k)) };
    let params: Vec<(&str, P)> = vec![
        ("@UserID", r.p("UserID")),
        ("@Attack", r.p("Attack")),
        ("@Colors", s("Colors")),
        ("@ConsortiaID", r.p("ConsortiaID")),
        ("@Defence", r.p("Defence")),
        ("@Gold", r.p("Gold")),
        ("@GP", r.p("GP")),
        ("@Grade", r.p("Grade")),
        ("@Luck", r.p("Luck")),
        ("@Money", r.p("Money")),
        ("@Style", s("Style")),
        ("@Agility", r.p("Agility")),
        ("@State", r.p("State")),
        ("@Hide", r.p("Hide")),
        // PlayerInfo.ExpendDate is never read from the row: null -> ""
        ("@ExpendDate", P::Str(String::new())),
        ("@Win", r.p("Win")),
        ("@Total", r.p("Total")),
        ("@Escape", r.p("Escape")),
        ("@Skin", s("Skin")),
        ("@Offer", r.p("Offer")),
        ("@AntiAddiction", r.p("AntiAddiction")),
        ("@RichesOffer", r.p("RichesOffer")),
        ("@RichesRob", r.p("RichesRob")),
        ("@CheckCount", r.p("CheckCount")),
        ("@MarryInfoID", r.p("MarryInfoID")),
        ("@DayLoginCount", r.p("DayLoginCount")),
        ("@Nimbus", r.p("Nimbus")),
        ("@LastAward", r.p("LastAward")),
        ("@GiftToken", r.p("GiftToken")),
        ("@QuestSite", r.p("QuestSite")),
        ("@PvePermission", r.p("PvePermission")),
        ("@FightPower", r.p("FightPower")),
        ("@AnswerSite", r.p("AnswerSite")),
        // C# passes LastAward for LastAuncherAward
        ("@LastAuncherAward", r.p("LastAward")),
        ("@hp", r.p("hp")),
        ("@ChatCount", r.p("ChatCount")),
        ("@SpaPubGoldRoomLimit", r.p("SpaPubGoldRoomLimit")),
        ("@LastSpaDate", r.p("LastSpaDate")),
        ("@FightLabPermission", r.p("FightLabPermission")),
        ("@SpaPubMoneyRoomLimit", r.p("SpaPubMoneyRoomLimit")),
        ("@IsInSpaPubGoldToday", r.p("IsInSpaPubGoldToday")),
        ("@IsInSpaPubMoneyToday", r.p("IsInSpaPubMoneyToday")),
        ("@AchievementPoint", r.p("AchievementPoint")),
        ("@LastWeekly", r.p("LastWeekly")),
        ("@LastWeeklyVersion", r.p("LastWeeklyVersion")),
        ("@WeaklessGuildProgressStr", r.p("WeaklessGuildProgressStr")),
        ("@IsOldPlayer", r.p("IsOldPlayer")),
        ("@VIPLevel", r.p("VIPLevel")),
        ("@VIPExp", r.p("VIPExp")),
        ("@Score", r.p("Score")),
        ("@OptionOnOff", r.p("OptionOnOff")),
        ("@isOldPlayerHasValidEquitAtLogin", r.p("isOldPlayerHasValidEquitAtLogin")),
        ("@badLuckNumber", r.p("badLuckNumber")),
        ("@luckyNum", r.p("luckyNum")),
        ("@lastLuckyNumDate", r.p("lastLuckyNumDate")),
        ("@lastLuckNum", r.p("lastLuckNum")),
        ("@IsShowConsortia", r.p("IsShowConsortia")),
        ("@NewDay", r.p("NewDay")),
        ("@Medal", r.p("Medal")),
        ("@Honor", s("Honor")),
        ("@VIPNextLevelDaysNeeded", vip_next_level_days_needed(r.i32("VIPLevel"), r.i32("VIPExp")).into()),
        ("@IsRecharged", r.p("IsRecharged")),
        ("@IsGetAward", r.p("IsGetAward")),
        ("@typeVIP", r.p("typeVIP")),
        ("@evolutionGrade", r.p("evolutionGrade")),
        ("@evolutionExp", r.p("evolutionExp")),
        ("@hardCurrency", r.p("hardCurrency")),
        ("@EliteScore", r.p("EliteScore")),
        ("@UseOffer", r.p("UseOffer")),
        ("@ShopFinallyGottenTime", r.p("ShopFinallyGottenTime")),
        ("@MoneyLock", r.p("MoneyLock")),
        ("@LastGetEgg", r.p("LastGetEgg")),
        ("@IsFistGetPet", r.p("IsFistGetPet")),
        ("@LastRefreshPet", r.p("LastRefreshPet")),
        ("@petScore", r.p("petScore")),
        ("@accumulativeLoginDays", r.p("accumulativeLoginDays")),
        ("@accumulativeAwardDays", r.p("accumulativeAwardDays")),
        ("@honorId", r.p("honorId")),
        ("@Repute", r.p("Repute")),
        ("@damageScores", r.p("damageScores")),
        ("@totemId", r.p("totemId")),
        ("@myHonor", r.p("myHonor")),
        ("@MaxBuyHonor", r.p("MaxBuyHonor")),
        ("@necklaceExp", r.p("necklaceExp")),
        ("@necklaceExpAdd", r.p("necklaceExpAdd")),
    ];
    if let Some(res) = call(world, "SP_Users_Update", &params).await {
        if res.ret().unwrap_or(0) == 0 {
            for k in ["AntiAddiction", "CheckCount"] {
                if let Some(v) = res.outs.get(&k.to_ascii_lowercase()).and_then(ddt_core::db::value_i64) {
                    d.row.set(k, v);
                }
            }
        }
    }
}

/// PlayerBussiness.UpdateUserTexpInfo (SP_UserTexp_Update).
pub async fn update_texp(world: &World, d: &PlayerData) {
    let t = &d.texp;
    call(
        world,
        "SP_UserTexp_Update",
        &[
            ("@UserID", d.id().into()),
            ("@attTexpExp", t.att.into()),
            ("@defTexpExp", t.def.into()),
            ("@hpTexpExp", t.hp.into()),
            ("@lukTexpExp", t.luk.into()),
            ("@spdTexpExp", t.spd.into()),
            ("@texpCount", t.texp_count.into()),
            ("@texpTaskCount", t.texp_task_count.into()),
            ("@texpTaskDate", t.texp_task_date.into()),
        ],
    )
    .await;
}

/// PlayerBattle.SaveToDatabase: UpdateUserMatchInfo (SP_UpdateUserMatch), AddUserMatchInfo
/// (SP_UserMatch_Add) for a new row; only when dirty.
pub async fn save_match_info(world: &World, d: &mut PlayerData) {
    let id = d.id();
    let m = &mut d.match_info;
    if !m.dirty {
        return;
    }
    let params: Vec<(&str, P)> = vec![
        ("@ID", m.id.into()),
        ("@UserID", id.into()),
        ("@dailyScore", m.daily_score.into()),
        ("@dailyWinCount", m.daily_win_count.into()),
        ("@dailyGameCount", m.daily_game_count.into()),
        ("@DailyLeagueFirst", m.daily_league_first.into()),
        ("@DailyLeagueLastScore", m.daily_league_last_score.into()),
        ("@weeklyScore", m.weekly_score.into()),
        ("@weeklyGameCount", m.weekly_game_count.into()),
        ("@weeklyRanking", m.weekly_ranking.into()),
        ("@addDayPrestge", m.add_day_prestge.into()),
        ("@totalPrestige", m.total_prestige.into()),
        ("@restCount", m.rest_count.into()),
        ("@leagueGrade", m.league_grade.into()),
        ("@leagueItemsGet", m.league_items_get.into()),
        ("@WeeklyWinCount", m.weekly_win_count.into()),
    ];
    let p = if m.id > 0 { "SP_UpdateUserMatch" } else { "SP_UserMatch_Add" };
    if call(world, p, &params).await.is_some() {
        m.dirty = false;
    }
}

/// PlayerBussiness.UpdateUsersEventProcess (SP_UpdateUsersEventProcess).
pub async fn update_users_event_process(world: &World, user_id: i32, e: &EventProcess) {
    call(
        world,
        "SP_UpdateUsersEventProcess",
        &[("@UserID", user_id.into()), ("@ActiveType", e.active_type.into()), ("@Conditions", e.conditions.into()), ("@AwardGot", e.award_got.into())],
    )
    .await;
}

/// PlayerInventory.SaveToDatabase: UpdateGoods for each dirty item, AddGoods for a new one
/// (ItemID 0: the output ItemID is kept), then the removed list (UpdateGoods of each removed item
/// with an ItemID; one that is in a bag again is skipped: `live` holds the uids in the bags).
pub async fn save_bag(world: &World, bag: &mut Inventory, live: &std::collections::HashSet<u64>) {
    if !bag.save_to_db {
        return;
    }
    for item in bag.items.iter_mut().flatten() {
        if !item.dirty {
            continue;
        }
        if item.item_id > 0 {
            if call(world, "SP_Users_Items_Update", &item.update_params()).await.is_some() {
                item.dirty = false;
            }
        } else if let Some(r) = call(world, "SP_Users_Items_Add", &item.add_params()).await {
            item.item_id = r.out_i32("ItemID").unwrap_or(0);
            item.dirty = false;
        }
    }
    for item in std::mem::take(&mut bag.removed) {
        if item.item_id > 0 && !live.contains(&item.uid) {
            call(world, "SP_Users_Items_Update", &item.update_params()).await;
        }
    }
}

/// The uids of the items in the player's bags (see `save_bag`).
pub fn live_uids(d: &PlayerData) -> std::collections::HashSet<u64> {
    d.bags().flat_map(|b| b.items.iter().flatten().map(|i| i.uid)).collect()
}

/// PlayerInventory.SaveToDatabase of one bag (the store moves and the store handlers call it
/// right away).
pub async fn save_bag_of(world: &World, d: &mut PlayerData, bag_type: i32) {
    let live = live_uids(d);
    if let Some(bag) = d.bag_mut(bag_type) {
        save_bag(world, bag, &live).await;
    }
}

/// PlayerRank.SaveToDatabase.
async fn save_ranks(world: &World, d: &mut PlayerData) {
    let mut all: Vec<&mut crate::player::UserRank> = d.ranks.iter_mut().filter(|r| r.dirty).collect();
    let removed: Vec<crate::player::UserRank> = std::mem::take(&mut d.removed_ranks);
    let mut removed = removed;
    all.extend(removed.iter_mut());
    for r in all {
        let params: Vec<(&str, P)> = vec![
            ("@ID", r.id.into()),
            ("@UserID", r.user_id.into()),
            ("@UserRank", r.name.clone().into()),
            ("@Attack", r.attack.into()),
            ("@Defence", r.defence.into()),
            ("@Luck", r.luck.into()),
            ("@Agility", r.agility.into()),
            ("@HP", r.hp.into()),
            ("@Damage", r.damage.into()),
            ("@Guard", r.guard.into()),
            ("@BeginDate", r.begin_date.into()),
            ("@Validate", r.validate.into()),
            ("@IsExit", r.is_exit.into()),
            ("@NewTitleID", r.new_title_id.into()),
            ("@EndDate", r.end_date.into()),
        ];
        if r.id > 0 {
            call(world, "SP_UpdateUserRank", &params).await;
        } else if let Some(res) = call(world, "SP_UserRank_Add", &params).await {
            // the new ID comes back in @ID (InputOutput)
            if let Some(v) = res.outs.get("id").and_then(ddt_core::db::value_i64) {
                r.id = v as i32;
            }
        }
        r.dirty = false;
    }
}

/// PlayerExtra.SaveToDatabase: UpdateUserExtra (SP_Update_User_Extra) when dirty.
async fn save_extra(world: &World, d: &mut PlayerData) {
    let e = &mut d.extra;
    if !e.dirty {
        return;
    }
    let row = |k: &str, def: P| -> P { e.row.as_ref().map(|r| r.p(k)).unwrap_or(def) };
    let params: Vec<(&str, P)> = vec![
        ("@UserID", e.user_id.into()),
        ("@LastTimeHotSpring", e.last_time_hot_spring.into()),
        ("@MinHotSpring", e.min_hot_spring.into()),
        ("@coupleBossEnterNum", row("coupleBossEnterNum", 0.into())),
        ("@coupleBossHurt", row("coupleBossHurt", 0.into())),
        ("@coupleBossBoxNum", row("coupleBossBoxNum", 0.into())),
        ("@LastFreeTimeHotSpring", e.last_free_time_hot_spring.into()),
        ("@isGetAwardMarry", row("isGetAwardMarry", false.into())),
        ("@isFirstAwardMarry", row("isFirstAwardMarry", false.into())),
        ("@LeftRoutteCount", e.left_routte_count.into()),
        ("@LeftRoutteRate", e.left_routte_rate.into()),
        ("@FreeSendMailCount", e.free_send_mail_count.into()),
    ];
    if call(world, "SP_Update_User_Extra", &params).await.is_some() {
        e.dirty = false;
    }
}

/// BufferList.SaveToDatabase: SaveBuffer (SP_User_Buff_Add) for each buffer.
async fn save_buffers(world: &World, d: &PlayerData) {
    for b in &d.buffers {
        call(
            world,
            "SP_User_Buff_Add",
            &[
                ("@UserID", d.id().into()),
                ("@Type", b.type_.into()),
                ("@BeginDate", b.begin_date.into()),
                ("@Data", b.data.clone().into()),
                ("@IsExist", b.is_exist.into()),
                ("@ValidDate", b.valid_date.into()),
                ("@ValidCount", b.valid_count.into()),
                ("@Value", b.value.into()),
                ("@TemplateID", b.template_id.into()),
            ],
        )
        .await;
    }
}

/// GamePlayer.SaveIntoDatabase (with the UpdateUserTexpInfo / UpdatePlayer / UpdateUserMatchInfo
/// that LoadFromDatabase runs first; the C# skips UpdatePlayer when nothing changed since the
/// last one, which writes the same values).
pub async fn save_into_database(world: &World, d: &mut PlayerData) {
    update_texp(world, d).await;
    update_player(world, d).await;
    save_match_info(world, d).await;
    let live = live_uids(d);
    for bag in [&mut d.equip, &mut d.prop, &mut d.consortia_bag, &mut d.bank, &mut d.store, &mut d.farm] {
        save_bag(world, bag, &live).await;
    }
    save_ranks(world, d).await;
    d.quests.save(world).await;
    crate::achievement::save(world, d).await;
    save_buffers(world, d).await;
    save_extra(world, d).await;
}

/// PlayerBussiness.AddGoods: SP_Users_Items_Add, the new ItemID back in the item.
pub async fn add_goods(world: &World, item: &mut crate::item::ItemInfo) -> bool {
    match world.db.call(ddt_core::DbName::Player, "SP_Users_Items_Add", &item.add_params()).await {
        Ok(r) => {
            item.item_id = r.out_i32("ItemID").unwrap_or(0);
            item.dirty = false;
            true
        }
        Err(e) => {
            tracing::error!("SP_Users_Items_Add: {e:#}");
            false
        }
    }
}
