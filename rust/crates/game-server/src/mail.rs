//! SqlDataProvider MailInfo and PlayerBussiness.SendMail (SP_Mail_Send), plus the mail
//! response the Center relays back (SendMailResponse 117).

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::{DbName, P};

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::PlayerData;
use crate::world::{now, World};
use crate::{out, save};

/// MailInfo (the members SendMail writes).
#[derive(Debug, Clone, Default)]
pub struct MailInfo {
    pub id: i32,
    pub sender_id: i32,
    pub sender: String,
    pub receiver_id: i32,
    pub receiver: String,
    pub title: String,
    pub content: String,
    pub annex: [String; 5],
    pub annex_name: [String; 5],
    pub gold: i32,
    pub money: i32,
    pub gift_token: i32,
    pub type_: i32,
    pub valid_date: i32,
    pub annex_remark: String,
}

/// PlayerBussiness.SendMail: SP_Mail_Send (the new ID comes back in `mail.id`), then
/// CenterServiceClient.MailNotice(ReceiverID).
pub async fn send_mail(world: &World, mail: &mut MailInfo) -> bool {
    let s = |v: &String| -> P { P::Str(v.clone()) };
    let params: Vec<(&str, P)> = vec![
        ("@ID", mail.id.into()),
        ("@Annex1", s(&mail.annex[0])),
        ("@Annex2", s(&mail.annex[1])),
        ("@Content", s(&mail.content)),
        ("@Gold", mail.gold.into()),
        ("@IsExist", true.into()),
        ("@Money", mail.money.into()),
        ("@Receiver", s(&mail.receiver)),
        ("@ReceiverID", mail.receiver_id.into()),
        ("@Sender", s(&mail.sender)),
        ("@SenderID", mail.sender_id.into()),
        ("@Title", s(&mail.title)),
        ("@IfDelS", false.into()),
        ("@IsDelete", false.into()),
        ("@IsDelR", false.into()),
        ("@IsRead", false.into()),
        ("@SendTime", now().into()),
        ("@Type", mail.type_.into()),
        ("@Annex1Name", s(&mail.annex_name[0])),
        ("@Annex2Name", s(&mail.annex_name[1])),
        ("@Annex3", s(&mail.annex[2])),
        ("@Annex4", s(&mail.annex[3])),
        ("@Annex5", s(&mail.annex[4])),
        ("@Annex3Name", s(&mail.annex_name[2])),
        ("@Annex4Name", s(&mail.annex_name[3])),
        ("@Annex5Name", s(&mail.annex_name[4])),
        ("@ValidDate", mail.valid_date.into()),
        ("@AnnexRemark", s(&mail.annex_remark)),
        ("@GiftToken", mail.gift_token.into()),
    ];
    match world.db.call(DbName::Player, "SP_Mail_Send", &params).await {
        Ok(r) => {
            mail.id = r.out_i32("ID").unwrap_or(0);
            // CenterServiceClient.MailNotice(ReceiverID): the Center sends 117 to an online receiver
            if let Err(e) = ddt_core::web::center::mail_notice(&world.http, &world.settings, mail.receiver_id).await {
                tracing::error!("Init: MailNotice: {e:#}");
            }
            true
        }
        Err(e) => {
            tracing::error!("SP_Mail_Send: {e:#}");
            false
        }
    }
}

/// AbstractPacketLib.SendMailResponse(playerID, type): code 117 to the Center, which sends it back
/// to the player's server (LoginServerConnector.HandleMailResponse forwards it to the client).
pub fn send_mail_response(world: &World, player_id: i32, type_: i32) {
    let mut p = ddt_core::packet::Packet::new(117);
    p.write_int(player_id);
    p.write_int(type_);
    world.send_center(&mut p);
}

/// eMailRespose.
pub const MAIL_RESP_RECEIVER: i32 = 1;
pub const MAIL_RESP_SEND: i32 = 2;

/// eMailType values used here.
pub const MAIL_TYPE_BUY_ITEM: i32 = 8;
pub const MAIL_TYPE_ITEM_OVERDUE: i32 = 9;
pub const MAIL_TYPE_STORE_CANEL: i32 = 13;

/// A mail as PlayerBussiness.InitMail reads it (SP_Mail_Single).
#[derive(Debug, Clone, Default)]
pub struct MailRow {
    pub m: MailInfo,
    pub is_read: bool,
    pub send_time: chrono::NaiveDateTime,
}

fn mail_from_row(r: &ddt_core::R) -> MailRow {
    MailRow {
        m: MailInfo {
            id: r.i32("ID"),
            sender_id: r.i32("SenderID"),
            sender: r.str("Sender"),
            receiver_id: r.i32("ReceiverID"),
            receiver: r.str("Receiver"),
            title: r.str("Title"),
            content: r.str("Content"),
            annex: [r.str("Annex1"), r.str("Annex2"), r.str("Annex3"), r.str("Annex4"), r.str("Annex5")],
            annex_name: [r.str("Annex1Name"), r.str("Annex2Name"), r.str("Annex3Name"), r.str("Annex4Name"), r.str("Annex5Name")],
            gold: r.i32("Gold"),
            money: r.i32("Money"),
            gift_token: r.i32("GiftToken"),
            type_: r.i32("Type"),
            valid_date: r.i32("ValidDate"),
            annex_remark: r.str("AnnexRemark"),
        },
        is_read: r.bool("IsRead"),
        send_time: r.dt("SendTime"),
    }
}

/// PlayerBussiness.GetMailSingle (SP_Mail_Single).
pub async fn get_mail_single(world: &World, user_id: i32, mail_id: i32) -> Option<MailRow> {
    match world.db.call(DbName::Player, "SP_Mail_Single", &[("@ID", mail_id.into()), ("@UserID", user_id.into())]).await {
        Ok(r) => r.rows().first().map(mail_from_row),
        Err(e) => {
            tracing::error!("SP_Mail_Single: {e:#}");
            None
        }
    }
}

/// PlayerBussiness.UpdateMail (SP_Mail_Update): true when the procedure returns 0.
pub async fn update_mail(world: &World, mail: &MailRow, old_money: i32) -> bool {
    let m = &mail.m;
    let s = |v: &String| -> P { P::Str(v.clone()) };
    let params: Vec<(&str, P)> = vec![
        ("@ID", m.id.into()),
        ("@Annex1", s(&m.annex[0])),
        ("@Annex2", s(&m.annex[1])),
        ("@Content", s(&m.content)),
        ("@Gold", m.gold.into()),
        ("@IsExist", true.into()),
        ("@Money", m.money.into()),
        ("@Receiver", s(&m.receiver)),
        ("@ReceiverID", m.receiver_id.into()),
        ("@Sender", s(&m.sender)),
        ("@SenderID", m.sender_id.into()),
        ("@Title", s(&m.title)),
        ("@IfDelS", false.into()),
        ("@IsDelete", false.into()),
        ("@IsDelR", false.into()),
        ("@IsRead", mail.is_read.into()),
        ("@SendTime", mail.send_time.into()),
        ("@Type", m.type_.into()),
        ("@OldMoney", old_money.into()),
        ("@ValidDate", m.valid_date.into()),
        ("@Annex1Name", s(&m.annex_name[0])),
        ("@Annex2Name", s(&m.annex_name[1])),
        ("@Annex3", s(&m.annex[2])),
        ("@Annex4", s(&m.annex[3])),
        ("@Annex5", s(&m.annex[4])),
        ("@Annex3Name", s(&m.annex_name[2])),
        ("@Annex4Name", s(&m.annex_name[3])),
        ("@Annex5Name", s(&m.annex_name[4])),
        ("@GiftToken", m.gift_token.into()),
    ];
    match world.db.call(DbName::Player, "SP_Mail_Update", &params).await {
        Ok(r) => r.ret() == Some(0),
        Err(e) => {
            tracing::error!("SP_Mail_Update: {e:#}");
            false
        }
    }
}

/// PlayerBussiness.GetUserItemSingle (SP_Users_Items_Single).
pub async fn get_user_item_single(world: &World, item_id: i32) -> Option<ItemInfo> {
    match world.db.call(DbName::Player, "SP_Users_Items_Single", &[("@ID", item_id.into())]).await {
        Ok(r) => r.rows().first().map(|r| ItemInfo::from_row(r, world.template(r.i32("TemplateID")))),
        Err(e) => {
            tracing::error!("SP_Users_Items_Single: {e:#}");
            None
        }
    }
}

/// ItemInfo.Name.
pub fn item_name(item: &ItemInfo) -> String {
    match item.template {
        Some(t) if t.category_id == 11 && t.property1 == 31 => t.data.clone(),
        Some(t) => t.name.clone(),
        None => String::new(),
    }
}

fn bag_type_name(bt: i32) -> String {
    match bt {
        21 => "BeadBag".into(),
        5 => "CaddyBag".into(),
        11 => "Consortia".into(),
        13 => "FarmBag".into(),
        14 => "Vegetable".into(),
        0 => "EquipBag".into(),
        3 => "FightBag".into(),
        34 => "Food".into(),
        41 => "MagicStone".into(),
        35 => "PetEgg".into(),
        1 => "PropBag".into(),
        12 => "Store".into(),
        15 => "Card".into(),
        2 => "TaskBag".into(),
        4 => "TempBag".into(),
        51 => "BankBag".into(),
        n => n.to_string(),
    }
}

/// GamePlayer.TakeOutItem(item): by BagType (prop, fight, consortia, bank), else the equip bag.
pub fn player_take_out(d: &mut PlayerData, item: &ItemInfo) -> Option<i32> {
    let bt = if matches!(item.bag_type, 1 | 3 | 11 | 51) { item.bag_type } else { 0 };
    let b = d.bag_mut(bt)?;
    let place = b.place_of(item.uid)?;
    b.take_out_at(place);
    Some(bt)
}

/// GamePlayer.SendItemsToMail(items, content, title, type): MaxCount-1 stacks are split into
/// clones of 1; mails of 5 annexes to the player himself; new items (ItemID 0) are AddGoods'ed,
/// the others taken out of their bag once their mail is sent.
pub async fn send_items_to_mail(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, items: Vec<ItemInfo>, content: Option<&str>, title: Option<&str>, type_: i32) -> bool {
    let mut list = Vec::new();
    for item in items {
        if item.max_count() == 1 {
            if let Some(t) = item.template {
                for _ in 0..item.count {
                    let mut c = ItemInfo::clone_from_template(t, &item);
                    c.count = 1;
                    list.push(c);
                }
            }
        } else {
            list.push(item);
        }
    }
    let mut result = true;
    let content = content.map(|c| crate::bag::tr(world, c, &[]));
    for chunk in list.chunks_mut(5) {
        let mut mail = MailInfo {
            title: title.map(|t| t.to_string()).unwrap_or_else(|| crate::bag::tr(world, "Game.Server.GameUtils.Title", &[])),
            receiver: d.row.str("NickName"),
            receiver_id: d.id(),
            sender: d.row.str("NickName"),
            sender_id: d.id(),
            type_,
            ..Default::default()
        };
        let mut remark = crate::bag::tr(world, "Game.Server.GameUtils.CommonBag.AnnexRemark", &[]);
        let mut remark2 = String::new();
        let mut take = Vec::new();
        for (k, it) in chunk.iter_mut().enumerate() {
            if it.item_id == 0 {
                save::add_goods(world, it).await;
            } else {
                take.push(it.clone());
            }
            if k == 0 && title.is_none() {
                mail.title = it.template.map(|t| t.name.clone()).unwrap_or_default();
            }
            let name = it.template.map(|t| t.name.clone()).unwrap_or_default();
            mail.annex[k] = it.item_id.to_string();
            remark.push_str(&format!("{}、{}x{};", k + 1, name, it.count));
            remark2.push_str(&format!("{}、{}x{};", k + 1, name, it.count));
            mail.annex_name[k] = name;
        }
        mail.annex_remark = remark;
        mail.content = match &content {
            Some(c) if !c.is_empty() => c.clone(),
            _ => remark2,
        };
        if send_mail(world, &mut mail).await {
            for it in &take {
                if let Some(bt) = player_take_out(d, it) {
                    crate::bag::commit_bag(world, client, d, bt).await;
                }
            }
        } else {
            result = false;
        }
    }
    result
}

/// GamePlayer.BagFullSendToMail.
pub async fn bag_full_send_to_mail(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, items: Vec<ItemInfo>) {
    if !items.is_empty() && send_items_to_mail(world, client, d, items, Some("Administrator"), Some("Administrator 1"), MAIL_TYPE_BUY_ITEM).await {
        send_mail_response(world, d.id(), MAIL_RESP_RECEIVER);
    }
}

/// GamePlayer.StackItemToAnother(item) || AddItem(item) for an item that is in no bag: into the
/// template's bag (the equip bag from its BeginSlot 31). Gives the item back when neither fits.
/// Ok((bag, Some(place))) when added to an empty slot, Ok((bag, None)) when stacked.
pub fn stack_or_add(world: &World, d: &mut PlayerData, mut item: ItemInfo) -> Result<(i32, Option<i32>), ItemInfo> {
    let bt = crate::bag::item_bag_type(world, &item);
    let Some(b) = d.bag_mut(bt) else { return Err(item) };
    if b.stack_item_to_another(&item) {
        item.is_exist = false;
        item.remove_type = 26;
        return Ok((bt, None));
    }
    let begin = b.begin_slot;
    let place = b.find_first_empty_slot(begin);
    b.try_add_item(item, begin).map(|_| (bt, Some(place)))
}

/// GamePlayer.AddTemplate(cloneItem) (bag = template's, count = cloneItem.Count, OtherTypeGet,
/// name "no"): AddLog, StackItemToAnother || AddItem, else BagFullSendToMail.
pub async fn add_template_item(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, item: ItemInfo) -> bool {
    let bt = item.template.map(|t| crate::bag::template_bag_type(t.category_id)).unwrap_or(0);
    add_template_item_view(world, client, d, item, bt, "OtherTypeGet").await
}

/// GamePlayer.AddTemplate(cloneItem, bagType, cloneItem.Count, gameView, "no"): the bag type only
/// shows in the log; the item goes to its own bag.
pub async fn add_template_item_view(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, item: ItemInfo, bt: i32, view: &str) -> bool {
    add_template_named(world, client, d, item, bt, view, "no").await
}

/// GamePlayer.AddTemplate(cloneItem, bagType, cloneItem.Count, gameView, Name). A Name other than
/// "no" also sends SendItemNotice (only broadcast when the item IsTips, which these items never
/// are) and the "AddTemplate.Notice" message.
pub async fn add_template_named(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, item: ItemInfo, bt: i32, view: &str, name: &str) -> bool {
    let log = format!(
        "ItemInfo: {},{},{}|eBageType: {}|Count: {}|eGameView: {view}|Name: {name}",
        item_name(&item),
        item.item_id,
        item.template_id,
        bag_type_name(bt),
        item.count
    );
    crate::shop::add_log(world, d, "AddTemplate: ", &log).await;
    let tname = item.template.map(|t| t.name.clone()).unwrap_or_else(|| "null".into());
    let count = item.count;
    let old_user = item.user_id;
    match stack_or_add(world, d, item) {
        Ok((b, Some(place))) => crate::bag::commit_added(world, client, d, b, place, old_user).await,
        Ok((b, None)) => crate::bag::commit_bag(world, client, d, b).await,
        Err(item) => bag_full_send_to_mail(world, client, d, vec![item]).await,
    }
    if name != "no" {
        out::send_message(client, 0, &crate::bag::tr(world, "AddTemplate.Notice", &[&tname, &count]));
    }
    true
}

/// WorldEventMgr.SendItemsToMail(infos, PlayerId, Nickname, title, content): MaxCount-1 stacks
/// split into clones of 1, mails of 5 annexes from "Hệ Thống" (SenderID 0, type 9); new items
/// (ItemID 0) are AddGoods'ed. The result is the last SendMail's.
pub async fn world_send_items_to_mail(world: &World, items: Vec<ItemInfo>, player_id: i32, nickname: &str, title: &str, content: Option<&str>) -> bool {
    let mut list = Vec::new();
    for item in items {
        match item.template {
            Some(t) if item.max_count() == 1 => {
                for _ in 0..item.count {
                    let mut c = ItemInfo::clone_from_template(t, &item);
                    c.count = 1;
                    list.push(c);
                }
            }
            _ => list.push(item),
        }
    }
    let mut flag = false;
    for chunk in list.chunks_mut(5) {
        let mut mail = MailInfo {
            title: title.to_string(),
            receiver: nickname.to_string(),
            receiver_id: player_id,
            sender: "Hệ Thống".into(),
            sender_id: 0,
            type_: 9,
            ..Default::default()
        };
        let mut remark = crate::bag::tr(world, "Game.Server.GameUtils.CommonBag.AnnexRemark", &[]);
        let mut remark2 = String::new();
        for (k, it) in chunk.iter_mut().enumerate() {
            if it.item_id == 0 {
                save::add_goods(world, it).await;
            }
            let name = it.template.map(|t| t.name.clone()).unwrap_or_default();
            mail.annex[k] = it.item_id.to_string();
            remark.push_str(&format!("{}、{}x{};", k + 1, name, it.count));
            remark2.push_str(&format!("{}、{}x{};", k + 1, name, it.count));
            mail.annex_name[k] = name;
        }
        mail.annex_remark = remark;
        mail.content = content.map(|c| c.to_string()).unwrap_or(remark2);
        flag = send_mail(world, &mut mail).await;
    }
    flag
}

/// UserDeleteMailHandler (112).
pub async fn delete(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut p = Packet::with_client(112, d.id());
    if !d.row.str("PasswordTwo").is_empty() {
        out::send_message(client, 0, &crate::bag::tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    let id = pkg.read_int()?;
    p.write_int(id);
    let Some(mail) = get_mail_single(world, d.id(), id).await else {
        // C#: NullReferenceException on mail.Annex1 (nothing sent)
        tracing::warn!("UserDeleteMail: mail {id} not found");
        return Ok(());
    };
    let mut has_annex = false;
    for a in &mail.m.annex {
        // GetAnnex: an annex whose item still belongs to nobody (UserID 0)
        if !a.is_empty() {
            let Ok(item_id) = a.parse::<i32>() else { break };
            if get_user_item_single(world, item_id).await.map(|i| i.user_id == 0).unwrap_or(false) {
                has_annex = true;
                break;
            }
        }
    }
    if has_annex {
        p.write_bool(false);
        send_mail_response(world, d.id(), MAIL_RESP_RECEIVER);
    } else {
        let r = world.db.call(DbName::Player, "SP_Mail_Delete", &[("@ID", id.into()), ("@UserID", d.id().into()), ("@SenderID", 0.into())]).await;
        match r {
            Ok(r) if r.ret() == Some(0) => {
                send_mail_response(world, r.out_i32("SenderID").unwrap_or(0), MAIL_RESP_RECEIVER);
                p.write_bool(true);
            }
            Ok(_) => p.write_bool(false),
            Err(e) => {
                tracing::error!("SP_Mail_Delete: {e:#}");
                p.write_bool(false);
            }
        }
    }
    client.send(&mut p);
    Ok(())
}

/// UserUpdateMailHandler (114): mark read.
pub async fn update(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut p = Packet::with_client(114, d.id());
    let id = pkg.read_int()?;
    match get_mail_single(world, d.id(), id).await {
        Some(mut m) if !m.is_read => {
            m.is_read = true;
            if m.m.type_ < 100 {
                m.m.valid_date = 72;
                m.send_time = now();
            }
            update_mail(world, &m, m.m.money).await;
            p.write_bool(true);
        }
        _ => p.write_bool(false),
    }
    client.send(&mut p);
    Ok(())
}

/// MailGetAttachHandler (113).
pub async fn get_attach(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let id = pkg.read_int()?;
    let type_ = pkg.read_byte()? as i32;
    if !d.row.str("PasswordTwo").is_empty() {
        out::send_message(client, 0, &crate::bag::tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    let mut p = Packet::with_client(113, d.id());
    let Some(mut mes) = get_mail_single(world, d.id(), id).await else {
        out::send_message(client, 1, &crate::bag::tr(world, "MailGetAttachHandler.Falied", &[]));
        return Ok(());
    };
    let old_money = mes.m.money;
    if mes.m.type_ > 100 {
        // paid mail: isPlayerWarrior check + MoneyDirect(oldMoney): not ported
        tracing::warn!("MailGetAttach: paid mail {id} (type {}) not ported", mes.m.type_);
        return Ok(());
    }
    if mes.m.receiver_id != d.id() {
        // WorldMgr.GetPlayerById(ReceiverID) is another player: not ported
        tracing::warn!("MailGetAttach: mail {id} receiver {} is not the player", mes.m.receiver_id);
        return Ok(());
    }
    if !mes.is_read {
        mes.is_read = true;
        mes.m.valid_date = 72;
        mes.send_time = now();
    }
    let mut types = Vec::new();
    let mut annex = Vec::new();
    for k in 0..5 {
        if (type_ == 0 || type_ == k as i32 + 1) && !mes.m.annex[k].is_empty() {
            types.push(k as i32 + 1);
            annex.push(std::mem::take(&mut mes.m.annex[k]));
        }
    }
    let mut gold = 0;
    let mut money = 0;
    if (type_ == 0 || type_ == 6) && mes.m.gold > 0 {
        types.push(6);
        gold = mes.m.gold;
        mes.m.gold = 0;
    }
    if (type_ == 0 || type_ == 7) && mes.m.type_ < 100 && mes.m.money > 0 {
        types.push(7);
        money = mes.m.money;
        mes.m.money = 0;
    }
    if update_mail(world, &mes, old_money).await {
        add_money(world, client, d, money).await;
        crate::bag::add_gold(client, d, gold);
        for a in &annex {
            // GetAnnex: int.Parse (a bad annex throws in C#)
            let Ok(gid) = a.parse::<i32>() else { break };
            if let Some(goods) = get_user_item_single(world, gid).await {
                add_template_item(world, client, d, goods).await;
            }
        }
    }
    p.write_int(id);
    p.write_int(types.len() as i32);
    for t in &types {
        p.write_int(*t);
    }
    client.send(&mut p);
    out::send_message(client, 0, &crate::bag::tr(world, "MailGetAttachHandler.Success", &[]));
    Ok(())
}

/// GamePlayer.AddMoney(value): AddLog + OnPropertiesChanged.
pub async fn add_money(world: &World, client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    d.row.set("Money", d.row.i32("Money") + value);
    let log = format!("Tài khoản {}nhận {}xu vào tài khoản{}", d.row.str("UserName"), value, d.row.str("NickName"));
    crate::shop::add_log(world, d, "AddMoney", &log).await;
    crate::props::on_properties_changed(client, d);
    value
}

/// UserSendMailHandler (116).
pub async fn send(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let tr = |k: &str| crate::bag::tr(world, k, &[]);
    // the early answers send the received packet back with its first content byte = false
    let echo_false = |pkg: &Packet| {
        let mut e = pkg.clone();
        e.set_offset(20);
        e.write_bool(false);
        client.send(&mut e);
    };
    if d.row.i32("Gold") < 100 {
        out::send_message(client, 0, &tr("UserSendMailHandler.GoldNotEnought"));
        echo_false(pkg);
        return Ok(());
    }
    if d.row.i32("Money") < 0 {
        out::send_message(client, 0, "Tài khoản của bạn đang bị âm xu không thể gửi thư");
        echo_false(pkg);
        return Ok(());
    }
    // IsLimitMail
    if world.prop("IsLimitMail").map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(false) {
        let limit = world.prop_i32("LimitMail");
        if d.extra.free_send_mail_count >= limit {
            out::send_message(client, 0, &format!("Số lần gửi = {limit}"));
            out::send_message(client, 0, &tr("UserSendMailHandler.IsLimitMail"));
            echo_false(pkg);
            return Ok(());
        }
        d.extra.free_send_mail_count += 1;
        d.extra.dirty = true;
    }
    let mut msg = "UserSendMailHandler.Success";
    let mut e_msg = 0;
    let mut resp = pkg.clone();
    resp.clear_context();
    let nick = pkg.read_string()?.trim().to_string();
    let title = pkg.read_string()?;
    let content = pkg.read_string()?;
    let is_pay = pkg.read_bool()?;
    let valid_date = pkg.read_int()?;
    let money = pkg.read_int()?;
    let mut annexes = [(0i32, -1i32); 4];
    for a in annexes.iter_mut() {
        a.0 = pkg.read_byte()? as i32;
        a.1 = pkg.read_int()?;
    }
    if d.extra.row.as_ref().map(|r| r.i32("coupleBossBoxNum")).unwrap_or(0) == 9 {
        out::send_message(client, 0, "Tài khoản không có quyền thực hiện chức năng này.");
        return Ok(());
    }
    if (money != 0 || annexes.iter().any(|a| a.1 != -1)) && !d.row.str("PasswordTwo").is_empty() {
        out::send_message(client, 0, &tr("Bag.Locked"));
        resp.write_bool(false);
        client.send(&mut resp);
        return Ok(());
    }
    // WorldMgr.GetClientByPlayerNickName, else GetUserSingleByNickName: (ID, NickName, State)
    let mut user: Option<(i32, String, i32)> = None;
    for c in world.players.lock().values() {
        if let Some(pl) = c.player() {
            if pl.nick_name().as_deref() == Some(nick.as_str()) {
                user = Some((pl.id, nick.clone(), 1));
            }
        }
    }
    if user.is_none() {
        if let Ok(r) = world.db.call(DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", nick.clone().into())]).await {
            user = r.rows().first().map(|r| (r.i32("UserID"), r.str("NickName"), r.i32("State")));
        }
    }
    match user {
        Some((uid, unick, ustate)) if !nick.is_empty() => {
            if unick != d.row.str("NickName") {
                save::save_into_database(world, d).await;
                let mut m = MailInfo { sender_id: d.id(), sender: d.row.str("NickName"), receiver_id: uid, receiver: unick.clone(), title, content, ..Default::default() };
                let mut items: Vec<ItemInfo> = Vec::new();
                let mut remark = tr("UserSendMailHandler.AnnexRemark");
                let mut index = 0;
                for (k, &(bt, place)) in annexes.iter().enumerate() {
                    if place == -1 {
                        continue;
                    }
                    let Some(info) = d.bag(bt).and_then(|b| b.get(place)) else { continue };
                    if info.is_binds {
                        continue;
                    }
                    m.annex_name[k] = info.template.map(|t| t.name.clone()).unwrap_or_default();
                    m.annex[k] = info.item_id.to_string();
                    items.push(info.clone());
                    index += 1;
                    remark.push_str(&format!("{index}、{}x{};", m.annex_name[k], info.count));
                }
                if is_pay {
                    if money <= 0 || m.annex[..4].iter().all(|a| a.is_empty()) {
                        return Ok(());
                    }
                    m.valid_date = if valid_date == 1 { 1 } else { 6 };
                    m.type_ = 101;
                    m.money = money;
                    index += 1;
                    remark.push_str(&format!("{index}、{}{money};", tr("UserSendMailHandler.PayMoney")));
                } else {
                    m.type_ = 1;
                    if d.row.i32("Money") >= money && money > 0 {
                        m.money = money;
                        remove_money_novice_active(client, d, money);
                        index += 1;
                        remark.push_str(&format!("{index}、{}{money};", tr("UserSendMailHandler.Money")));
                    }
                }
                if remark.chars().count() > 1 {
                    m.annex_remark = remark;
                }
                if send_mail(world, &mut m).await {
                    crate::bag::remove_gold(client, d, 100);
                    for it in &items {
                        // UserID = 0; GamePlayer.RemoveItem (IsExist = false), then IsExist = true
                        if let Some(bt) = player_remove(d, it) {
                            if let Some(r) = d.bag_mut(bt).and_then(|b| b.removed.last_mut()).filter(|r| r.uid == it.uid) {
                                r.user_id = 0;
                                r.is_exist = true;
                            }
                            // removed items commit one by one (no BeginChanges)
                            crate::bag::commit_bag(world, client, d, bt).await;
                        }
                    }
                }
                save::save_into_database(world, d).await;
                resp.write_bool(true);
                if ustate != 0 {
                    send_mail_response(world, uid, MAIL_RESP_RECEIVER);
                }
                send_mail_response(world, d.id(), MAIL_RESP_SEND);
            } else {
                msg = "UserSendMailHandler.Failed1";
                resp.write_bool(false);
            }
        }
        _ => {
            e_msg = 1;
            msg = "UserSendMailHandler.Failed2";
            resp.write_bool(false);
        }
    }
    out::send_message(client, e_msg, &tr(msg));
    client.send(&mut resp);
    Ok(())
}

/// GamePlayer.RemoveItem(item): by BagType (farm, prop, fight, consortia, bank, store, caddy),
/// else the equip bag.
fn player_remove(d: &mut PlayerData, item: &ItemInfo) -> Option<i32> {
    let bt = if matches!(item.bag_type, 13 | 1 | 3 | 11 | 51 | 12 | 5) { item.bag_type } else { 0 };
    let b = d.bag_mut(bt)?;
    let place = b.place_of(item.uid)?;
    b.remove_at(place);
    Some(bt)
}

/// GamePlayer.RemoveMoneyNoviceActive: from MoneyLock, else Money; OnPropertiesChanged +
/// UpdateProperties.
pub fn remove_money_novice_active(client: &ClientHandle, d: &mut PlayerData, value: i32) -> i32 {
    let col = if value > 0 && value <= d.row.i32("MoneyLock") {
        "MoneyLock"
    } else if value > 0 && value <= d.row.i32("Money") {
        "Money"
    } else {
        return 0;
    };
    d.row.set(col, d.row.i32(col) - value);
    crate::props::on_properties_changed(client, d);
    crate::props::on_properties_changed(client, d);
    value
}

/// PlayerInventory.SendAllItemsToMail(sender, title, type): mails of 5 annexes, SenderID 0, empty
/// content, the bag's own items taken out (no AddGoods). C#'s index is `i * 5 + j` with `i`
/// stepping by 5, so only the first 5 items are mailed when there are more. Then
/// SaveToDatabase + CommitChanges of the bag and SendMailResponse(Receiver).
pub async fn inventory_send_all_items_to_mail(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, bt: i32, sender: &str, title: &str, type_: i32) -> bool {
    let Some(b) = d.bag(bt) else { return true };
    if !b.save_to_db {
        return true;
    }
    let items: Vec<ItemInfo> = b.items.iter().flatten().cloned().collect();
    let count = items.len();
    let mut i = 0;
    while i < count {
        let mut mail = MailInfo {
            sender: sender.to_string(),
            sender_id: 0,
            receiver: d.row.str("NickName"),
            receiver_id: d.id(),
            title: title.to_string(),
            type_,
            ..Default::default()
        };
        let list: Vec<&ItemInfo> = (0..5).map(|j| i * 5 + j).filter(|&n| n < count).map(|n| &items[n]).collect();
        // PlayerInventory.SendItemsToMail(list, mail, pb)
        let mut remark = crate::bag::tr(world, "Game.Server.GameUtils.CommonBag.AnnexRemark", &[]);
        let mut taken: Vec<ItemInfo> = Vec::new();
        for (k, it) in list.iter().enumerate() {
            let Some(out) = d.bag_mut(bt).and_then(|b| b.take_out_at(it.place)) else { continue };
            let name = out.template.map(|t| t.name.clone()).unwrap_or_default();
            mail.annex[k] = out.item_id.to_string();
            remark.push_str(&format!("{}、{}x{};", k + 1, name, out.count));
            mail.annex_name[k] = name;
            taken.push(out);
        }
        mail.annex_remark = remark;
        if !send_mail(world, &mut mail).await {
            for it in taken {
                if let Some(b) = d.bag_mut(bt) {
                    let begin = b.begin_slot;
                    let _ = b.try_add_item(it, begin);
                }
            }
            break; // return false (the finally still saves and commits)
        }
        i += 5;
    }
    save::save_bag_of(world, d, bt).await;
    crate::bag::commit_bag(world, client, d, bt).await;
    send_mail_response(world, d.id(), MAIL_RESP_RECEIVER);
    true
}
