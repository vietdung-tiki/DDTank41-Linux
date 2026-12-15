//! UserBuyItemHandler (BUY_GOODS 44), ShopMgr (GetShopItemInfoById, IsOnShop, CanBuy) and
//! ItemInfo.SetItemType / GetItemPrice, GamePlayer.AddTemplate / RemoveMoney / AddLog.
//!
//! Not ported (logged): ShopID 20 (free-count shop, WorldMgr.UpdateShopFreeCount) and the guild
//! shops 11-15 (ConsortiaBussiness.GetConsortiaEuqipRiches), RemoveOffer/PetScore/Score/
//! DamageScores, quest listeners (OnPaid).

use std::sync::Arc;

use ddt_core::packet::Packet;
use ddt_core::{DbName, R};

use crate::bag::{commit_bag, find_item_equip_slot, move_item, template_bag_type, tr, MSG_BIGBUGLE, MSG_NORMAL};
use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::mail::{send_mail, send_mail_response, MailInfo, MAIL_RESP_RECEIVER};
use crate::player::PlayerData;
use crate::world::World;
use crate::{out, props};

/// ShopMgr.IsSpecialItem.
fn is_special_shop_item(id: i32) -> bool {
    matches!(id, 1100401 | 1100801 | 1101201 | 1101601)
}

/// ShopMgr.IsOnShop.
fn is_on_shop(world: &World, id: i32) -> bool {
    is_special_shop_item(id) || world.shop_show_ids.contains(&id)
}

/// ShopMgr.CanBuy for the shops that need no guild lookup.
fn can_buy(shop_id: i32, is_binds: &mut bool) -> bool {
    match shop_id {
        1..=4 => {
            *is_binds = false;
            true
        }
        20 | 72 | 91 => {
            *is_binds = true;
            true
        }
        11..=15 => {
            tracing::warn!("ShopMgr.CanBuy: guild shop {shop_id} (GetConsortiaEuqipRiches) not ported");
            false
        }
        _ => false,
    }
}

#[derive(Default)]
struct Price {
    gold: i32,
    money: i32,
    offer: i32,
    gifttoken: i32,
    pet_score: i32,
    score: i32,
    dmg_score: i32,
}

/// ItemInfo.GetItemPrice: (int)((decimal)Values * beat) per currency; a positive Prices is an
/// item template id with Values as its count.
fn item_price(prices: i32, values: i32, beat: f64, p: &mut Price) -> Option<(i32, i32)> {
    let v = (values as f64 * beat).trunc() as i32;
    match prices {
        -4 => p.gifttoken += v,
        -3 => p.offer += v,
        -2 => p.gold += v,
        -1 => p.money += v,
        -8 => p.pet_score += v,
        -6 => p.score += v,
        -9 => p.dmg_score += v,
        x if x > 0 => return Some((x, values)),
        _ => {}
    }
    None
}

/// ItemInfo.SetItemType: the three prices of the chosen unit (A/B/C = type 1/2/3).
fn set_item_type(shop: &R, type_: i32, p: &mut Price) -> Vec<(i32, i32)> {
    let unit = match type_ {
        1 => "A",
        2 => "B",
        3 => "C",
        _ => return Vec::new(),
    };
    // Beat is a decimal column
    let beat: f64 = shop.decimal_str("Beat").parse().unwrap_or(1.0);
    (1..=3).filter_map(|n| item_price(shop.i32(&format!("{unit}Price{n}")), shop.i32(&format!("{unit}Value{n}")), beat, p)).collect()
}

/// GamePlayer.GetTemplateCount: the item's own bag, from its BeginSlot.
fn template_count(world: &World, d: &PlayerData, template_id: i32) -> i32 {
    let Some(t) = world.template(template_id) else { return 0 };
    d.bag(template_bag_type(t.category_id)).map(|b| b.item_count_from_begin(template_id)).unwrap_or(0)
}

/// GamePlayer.RemoveMoney: all from MoneyLock, else all from Money (else nothing), with the
/// USE_MONEY novice events (3 and 5), then OnPropertiesChanged + UpdateProperties.
pub async fn remove_money(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, value: i32) -> i32 {
    let col = if value > 0 && value <= d.row.i32("MoneyLock") {
        "MoneyLock"
    } else if value > 0 && value <= d.row.i32("Money") {
        "Money"
    } else {
        return 0;
    };
    d.row.set(col, d.row.i32(col) - value);
    crate::player::update_event_condition_plus(world, client, d, 3, value).await;
    crate::player::update_event_condition_plus(world, client, d, 5, value).await;
    props::on_properties_changed(client, d);
    props::on_properties_changed(client, d);
    value
}

/// GamePlayer.AddLog -> PlayerBussiness.AddUserLogEvent (SP_Insert_UsersLog).
pub async fn add_log(world: &World, d: &PlayerData, type_: &str, content: &str) {
    let params = [
        ("@UserID", d.id().into()),
        ("@UserName", d.row.str("UserName").into()),
        ("@NickName", d.row.str("NickName").into()),
        ("@Type", type_.to_string().into()),
        ("@Content", content.to_string().into()),
    ];
    if let Err(e) = world.db.call(DbName::Player, "SP_Insert_UsersLog", &params).await {
        tracing::error!("SP_Insert_UsersLog: {e:#}");
    }
}

/// UserBuyItemHandler (44).
pub async fn buy(world: &World, client: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let mut price = Price::default();
    let mut e_msg = MSG_NORMAL;
    let mut msg = "UserBuyItemHandler.Success";
    let mut buyitems: Vec<ItemInfo> = Vec::new();
    // Dictionary<int,int>: insertion order kept
    let mut need: Vec<(i32, i32)> = Vec::new();
    let mut dresses = Vec::new();
    let mut places = Vec::new();
    let mut is_binds = true;
    let count = pkg.read_int()?;
    if !(1..=99).contains(&count) {
        out::send_message(client, 0, "Lỗi hệ thống. Sự cố đã được gửi đến quản trị viên.");
        tracing::error!("username: {} - hack money down (count: {count}).", d.row.str("UserName"));
        return Ok(());
    }
    for _ in 0..count {
        let goods_id = pkg.read_int()?;
        let type_ = pkg.read_int()?;
        let color = pkg.read_string()?;
        let dress = pkg.read_bool()?;
        let skin = pkg.read_string()?;
        let place = pkg.read_int()?;
        let Some(shop) = world.shop_items.get(&goods_id) else { continue };
        if !is_on_shop(world, shop.i32("ID")) {
            continue;
        }
        let shop_id = shop.i32("ShopID");
        if shop_id != 2 && can_buy(shop_id, &mut is_binds) {
            if shop_id == 20 {
                tracing::warn!("UserBuyItem: free-count shop 20 not ported");
                out::send_message(client, MSG_BIGBUGLE, &tr(world, "UserBuyItemHandler.FailByPermission2", &[]));
                return Ok(());
            }
            let Some(t) = world.template(shop.i32("TemplateID")) else {
                // C#: CreateFromTemplate(null) returns null and the next line throws
                tracing::error!("UserBuyItem: template {} missing", shop.i32("TemplateID"));
                return Ok(());
            };
            let mut item = ItemInfo::create_from_template(t, 1, 102);
            let unit = match type_ {
                1 => Some(shop.i32("AUnit")),
                2 => Some(shop.i32("BUnit")),
                3 => Some(shop.i32("CUnit")),
                _ => None,
            };
            if let Some(u) = unit {
                if shop.i32("BuyType") == 0 {
                    item.valid_date = u;
                } else {
                    item.count = u;
                }
            }
            item.color = color;
            item.skin = skin;
            item.is_binds = true;
            buyitems.push(item);
            dresses.push(dress);
            places.push(place);
            for (tid, n) in set_item_type(shop, type_, &mut price) {
                match need.iter_mut().find(|x| x.0 == tid) {
                    Some(x) => x.1 += n,
                    None => need.push((tid, n)),
                }
            }
            continue;
        }
        out::send_message(client, MSG_BIGBUGLE, &tr(world, "UserBuyItemHandler.FailByPermission", &[]));
        return Ok(());
    }
    if buyitems.is_empty() {
        return Ok(());
    }
    if !d.row.str("PasswordTwo").is_empty() {
        // HasBagPassword && IsLocked (IsLocked starts true; the unlock handler is not ported)
        out::send_message(client, 0, &tr(world, "Bag.Locked", &[]));
        return Ok(());
    }
    if need.iter().any(|&(tid, n)| tid != -9999 && template_count(world, d, tid) < n) {
        out::send_message(client, MSG_BIGBUGLE, &tr(world, "UserBuyItemHandler.NoBuyItem", &[]));
        return Ok(());
    }
    let p = &price;
    let all = [p.gold, p.money, p.offer, p.gifttoken, p.pet_score, p.score, p.dmg_score];
    if !(all.iter().all(|&v| v >= 0) && (all.iter().any(|&v| v > 0) || !need.is_empty())) {
        out::send_message(client, 0, "Lỗi hệ thống. Sự cố đã được gửi đến quản trị viên.");
        tracing::error!("username: {} - hack money down.", d.row.str("UserName"));
        return Ok(());
    }
    let r = &d.row;
    let money_before = r.i32("Money") + r.i32("MoneyLock");
    let affordable = p.gold <= r.i32("Gold")
        && p.money <= money_before
        && p.offer <= r.i32("Offer")
        && p.gifttoken <= r.i32("GiftToken")
        && p.pet_score <= r.i32("petScore")
        && p.score <= r.i32("Score")
        && p.dmg_score <= r.i32("damageScores");
    if affordable {
        remove_money(world, client, d, p.money).await;
        crate::bag::remove_gold(client, d, p.gold);
        if p.offer > 0 || p.pet_score > 0 || p.score > 0 || p.dmg_score > 0 {
            tracing::warn!("UserBuyItem: RemoveOffer/PetScore/Score/DamageScores not ported");
        }
        crate::bag::remove_gift_token(client, d, p.gifttoken);
        let money_after = d.row.i32("Money") + d.row.i32("MoneyLock");
        let s = format!(
            "money: {} | gold: {} | offter: {} | gifttoken: {} | petScore: {} | boguScore: {} | moneyBefore: {money_before} | moneyAfter: {money_after} | dmg Score: {}",
            p.money, p.gold, p.offer, p.gifttoken, p.pet_score, p.score, p.dmg_score
        );
        for &(tid, n) in &need {
            if tid != -9999 {
                // RemoveTemplateInShop: the template's bag, RemoveTemplate (its own Begin/Commit)
                if let Some(t) = world.template(tid) {
                    let bt = template_bag_type(t.category_id);
                    if d.bag_mut(bt).map(|b| b.remove_template(tid, n)).unwrap_or(false) {
                        commit_bag(world, client, d, bt).await;
                    }
                }
            }
        }
        if !need.is_empty() {
            props::on_properties_changed(client, d);
        }
        let keys: Vec<String> = need.iter().map(|x| x.0.to_string()).collect();
        let s2 = format!("{s} | itemNeed: {}", keys.join(","));
        let mut text3 = String::new();
        let mut num5 = 0usize;
        let mut mail = MailInfo::default();
        let remark0 = tr(world, "GoodsPresentHandler.AnnexRemark", &[]);
        let mut remark = remark0.clone();
        for k in 0..buyitems.len() {
            if !text3.is_empty() {
                text3.push(',');
            }
            text3.push_str(&buyitems[k].template_id.to_string());
            let item = &buyitems[k];
            let t = item.template.unwrap();
            let bt = template_bag_type(t.category_id);
            // GamePlayer.AddTemplate(cloneItem, bagType, count, backToMail: false)
            let added = !t.is_special() && d.bag_mut(bt).map(|b| b.add_template_all(item, item.count)).unwrap_or(false);
            if added {
                commit_bag(world, client, d, bt).await;
                if !dresses[k] || !t.can_equip {
                    continue;
                }
                let mut slot = find_item_equip_slot(d, t.category_id);
                if (slot == 9 || slot == 10) && (places[k] == 9 || places[k] == 10) {
                    slot = places[k];
                } else if (slot == 7 || slot == 8) && (places[k] == 7 || places[k] == 8) {
                    slot = places[k];
                }
                // EquipBag.MoveItem(buyitems[k].Place, ...): the bought object was cloned into the
                // bag, its own Place is still -1, so the move fails
                let from = item.place;
                if move_item(world, client, d, 0, from, slot, 0) {
                    commit_bag(world, client, d, 0).await;
                }
                msg = "UserBuyItemHandler.Save";
                continue;
            }
            let item = &mut buyitems[k];
            item.user_id = 0;
            if let Ok(r) = world.db.call(DbName::Player, "SP_Users_Items_Add", &item.add_params()).await {
                item.item_id = r.out_i32("ItemID").unwrap_or(0);
                item.dirty = false;
            }
            num5 += 1;
            remark.push_str(&format!("{num5}、{}x{};", t.name, item.count));
            mail.annex[num5 - 1] = item.item_id.to_string();
            mail.annex_name[num5 - 1] = t.name.clone();
            if num5 == 5 {
                num5 = 0;
                mail.annex_remark = std::mem::replace(&mut remark, remark0.clone());
                fill_buy_mail(world, d, &mut mail);
                send_mail(world, &mut mail).await;
                e_msg = MSG_BIGBUGLE;
                msg = "UserBuyItemHandler.Mail";
                mail = MailInfo::default();
            }
        }
        let content = format!("{s2} | listsBuy: {text3}");
        if num5 > 0 {
            mail.annex_remark = remark;
            fill_buy_mail(world, d, &mut mail);
            send_mail(world, &mut mail).await;
            e_msg = MSG_BIGBUGLE;
            msg = "UserBuyItemHandler.Mail";
        }
        if e_msg == MSG_BIGBUGLE {
            send_mail_response(world, d.id(), MAIL_RESP_RECEIVER);
        }
        // OnPaid: the quest conditions (achievement listeners not ported)
        let pay_goods: String = need.iter().map(|x| format!("{},", x.0)).collect();
        let ev = crate::quest::Ev::Paid { money: p.money, gold: p.gold, offer: p.offer, gift_token: p.gifttoken, pet_score: p.pet_score, goods: &pay_goods };
        crate::quest::fire(world, client, d, ev);
        add_log(world, d, "Buy Shop", &content).await;
    } else {
        let r = &d.row;
        if p.money > r.i32("Money") && p.money > 0 {
            msg = "UserBuyItemHandler.NoMoney";
        }
        if p.gold > r.i32("Gold") {
            msg = "UserBuyItemHandler.NoGold";
        }
        if p.offer > r.i32("Offer") {
            msg = "UserBuyItemHandler.NoOffer";
        }
        if p.gifttoken > r.i32("GiftToken") {
            msg = "UserBuyItemHandler.GiftToken";
        }
        if p.pet_score > r.i32("petScore") {
            msg = "UserBuyItemHandler.petScore";
        }
        if p.score > r.i32("Score") || p.dmg_score > r.i32("damageScores") {
            msg = "UserBuyItemHandler.boguScore";
        }
        e_msg = MSG_BIGBUGLE;
    }
    out::send_message(client, e_msg, &tr(world, msg, &[]));
    let mut pk = Packet::with_client(44, d.id());
    pk.write_int(1);
    pk.write_int(3);
    client.send(&mut pk);
    Ok(())
}

/// The mail fields UserBuyItemHandler sets before SendMail (type 8, to and from the buyer).
fn fill_buy_mail(world: &World, d: &PlayerData, mail: &mut MailInfo) {
    mail.content = format!("{}{}]", tr(world, "UserBuyItemHandler.Title", &[]), mail.annex_name[0]);
    mail.gold = 0;
    mail.money = 0;
    mail.receiver = d.row.str("NickName");
    mail.receiver_id = d.id();
    mail.sender = mail.receiver.clone();
    mail.sender_id = mail.receiver_id;
    mail.title = mail.content.clone();
    mail.type_ = 8;
}
