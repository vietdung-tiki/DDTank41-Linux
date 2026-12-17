//! Game.Server/Packets/Client handlers the client sends right after entering the hall, and the
//! RoomMgr waiting room (hall scene) they use. Rooms themselves are phase 3: the room list is
//! always empty.
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 15 | UserAnswerHandler | openFunction + UpdateAnswerSite (15); answer drops (type 1) not ported |
//! | 16 | UserEnterSceneHandler | Begin/CommitChanges (38 + 67), EnterWaitingRoom (18, 94) |
//! | 21 | UserLeaveSceneHandler | ExitWaitingRoom (21) |
//! | 251 | MarryStateHandler | 1: EnterWaitingRoom (18, 94); 0 (marry rooms) not ported |
//! | 161 | UserLuckyNumHandler | no-op |
//! | 213 | UseLogHandler (registered after MarryInfoUpdateHandler) | no-op |
//! | 218 | UserGetGiftHandler (registered after PlayerGiftHandler) | SendGetUserGift |
//! | 49, 124, 127 | bag handlers | `bag.rs` |
//! | 44 | UserBuyItemHandler | `shop.rs` |
//! | 58, 59, 77, 78, 79, 122 | store handlers (compose, strengthen, overdue, fusion, store item, clear store) | `store.rs` |
//! | 112, 113, 114, 116 | mail delete / take attachments / read / send | `mail.rs` |
//! | 176, 177, 179, 181 | QuestAdd / QuestRemove / QuestFinish / QuestCheck | `quest.rs` |
//! | 230 | AchievementFinish | `achievement.rs` |
//! | 84, 87 | ActivityPackage (ChickActivation) / ChickenBox (chicken box + lucky star) | `actives.rs` |
//! | 216, 196, 18, 204 | CardData / CardReset / GetPlayerCard / OpenAllCardBox | `card.rs` |
//! | 68 | PetHandler (PetLogicProcessor sub-types; 19 is in `farm.rs`) | `pet.rs` |
//! | 81 | FarmHandler (FarmLogicProcessor sub-types) | `farm.rs` |
//! | 166 | LittleGameHandler (LittleGameLogicProcessor sub-types) | `little_game.rs` |
//! | 102 | WorldBossHandler (WorldBossLogicProcessor sub-types 32-38) | `world_boss.rs` |
//! | 131 | LabyrinthHandler (the clean-out; floors are PvE) | `labyrinth.rs` |
//! | 300, 221 | baoltfunction (speed-hack check) / UserSendGiftHandler | `misc.rs` |
//! | 5, 13, 103, 258, 259 | SyncSystemDate / DailyAward / DailyRecord / NoviceActivityGetAward / FirstRechargeGetAward | `daily.rs` |

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::DbName;

use crate::client::ClientHandle;
use crate::player::{open_function, rows, update_weakless};
use crate::world::World;
use crate::{out, props};

/// Returns true when the code was handled here.
pub async fn handle(world: &Arc<World>, client: &Arc<ClientHandle>, pkg: &mut Packet) -> anyhow::Result<bool> {
    let Some(player) = client.player() else { return Ok(false) };
    match pkg.code {
        15 => {
            let b = pkg.read_byte()?;
            let num = pkg.read_int()?;
            let flag = if b == 1 { pkg.read_bool()? } else { false };
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            if b == 1 {
                // DropInventory.AnswerDrop rewards: not ported
                tracing::warn!("UserAnswer type 1 ({num}): answer drops not ported");
                if flag {
                    open_function(&mut d.weakless, num);
                }
            }
            if b == 2 {
                open_function(&mut d.weakless, num);
            }
            // UpdateAnswerSite
            if d.row.i32("AnswerSite") < num {
                d.row.set("AnswerSite", num);
            }
            let grade = d.row.i32("Grade");
            let old = d.row.bool("IsOldPlayer");
            update_weakless(&mut d.weakless, grade, old);
            let w = crate::player::base64_encode(&d.weakless);
            d.row.set("WeaklessGuildProgressStr", w);
            out::send_weakless_guild_progress(client, d.id(), &d.weakless);
        }
        16 => {
            let scene = pkg.read_int()?;
            if scene != 1 && scene != 2 {
                println!("UserEnterScene: typeScene {scene}");
            }
            // PlayerState = (ePlayerState)typeScene
            player.player_state.store(scene, std::sync::atomic::Ordering::Relaxed);
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            // BeginChanges / CommitChanges -> OnPropertiesChanged
            props::on_properties_changed(client, d);
            drop(g);
            crate::rooms::post(crate::rooms::Msg::EnterWaitingRoom(player.id));
        }
        21 => crate::rooms::post(crate::rooms::Msg::ExitWaitingRoom(player.id)),
        // MarryStateHandler (SCENE_STATE): 0 is for marry rooms (not ported, IsInMarryRoom is
        // always false), 1 = RoomMgr.EnterWaitingRoom
        251 => {
            if pkg.read_int()? == 1 {
                crate::rooms::post(crate::rooms::Msg::EnterWaitingRoom(player.id));
            }
        }
        // GAME_ROOM, GAME_CMD, GAME_MISSION_START: the room task
        94 | 91 | 82 | 19 => crate::rooms::post(crate::rooms::Msg::Client(player.id, pkg.clone())),
        161 => {
            pkg.read_bool()?;
            pkg.read_int()?;
        }
        213 => {
            pkg.read_int()?;
        }
        218 => {
            let num = pkg.read_int()?;
            // GetAllUserReceivedGifts: SP_Users_Gift_Single(IsReceive), counts summed per template
            let mut gifts: Vec<(i32, i32)> = Vec::new();
            for r in rows(world, DbName::Player, "SP_Users_Gift_Single", &[("@UserID", num.into()), ("@IsReceive", true.into())]).await {
                match gifts.iter_mut().find(|g| g.0 == r.i32("TemplateID")) {
                    Some(g) => g.1 += r.i32("Count"),
                    None => gifts.push((r.i32("TemplateID"), r.i32("Count"))),
                }
            }
            let charm = if num == player.id {
                player.data.lock().await.as_ref().map(|d| d.row.i32("charmGP"))
            } else if let Some(other) = world.client_of(num).and_then(|c| c.player()) {
                other.data.lock().await.as_ref().map(|d| d.row.i32("charmGP"))
            } else {
                rows(world, DbName::Player, "SP_Users_SingleByUserID", &[("@UserID", num.into())]).await.first().map(|r| r.i32("charmGP"))
            };
            if let Some(charm) = charm {
                out::send_get_user_gift(client, num, charm, &gifts);
            }
        }
        44 | 49 | 124 | 127 | 58 | 59 | 77 | 78 | 79 | 112 | 113 | 114 | 116 | 122 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            match pkg.code {
                44 => crate::shop::buy(world, client, d, pkg).await?,
                49 => crate::bag::change_place(world, client, d, pkg).await?,
                124 => crate::bag::arrange(world, client, d, pkg).await?,
                127 => crate::bag::reclaim(world, client, d, pkg).await?,
                58 => crate::store::compose(world, client, d, pkg).await?,
                59 => crate::store::strengthen(world, client, d, pkg).await?,
                77 => crate::store::overdue(world, client, d, pkg).await?,
                78 => crate::store::fusion_handler(world, client, d, pkg).await?,
                79 => crate::store::store_item(d, pkg)?,
                122 => crate::store::clear_item(world, client, d).await?,
                112 => crate::mail::delete(world, client, d, pkg).await?,
                113 => crate::mail::get_attach(world, client, d, pkg).await?,
                114 => crate::mail::update(world, client, d, pkg).await?,
                _ => crate::mail::send(world, client, d, pkg).await?,
            }
        }
        37 | 71 | 72 | 73 | 160 => crate::social::handle(world, client, &player, pkg).await?,
        129 => crate::consortia::handle(world, client, &player, pkg).await?,
        176 | 177 | 179 | 181 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            match pkg.code {
                176 => crate::quest::add(world, client, d, pkg).await?,
                177 => crate::quest::remove(world, client, d, pkg)?,
                179 => crate::quest::finish(world, client, d, pkg).await?,
                _ => crate::quest::check(world, client, d, pkg)?,
            }
        }
        5 => crate::daily::sync_system_date(client, pkg),
        13 | 103 | 258 | 259 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            match pkg.code {
                13 => crate::daily::daily_award(world, client, d, pkg).await?,
                103 => crate::daily::daily_record(world, client, d).await,
                258 => crate::daily::novice_activity_get_award(world, client, d, pkg).await?,
                _ => crate::daily::first_recharge_get_award(world, client, d, pkg).await?,
            }
        }
        84 | 87 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            if pkg.code == 84 {
                crate::actives::activity_package(world, client, d, pkg).await?;
            } else {
                crate::actives::chicken_box(world, client, d, pkg).await?;
            }
        }
        216 | 196 | 204 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            match pkg.code {
                216 => crate::card::card_data(world, client, d, pkg).await?,
                196 => crate::card::card_reset(world, client, d, pkg).await?,
                _ => crate::card::open_all_card_box(world, client, d).await?,
            }
        }
        18 => crate::card::get_player_card(world, client, &player, pkg).await?,
        68 => crate::pet::handle(world, client, &player, pkg).await?,
        81 => crate::farm::handle(world, client, &player, pkg).await?,
        166 => crate::little_game::handle(world, client, &player, pkg).await?,
        102 => crate::world_boss::handle(world, client, &player, pkg).await?,
        131 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            crate::labyrinth::handle(world, client, d, pkg).await?;
        }
        300 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            crate::misc::baolt_function(world, client, d, pkg).await?;
        }
        221 => crate::misc::user_send_gift(world, client, &player, pkg).await?,
        230 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            crate::achievement::finish(world, client, d, pkg).await?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// RoomMgr.ExitWaitingRoom -> BaseWaitingRoom.RemovePlayer: SendSceneRemovePlayer to the player
/// and to everyone else in the hall.
pub fn exit_waiting_room(world: &World, id: i32) {
    let others: Vec<i32> = {
        let mut w = world.waiting_room.lock();
        let Some(pos) = w.iter().position(|&x| x == id) else { return };
        w.remove(pos);
        w.clone()
    };
    let p = out::scene_remove_player(id);
    if let Some(c) = world.client_of(id) {
        c.send(&mut p.clone());
    }
    for o in others {
        if let Some(c) = world.client_of(o) {
            c.send(&mut p.clone());
        }
    }
}
