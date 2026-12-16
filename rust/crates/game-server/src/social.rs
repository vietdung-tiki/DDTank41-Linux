//! Phase 4, social: private chat (37), the bugles (71/72/73), friends (IMHandler, 160) and the
//! friend/guild online state (WorldMgr.ChangePlayerState). Scene chat (19) runs in the room task
//! (`rooms.rs`, it reads CurrentRoom); guilds are in `consortia.rs`.

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::{DbName, R};

use crate::bag::tr;
use crate::client::ClientHandle;
use crate::out;
use crate::player::{rows, GamePlayer, PlayerData};
use crate::world::{now, World};

// eMessageType
const MSG_GM_NOTICE: i32 = 0;
const MSG_BIGBUGLE_NOTICE: i32 = 1;
const MSG_CHAT_ERROR: i32 = 3;

pub async fn handle(world: &Arc<World>, client: &Arc<ClientHandle>, me: &Arc<GamePlayer>, pkg: &mut Packet) -> anyhow::Result<()> {
    match pkg.code {
        37 => private_chat(world, client, me, pkg).await,
        71 | 72 | 73 => {
            let mut g = me.data.lock().await;
            let Some(d) = g.as_mut() else { return Ok(()) };
            match pkg.code {
                71 => small_bugle(world, client, me, d, pkg).await,
                72 => big_bugle(world, client, me, d, pkg).await,
                _ => cross_bugle(world, client, me, d, pkg).await,
            }
        }
        _ => im(world, client, me, pkg).await,
    }
}

/// WorldMgr.ChangePlayerState: SendFriendState (160/165) to every player who has `player_id` as a
/// friend (relation 0) or shares its guild. The packet is built with the first receiver's VIP
/// fields and the same packet goes to the others (C# quirk).
pub fn change_player_state(world: &World, player_id: i32, state: i32, consortia_id: i32) {
    let mut pkg: Option<Packet> = None;
    for (_, c) in world.players_snapshot() {
        let Some(p) = c.player() else { continue };
        let friend = p.friends.lock().get(&player_id) == Some(&0);
        if friend || (p.consortia_id() != 0 && p.consortia_id() == consortia_id) {
            match &pkg {
                None => {
                    let mut x = Packet::with_client(160, player_id);
                    x.write_byte(165);
                    x.write_int(state);
                    x.write_int(p.type_vip());
                    x.write_int(p.vip_level());
                    x.write_bool(true);
                    c.send(&mut x.clone());
                    pkg = Some(x);
                }
                Some(x) => c.send(&mut x.clone()),
            }
        }
    }
}

/// UserPrivateChatHandler (37).
async fn private_chat(world: &Arc<World>, client: &Arc<ClientHandle>, me: &Arc<GamePlayer>, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut num = pkg.read_int()?;
    let text = pkg.read_string()?;
    pkg.read_string()?;
    let msg = pkg.read_string()?;
    let auto = pkg.read_bool()?;
    if num == 0 {
        if let Some(r) = user_by_nick(world, &text).await {
            num = r.i32("UserID");
        }
    }
    if num == 0 {
        out::send_message(client, MSG_BIGBUGLE_NOTICE, &tr(world, "UserPrivateChatHandler.NoUser", &[]));
        return Ok(());
    }
    // packet.Clone() + ClearContext: a new 37 with the sender as client id
    let mut p = Packet::with_client(37, me.id);
    p.write_int(num);
    p.write_string(&text);
    p.write_string(&me.nick_name().unwrap_or_default());
    p.write_string(&msg);
    p.write_bool(auto);
    match world.client_of(num) {
        Some(c) => {
            if c.player().map(|t| t.is_black_friend(me.id)).unwrap_or(false) {
                return Ok(());
            }
            c.send(&mut p.clone());
        }
        None => world.send_center(&mut p.clone()),
    }
    client.send(&mut p);
    Ok(())
}

/// PlayerBussiness.GetUserSingleByNickName (SP_Users_SingleByNickName).
async fn user_by_nick(world: &World, nick: &str) -> Option<R> {
    rows(world, DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", nick.into())]).await.into_iter().next()
}

/// PropBag.GetItemByCategoryID(0, category, property): the first slot whose template matches.
fn item_by_category(d: &PlayerData, category: i32, property: i32) -> Option<i32> {
    d.prop.items.iter().enumerate().find_map(|(i, it)| {
        let t = it.as_ref()?.template?;
        (t.category_id == category && (property == -1 || t.property1 == property)).then_some(i as i32)
    })
}

/// PropBag.GetItemByTemplateID(0, templateId).
fn item_by_template(d: &PlayerData, template_id: i32) -> Option<i32> {
    d.prop.items.iter().position(|it| it.as_ref().map(|x| x.template_id == template_id).unwrap_or(false)).map(|i| i as i32)
}

/// Sends a bugle to Center (when `center`) and to every player, with each receiver's id as the
/// client id (the same packet object is re-stamped in C#).
fn bugle_to_all(world: &World, p: &mut Packet, center: bool) {
    if center {
        world.send_center(&mut p.clone());
    }
    for (id, c) in world.players_snapshot() {
        let mut x = p.clone();
        x.client_id = id;
        c.send(&mut x);
    }
}

/// SmallBugleHandler (71).
async fn small_bugle(world: &Arc<World>, client: &Arc<ClientHandle>, me: &GamePlayer, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let Some(place) = item_by_category(d, 11, 4) else { return Ok(()) };
    let used = d.prop.get(place).map(|i| i.template_id).unwrap_or(0);
    d.prop.remove_count_from_stack(place, 1);
    crate::bag::commit_bag(world, client, d, 1).await;
    crate::quest::fire(world, client, d, crate::quest::Ev::UsingItem { template_id: used });
    pkg.read_int()?;
    pkg.read_string()?;
    let s = pkg.read_string()?;
    if *me.last_chat.lock() + chrono::Duration::seconds(2) > now() {
        out::send_message(client, MSG_CHAT_ERROR, &tr(world, "SmallBugleHandler.Msg", &[]));
        return Ok(());
    }
    let mut p = Packet::new(71);
    p.write_int(me.id);
    p.write_string(&d.row.str("NickName"));
    p.write_string(&s);
    *me.last_chat.lock() = now();
    bugle_to_all(world, &mut p, true);
    Ok(())
}

/// BigBugleHandler (72).
async fn big_bugle(world: &Arc<World>, client: &Arc<ClientHandle>, me: &GamePlayer, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let item = item_by_template(d, num);
    if *me.last_chat.lock() + chrono::Duration::seconds(2) > now() {
        out::send_message(client, MSG_CHAT_ERROR, &tr(world, "BigBugleHandler.Msg", &[]));
        return Ok(());
    }
    let mut p = Packet::new(72);
    match item {
        Some(place) => {
            pkg.read_int()?;
            pkg.read_string()?;
            let s = pkg.read_string()?;
            let prop2 = d.prop.get(place).and_then(|x| x.template).map(|t| t.property2).unwrap_or(0);
            d.prop.remove_count_from_stack(place, 1);
            crate::bag::commit_bag(world, client, d, 1).await;
            p.write_int(prop2);
            p.write_int(me.id);
            p.write_string(&d.row.str("NickName"));
            p.write_string(&s);
        }
        None => {
            pkg.read_string()?;
            let s = pkg.read_string()?;
            if let Some(place) = item_by_category(d, 11, 4) {
                d.prop.remove_count_from_stack(place, 1);
                crate::bag::commit_bag(world, client, d, 1).await;
            }
            p.write_int(world.config.server_id);
            p.write_int(me.id);
            p.write_string(&d.row.str("NickName"));
            p.write_string(&s);
            p.write_string(&world.config.server_name);
        }
    }
    *me.last_chat.lock() = now();
    bugle_to_all(world, &mut p, true);
    crate::quest::fire(world, client, d, crate::quest::Ev::UsingItem { template_id: num });
    Ok(())
}

/// CBugleHandler (73): template 11100. C# sends it to GameServer.OtherLoginServer (the cross-zone
/// Center links; none are configured), not to the own Center.
async fn cross_bugle(world: &Arc<World>, client: &Arc<ClientHandle>, me: &GamePlayer, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let client_id = pkg.read_int()?;
    let item = item_by_template(d, 11100);
    if *me.last_chat.lock() + chrono::Duration::seconds(2) > now() {
        out::send_message(client, MSG_CHAT_ERROR, &tr(world, "GoSlow", &[]));
        return Ok(());
    }
    let Some(place) = item else { return Ok(()) };
    pkg.read_string()?;
    let s = pkg.read_string()?;
    d.prop.remove_count_from_stack(place, 1);
    crate::bag::commit_bag(world, client, d, 1).await;
    let mut p = Packet::with_client(73, client_id);
    p.write_int(world.config.server_id);
    p.write_int(me.id);
    p.write_string(&d.row.str("NickName"));
    p.write_string(&s);
    p.write_string(&world.config.server_name);
    *me.last_chat.lock() = now();
    bugle_to_all(world, &mut p, false);
    Ok(())
}

/// SendAddFriend (160/160) for a PlayerInfo row.
pub fn add_friend_packet(user: &R, relation: i32, state: bool) -> Packet {
    let mut p = Packet::with_client(160, user.i32("UserID"));
    p.write_byte(160);
    p.write_bool(state);
    if state {
        p.write_int(user.i32("UserID"));
        p.write_string(&user.str("NickName"));
        p.write_byte(user.i32("typeVIP") as u8);
        p.write_int(user.i32("VIPLevel"));
        p.write_bool(user.bool("Sex"));
        p.write_string(&user.str("Style"));
        p.write_string(&user.str("Colors"));
        p.write_string(&user.str("Skin"));
        p.write_int(if user.i32("State") == 1 { 1 } else { 0 });
        p.write_int(user.i32("Grade"));
        p.write_int(user.i32("Hide"));
        p.write_string(&user.str("ConsortiaName"));
        p.write_int(user.i32("Total"));
        p.write_int(user.i32("Escape"));
        p.write_int(user.i32("Win"));
        p.write_int(user.i32("Offer"));
        p.write_int(user.i32("Repute"));
        p.write_int(relation);
        p.write_string(&user.str("UserName"));
        p.write_int(user.i32("Nimbus"));
        p.write_int(user.i32("FightPower"));
        p.write_int(user.i32("apprenticeshipState"));
        p.write_int(user.i32("masterID"));
        p.write_string(&user.str("masterOrApprentices"));
        p.write_int(user.i32("graduatesCount"));
        p.write_string(&user.str("honourOfMaster"));
        p.write_int(user.i32("AchievementPoint"));
        p.write_string(&user.str("Honor"));
        p.write_bool(user.bool("IsMarried"));
    }
    p
}

/// IMHandler (160).
async fn im(world: &Arc<World>, client: &Arc<ClientHandle>, me: &Arc<GamePlayer>, pkg: &mut Packet) -> anyhow::Result<()> {
    let b = pkg.read_byte()?;
    match b {
        160 => {
            let text = pkg.read_string()?;
            let relation = pkg.read_int()?;
            if !(0..=1).contains(&relation) {
                return Ok(());
            }
            let online = world.client_by_nick(&text);
            let info: Option<R> = match online.as_ref().and_then(|c| c.player()) {
                // the online player's PlayerCharacter (never the sender's own lock: a player
                // adding itself reads the DB row instead, which only differs in live fields)
                Some(p) if p.id != me.id => p.data.lock().await.as_ref().map(|d| d.row.clone()),
                _ => user_by_nick(world, &text).await,
            };
            let Some(info) = info else {
                let m = format!("{}{text}", tr(world, "FriendAddHandler.Success", &[]));
                out::send_message(client, MSG_BIGBUGLE_NOTICE, &m);
                return Ok(());
            };
            let fid = info.i32("UserID");
            let cur = me.friends.lock().get(&fid).copied();
            if cur == Some(relation) {
                out::send_message(client, MSG_GM_NOTICE, &tr(world, "FriendAddHandler.Falied", &[]));
                return Ok(());
            }
            // PlayerBussiness.AddFriends (SP_Users_Friends_Add)
            let r = world
                .db
                .call(
                    DbName::Player,
                    "SP_Users_Friends_Add",
                    &[
                        ("@ID", 0.into()),
                        ("@AddDate", now().into()),
                        ("@FriendID", fid.into()),
                        ("@IsExist", true.into()),
                        ("@Remark", "".into()),
                        ("@UserID", me.id.into()),
                        ("@Relation", relation.into()),
                    ],
                )
                .await;
            if let Err(e) = r {
                tracing::error!("SP_Users_Friends_Add: {e:#}");
                return Ok(());
            }
            me.friends.lock().insert(fid, relation);
            if relation != 1 && info.i32("State") != 0 {
                let mut p = Packet::with_client(160, me.id);
                p.write_byte(166);
                p.write_int(fid);
                p.write_string(&me.nick_name().unwrap_or_default());
                p.write_bool(false);
                match &online {
                    Some(c) => c.send(&mut p),
                    None => world.send_center(&mut p),
                }
            }
            client.send(&mut add_friend_packet(&info, relation, true));
            out::send_message(client, MSG_GM_NOTICE, &tr(world, "FriendAddHandler.Success2", &[]));
        }
        161 => {
            let fid = pkg.read_int()?;
            // PlayerBussiness.DeleteFriends (SP_Users_Friends_Delete)
            match world.db.call(DbName::Player, "SP_Users_Friends_Delete", &[("@ID", fid.into()), ("@UserID", me.id.into())]).await {
                Ok(_) => {
                    me.friends.lock().remove(&fid);
                    let mut p = Packet::with_client(160, fid);
                    p.write_byte(161);
                    client.send(&mut p);
                }
                Err(e) => tracing::error!("SP_Users_Friends_Delete: {e:#}"),
            }
        }
        165 => {
            let state = pkg.read_int()?;
            let mut p = Packet::with_client(160, me.id);
            p.write_byte(165);
            p.write_int(state);
            p.write_int(me.type_vip());
            p.write_int(me.vip_level());
            p.write_bool(false);
            world.send_center(&mut p);
            change_player_state(world, me.id, state, me.consortia_id());
        }
        51 => {
            let num = pkg.read_int()?;
            let msg = pkg.read_string()?;
            pkg.read_bool()?;
            let nick = me.nick_name().unwrap_or_default();
            match world.client_of(num) {
                Some(c) => {
                    client.send(&mut one_on_one_talk(num, &nick, &msg, me.id));
                    c.send(&mut one_on_one_talk(me.id, &nick, &msg, num));
                }
                None => out::send_message(client, MSG_GM_NOTICE, &tr(world, "FriendAddHandler.Ofline", &[])),
            }
        }
        other => println!("IMPackageType.{other}"),
    }
    Ok(())
}

/// sendOneOnOneTalk: 160/51.
fn one_on_one_talk(receiver: i32, sender_nick: &str, msg: &str, player_id: i32) -> Packet {
    let mut p = Packet::with_client(160, player_id);
    p.write_byte(51);
    p.write_int(receiver);
    p.write_string(sender_nick);
    p.write_datetime(&now());
    p.write_string(msg);
    p.write_bool(false);
    p
}

/// LoginServerConnector.HandleChatPersonal (Center 37): to the receiver when it is here and has
/// not black-listed the sender (looked up by nick).
pub fn center_chat_personal(world: &World, p: &mut Packet) -> anyhow::Result<()> {
    let _num = p.read_int()?;
    let text = p.read_string()?;
    let text2 = p.read_string()?;
    let msg = p.read_string()?;
    let auto = p.read_bool()?;
    let sender = world.client_by_nick(&text2).and_then(|c| c.player()).map(|p| p.id).unwrap_or(0);
    if let Some(c) = world.client_by_nick(&text) {
        if let Some(t) = c.player() {
            if !t.is_black_friend(sender) {
                // GamePlayer.SendPrivateChat -> Out.SendPrivateChat
                let mut x = Packet::with_client(37, t.id);
                x.write_int(t.id);
                x.write_string(&text);
                x.write_string(&text2);
                x.write_string(&msg);
                x.write_bool(auto);
                c.send(&mut x);
            }
        }
    }
    Ok(())
}
