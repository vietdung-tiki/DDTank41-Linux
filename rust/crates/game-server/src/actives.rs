//! PlayerActives (Game.Server/GameUtils/PlayerActives.cs): the player's ActiveSystemInfo
//! (Sys_Active_System_Data). Chicken box, lucky star and labyrinth state: not ported.

use chrono::NaiveDateTime;
use ddt_core::DbName;

use crate::player::{rows, PlayerData};
use crate::world::{now, World};

#[derive(Debug, Clone)]
pub struct ActiveSystemInfo {
    pub id: i32,
    pub user_id: i32,
    pub can_eagle_eye_counts: i32,
    pub can_open_counts: i32,
    pub is_show_all: bool,
    pub last_flush_time: NaiveDateTime,
    pub chick_active_data: String,
    pub luckystar_coins: i32,
    pub active_money: i32,
    /// DataObject.IsDirty: every setter sets it (so a loaded info is dirty too); only
    /// AddActiveSystem clears it.
    pub dirty: bool,
}

/// PlayerActives.LoadFromDatabase: GetSingleActiveSystem, or CreateActiveSystemInfo.
pub async fn load(world: &World, d: &mut PlayerData) {
    let id = d.id();
    d.active = Some(match rows(world, DbName::Player, "SP_GetSingleActiveSystem", &[("@UserID", id.into())]).await.into_iter().next() {
        Some(r) => ActiveSystemInfo {
            id: r.i32("ID"),
            user_id: r.i32("UserID"),
            can_eagle_eye_counts: r.i32("canEagleEyeCounts"),
            can_open_counts: r.i32("canOpenCounts"),
            is_show_all: r.bool("isShowAll"),
            last_flush_time: r.dt("lastFlushTime"),
            chick_active_data: if r.is_null("ChickActiveData") { String::new() } else { r.str("ChickActiveData") },
            luckystar_coins: r.i32("LuckystarCoins"),
            active_money: r.i32("ActiveMoney"),
            dirty: true,
        },
        None => ActiveSystemInfo {
            id: 0,
            user_id: id,
            can_eagle_eye_counts: 5,
            can_open_counts: 5,
            is_show_all: true,
            last_flush_time: now(),
            chick_active_data: "0".into(),
            luckystar_coins: 500,
            active_money: 0,
            dirty: true,
        },
    });
}

/// PlayerActives.SaveToDatabase: UpdateActiveSystem (SP_Active_System_Data_Update) when the info
/// has an ID, else AddActiveSystem (SP_ActiveSystem_Add: the new ID back, dirty cleared).
pub async fn save(world: &World, d: &mut PlayerData) {
    let Some(a) = d.active.as_mut() else { return };
    if !a.dirty {
        return;
    }
    if a.id > 0 {
        crate::save::call(
            world,
            "SP_Active_System_Data_Update",
            &[
                ("@ID", a.id.into()),
                ("@UserID", a.user_id.into()),
                ("@canOpenCounts", a.can_open_counts.into()),
                ("@canEagleEyeCounts", a.can_eagle_eye_counts.into()),
                ("@lastFlushTime", a.last_flush_time.into()),
                ("@isShowAll", a.is_show_all.into()),
                ("@ChickActiveData", a.chick_active_data.clone().into()),
                ("@LuckystarCoins", a.luckystar_coins.into()),
                ("@ActiveMoney", a.active_money.into()),
            ],
        )
        .await;
    } else if let Some(res) = crate::save::call(
        world,
        "SP_ActiveSystem_Add",
        &[
            ("@ID", a.id.into()),
            ("@UserID", a.user_id.into()),
            ("@canEagleEyeCounts", a.can_eagle_eye_counts.into()),
            ("@canOpenCounts", a.can_open_counts.into()),
            ("@isShowAll", a.is_show_all.into()),
            ("@lastFlushTime", a.last_flush_time.into()),
            ("@ChickActiveData", a.chick_active_data.clone().into()),
            ("@LuckystarCoins", a.luckystar_coins.into()),
            ("@ActiveMoney", a.active_money.into()),
        ],
    )
    .await
    {
        if let Some(v) = res.outs.get("id").and_then(ddt_core::db::value_i64) {
            a.id = v as i32;
        }
        a.dirty = false;
    }
}
