//! Game.Server/Packets/Client handlers the client sends right after entering the hall, and the
//! RoomMgr waiting room (hall scene) they use. Rooms themselves are phase 3: the room list is
//! always empty.
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 15 | UserAnswerHandler | openFunction + UpdateAnswerSite (15); answer drops (type 1) not ported |
//! | 16 | UserEnterSceneHandler | Begin/CommitChanges (38 + 67), EnterWaitingRoom (18, 94) |
//! | 21 | UserLeaveSceneHandler | ExitWaitingRoom (21) |
//! | 161 | UserLuckyNumHandler | no-op |
//! | 213 | UseLogHandler (registered after MarryInfoUpdateHandler) | no-op |
//! | 218 | UserGetGiftHandler (registered after PlayerGiftHandler) | SendGetUserGift |
//! | 49, 124, 127 | bag handlers | `bag.rs` |
//! | 44 | UserBuyItemHandler | `shop.rs` |
//! | 176, 179, 181 | QuestAdd / QuestFinish / QuestCheck | ignored (quests are phase 5) |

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
            // PlayerState Manual/Away: kept for rooms (phase 3)
            let g = player.data.lock().await;
            let Some(d) = g.as_ref() else { return Ok(true) };
            // BeginChanges / CommitChanges -> OnPropertiesChanged
            props::on_properties_changed(client, d);
            enter_waiting_room(world, client, d);
        }
        21 => exit_waiting_room(world, player.id),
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
        44 | 49 | 124 | 127 => {
            let mut g = player.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(true) };
            match pkg.code {
                44 => crate::shop::buy(world, client, d, pkg).await?,
                49 => crate::bag::change_place(world, client, d, pkg).await?,
                124 => crate::bag::arrange(world, client, d, pkg).await?,
                _ => crate::bag::reclaim(world, client, d, pkg).await?,
            }
        }
        176 | 179 | 181 => {
            tracing::debug!("quest packet {} ignored (quests are phase 5)", pkg.code);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// EnterWaitingRoomAction: AddPlayer (SendSceneAddPlayer to the player and to everyone else in the
/// hall), the room list, then the others' SendSceneAddPlayer to the player.
fn enter_waiting_room(world: &World, client: &ClientHandle, d: &crate::player::PlayerData) {
    let id = d.id();
    let others: Vec<i32> = {
        let mut w = world.waiting_room.lock();
        if w.contains(&id) {
            // already there: SendUpdateRoom + SendSceneUpdate
            drop(w);
            out::send_update_room_list_empty(client);
            let mut p = out::scene_add_player(d);
            client.send(&mut p.clone());
            for o in world.waiting_room.lock().iter().filter(|&&o| o != id) {
                if let Some(c) = world.client_of(*o) {
                    c.send(&mut p);
                }
            }
            send_others(world, client, id);
            return;
        }
        let others = w.clone();
        w.push(id);
        others
    };
    let p = out::scene_add_player(d);
    client.send(&mut p.clone());
    for o in &others {
        if let Some(c) = world.client_of(*o) {
            c.send(&mut p.clone());
        }
    }
    out::send_update_room_list_empty(client);
    send_others(world, client, id);
}

/// The other hall players' SendSceneAddPlayer to `client`. Their PlayerData may be locked (their
/// own handler running): try_lock, skip when busy.
fn send_others(world: &World, client: &ClientHandle, id: i32) {
    let ids: Vec<i32> = world.waiting_room.lock().iter().copied().filter(|&o| o != id).collect();
    for o in ids {
        let Some(p) = world.client_of(o).and_then(|c| c.player()) else { continue };
        let pkt = p.data.try_lock().ok().and_then(|g| g.as_ref().map(out::scene_add_player));
        if let Some(mut pkt) = pkt {
            client.send(&mut pkt);
        }
    }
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
