//! Small client handlers: 300 (baoltfunction, the speed-hack check) and 221 (UserSendGiftHandler).

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::DbName;

use crate::client::ClientHandle;
use crate::player::{GamePlayer, PlayerData};
use crate::world::{now, World};
use crate::{out, save};

/// Unix seconds (DateTime.UtcNow - 1970-01-01, truncated).
pub fn unix_now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// baoltfunction (300): `int code`, only 0 (CheckSpeedHack) does anything.
pub async fn baolt_function(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let code = pkg.read_int()?;
    if code == 0 {
        check_speed_hack(world, client, d).await;
    }
    Ok(())
}

/// baoltfunction.CheckSpeedHack: the client sends 300 every 5 minutes; one sooner than
/// 5 min - 15 s after the last one (or after login) bans the account for 20 minutes.
async fn check_speed_hack(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData) {
    let minuspercheck = 5i64;
    let thetimenow = unix_now();
    if thetimenow - d.time_check_hack < minuspercheck * 60 - 15 {
        println!("Hack Speed detect: {}", d.row.str("UserName"));
        out::send_message(client, 0, "Bạn bị tạm khoá 20 phút do sử dụng cỗ máy thời gian!");
        // WorldMgr.SendSysNotice(string): code 10 [3, msg] to this server's players only
        let msg = format!(
            "[Hệ thống] [{}] Phát hiện người chơi [{}] sử dụng cỗ máy thời gian, tài khoản bị giam ở TVA 20 phút.",
            world.config.zone_name,
            d.row.str("NickName")
        );
        let mut p = Packet::new(10);
        p.write_int(3);
        p.write_string(&msg);
        let clients: Vec<_> = world.players.lock().values().cloned().collect();
        for c in clients {
            c.send(&mut p.clone());
        }
        crate::shop::add_log(world, d, "Speed", "Bug speed with cheat").await;
        // SaveIntoDatabase + SavePlayerInfo
        save::save_into_database(world, d).await;
        forbid_player_by_user_id(world, d.id(), now() + chrono::Duration::minutes(20), true, "Hack speed").await;
        client.disconnect();
    } else {
        d.time_check_hack = thetimenow;
        let mut p = Packet::new(300);
        p.write_int(0);
        client.send(&mut p);
    }
}

/// ManageBussiness.ForbidPlayerByUserID -> ForbidPlayer: SP_Admin_ForbidUser (UserID is INOUT);
/// with isExist false the Center kicks the user (no caller here passes false).
pub async fn forbid_player_by_user_id(world: &World, user_id: i32, date: chrono::NaiveDateTime, is_exist: bool, reason: &str) -> bool {
    let params = [
        ("@UserName", "".into()),
        ("@NickName", "".into()),
        ("@UserID", user_id.into()),
        ("@ForbidDate", date.into()),
        ("@IsExist", is_exist.into()),
        ("@ForbidReason", reason.to_string().into()),
    ];
    match world.db.call(DbName::Player, "SP_Admin_ForbidUser", &params).await {
        Ok(r) => {
            let id = r.out_i32("UserID").unwrap_or(0);
            if id > 0 && !is_exist {
                tracing::warn!("ForbidPlayer: KitoffUser({id}) not ported");
            }
            id > 0
        }
        Err(e) => {
            tracing::error!("SP_Admin_ForbidUser: {e:#}");
            false
        }
    }
}

/// UserSendGiftHandler (221): `string nick, int shopId, int count, int _`. Buys `count` of a
/// shop item (AValue1 money each) as a gift: SP_Users_Gift_Add, the receiver's charmGP
/// += Property2 * count (SP_Users_UpdateCharmGP), a type 55 mail; answers 221 [true].
pub async fn user_send_gift(world: &World, client: &Arc<ClientHandle>, player: &GamePlayer, pkg: &mut Packet) -> anyhow::Result<()> {
    let text = pkg.read_string()?;
    let id = pkg.read_int()?;
    let num = pkg.read_int()?;
    pkg.read_int()?;
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    // the receiver's online client, updated after the sender's lock is released
    let mut online_update: Option<(Arc<ClientHandle>, i32)> = None;
    {
        let mut g = player.data.lock().await;
        let Some(d) = g.as_mut() else { return Ok(()) };
        if text == d.row.str("NickName") || num <= 0 || num > 9999 {
            return Ok(());
        }
        let Some(shop) = world.shop_items.get(&id) else { return Ok(()) };
        let a_value1 = shop.i32("AValue1");
        if a_value1 <= 0 {
            return Ok(());
        }
        let template_id = shop.i32("TemplateID");
        // WorldMgr.GetClientByPlayerNickName, else GetUserSingleByNickName
        let online = world.client_by_nick(&text);
        let receiver: Option<(i32, String)> = match &online {
            Some(c) => c.player().map(|p| (p.id, text.clone())),
            None => crate::player::rows(world, DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", text.clone().into())])
                .await
                .first()
                .map(|r| (r.i32("UserID"), r.str("NickName"))),
        };
        let Some((rid, rnick)) = receiver else {
            out::send_message(client, 0, &tr("GoodsPresentHandler.NoUser"));
            return Ok(());
        };
        let value = a_value1.wrapping_mul(num);
        if crate::shop::remove_money(world, client, d, value).await <= 0 {
            out::send_message(client, 0, &tr("GoodsPresentHandler.NoMoney"));
            return Ok(());
        }
        // C# NREs here when the shop row's template is missing (the money is already gone)
        let Some(t) = world.template(template_id) else {
            tracing::error!("UserSendGift: no template {template_id} for shop item {id}");
            return Ok(());
        };
        let num2 = t.property2.wrapping_mul(num);
        let gift = [("@SenderID", d.id().into()), ("@ReceiverID", rid.into()), ("@TemplateID", t.template_id.into()), ("@Count", num.into())];
        if let Err(e) = world.db.call(DbName::Player, "SP_Users_Gift_Add", &gift).await {
            tracing::error!("SP_Users_Gift_Add: {e:#}");
        }
        if let Err(e) = world.db.call(DbName::Player, "SP_Users_UpdateCharmGP", &[("@UserID", rid.into()), ("@CharmGP", num2.into())]).await {
            tracing::error!("SP_Users_UpdateCharmGP: {e:#}");
        }
        let mut m = crate::mail::MailInfo {
            sender_id: d.id(),
            sender: d.row.str("NickName"),
            receiver_id: rid,
            receiver: rnick,
            title: tr("UserGiftSystem.MailTitle"),
            content: format!("{}{}{}]", d.row.str("NickName"), tr("GoodsPresentHandler.Content"), t.name),
            type_: 55,
            ..Default::default()
        };
        if crate::mail::send_mail(world, &mut m).await {
            if let Some(c) = online {
                online_update = Some((c, num2));
            }
        }
    }
    if let Some((c, num2)) = online_update {
        if let Some(p) = c.player() {
            let mut g = p.data.lock().await;
            if let Some(rd) = g.as_mut() {
                let charm = rd.row.i32("charmGP") + num2;
                rd.row.set("charmGP", charm);
                out::send_update_public_player(&c, rd);
                crate::mail::send_mail_response(world, rd.id(), 4); // eMailRespose.Gift
            }
        }
    }
    let mut p = Packet::new(221);
    p.write_bool(true);
    client.send(&mut p);
    out::send_message(client, 0, &tr("GoodsPresentHandler.Success"));
    Ok(())
}
