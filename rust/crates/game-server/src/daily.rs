//! Daily / login awards and event rewards (phase 5c).
//!
//! | code | C# handler | here |
//! |---|---|---|
//! | 5 | SyncSystemDateHandler | the packet back with DateTime.Now |
//! | 13 | DailyAwardHandler | 0 daily buffer (AwardMgr.AddDailyAward), 2 egg, 3 VIP box, 5 DailyLogList |
//! | 103 | DailyRecordHandler | SP_DailyRecordInfo_Single rows, each deleted |
//! | 258 | NoviceActivityGetAward | event rewards by mail |
//! | 259 | FirstRechargeGetAwardHandler | first recharge rewards by mail |

use std::sync::Arc;

use chrono::Duration;
use ddt_core::packet::Packet;
use ddt_core::DbName;

use crate::client::ClientHandle;
use crate::item::ItemInfo;
use crate::player::{rows, PlayerData};
use crate::world::{now, World};
use crate::{bag, mail, out};

/// eMessageType.GM_NOTICE.
const GM_NOTICE: i32 = 0;
/// eMailType.Manage.
const MAIL_MANAGE: i32 = 51;

/// SyncSystemDateHandler: ClearContext, WriteDateTime(Now), sent back (same code and ClientID).
pub fn sync_system_date(c: &ClientHandle, pkg: &Packet) {
    let mut p = Packet::with_client(pkg.code, pkg.client_id);
    p.write_datetime(&now());
    c.send(&mut p);
}

/// DailyRecordHandler: GetDailyRecord (SP_DailyRecordInfo_Single), 103 with (Type, Value) of
/// each, each deleted (SP_DailyRecordInfo_Delete) while the packet is written.
pub async fn daily_record(world: &World, c: &ClientHandle, d: &PlayerData) {
    let id = d.id();
    let recs = rows(world, DbName::Player, "SP_DailyRecordInfo_Single", &[("@UserID", id.into())]).await;
    let mut p = Packet::with_client(103, id);
    p.write_int(recs.len() as i32);
    for r in &recs {
        p.write_int(r.i32("Type"));
        p.write_string(&r.str("Value"));
        crate::save::call(world, "SP_DailyRecordInfo_Delete", &[("@UserID", id.into()), ("@Type", r.i32("Type").into())]).await;
    }
    c.send(&mut p);
}

/// GamePlayer.AddMedal: the medals (11408) stacked onto the prop bag's first stack from slot 1
/// (AddCountToStack + UpdateItem: one GRID_GOODS each) or a new stack (PropBag.AddTemplate);
/// medal = GetMedalNum, OnPropertiesChanged + UpdateProperties.
pub fn add_medal(c: &Arc<ClientHandle>, d: &mut PlayerData, world: &World, value: i32) -> i32 {
    if value <= 0 {
        return 0;
    }
    let id = d.id();
    let place = (1..d.prop.capacity).find(|&i| d.prop.get(i).map(|it| it.template_id == 11408).unwrap_or(false));
    match place {
        Some(i) => {
            d.prop.add_count_to_stack(i, value);
            crate::player::commit(c, id, &mut d.prop);
            d.prop.update_item(i);
            crate::player::commit(c, id, &mut d.prop);
        }
        None => {
            if let Some(t) = world.template(11408) {
                let item = ItemInfo::create_from_template(t, value, 104);
                d.prop.add_template_all(&item, value);
                crate::player::commit(c, id, &mut d.prop);
            }
        }
    }
    let medal = d.medal_num();
    d.row.set("Medal", medal);
    crate::props::on_properties_changed(c, d);
    crate::props::on_properties_changed(c, d);
    value
}

/// The item list of the award message: "Name x Count" joined by ",", a repeated entry merged
/// into its first one with its last character replaced by the number of copies.
fn item_names(names: &[String]) -> String {
    let mut a: Vec<String> = names.to_vec();
    let mut sb = String::new();
    for i in 0..a.len() {
        let mut n = 1;
        for j in i + 1..a.len() {
            if a[i].contains(a[j].as_str()) && a[j].encode_utf16().count() == a[i].encode_utf16().count() {
                n += 1;
                a[j] = j.to_string();
            }
        }
        if n > 1 {
            a[i].pop();
            a[i] += &n.to_string();
        }
        if a[i] != i.to_string() {
            a[i].push(',');
            sb += &a[i];
        }
    }
    sb
}

/// DailyAwardHandler (13).
pub async fn daily_award(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let num = pkg.read_int()?;
    let t = |k: &str| world.lang.t(k, &[]);
    let id = d.id();
    let mut sb = String::new();
    let mut money = crate::itembox::BoxMoney::default();
    let mut medal = 0;
    let mut list: Vec<ItemInfo> = Vec::new();
    match num {
        0 => {
            if add_daily_award(world, c, d) {
                if crate::save::call(world, "SP_Users_LastAward", &[("@UserID", id.into()), ("@Type", num.into())]).await.is_some() {
                    sb += &t("GameUserDailyAward.Success");
                } else {
                    sb += &t("GameUserDailyAward.Fail");
                }
            } else {
                sb += &t("GameUserDailyAward.Fail1");
            }
        }
        2 => {
            if now().date() == d.row.dt("LastGetEgg").date() {
                sb += "Bạn đã nhận 1 lần hôm nay!";
            } else {
                // AwardMgr.AddEggAward
                d.row.set("LastGetEgg", now());
                if let Some(tm) = world.template(112059) {
                    let item = ItemInfo::create_from_template(tm, 1, 113);
                    d.prop.add_template_all(&item, 1);
                    crate::player::commit(c, id, &mut d.prop);
                }
                sb += &t("GameServer.DailyEggReceive.Success");
            }
        }
        3 => {
            if d.row.bool("CanTakeVipReward") {
                let vip = d.row.i32("VIPLevel");
                // GamePlayer.LastVIPPackTime
                d.row.set("LastVIPPackTime", now());
                d.row.set("CanTakeVipReward", false);
                let Some(box_id) = world.tables.item_boxes.find_type_and_lv(2, vip).filter(|b| world.template(*b).is_some()) else {
                    anyhow::bail!("DailyAward: no VIP box for level {vip}");
                };
                let Some((items, m)) = crate::itembox::create_item_box(world, box_id) else {
                    out::send_message(c, 0, &t("Error.ChangeChannel"));
                    return Ok(());
                };
                list = items;
                // the call passes (gold, point, giftToken, medal, exp) to the overload's
                // (gold, point, giftToken, exp, honor)
                money.gold = m.gold;
                money.point = m.point;
                money.gift_token = m.gift_token;
                medal = m.exp;
                crate::save::call(
                    world,
                    "SP_UpdateUserLastVIPPackTime",
                    &[("@UserID", id.into()), ("@LastVIPPackTime", now().date().and_hms_opt(0, 0, 0).unwrap().into())],
                )
                .await;
            } else {
                sb += "Bạn đã nhận được phần thưởng hôm nay!";
            }
        }
        5 => {
            // GetDailyLogListSingle (a NULL DayLog fails the read: a new info), UpdateDailyLogList
            let row = rows(world, DbName::Player, "SP_DailyLogList_Single", &[("@UserID", id.into())]).await.into_iter().next().filter(|r| !r.is_null("DayLog"));
            let (mut day_log, mut award_log, last) = match &row {
                Some(r) => (r.str("DayLog"), r.i32("UserAwardLog"), r.dt("LastDate")),
                None => (String::new(), 0, now()),
            };
            if day_log.is_empty() {
                day_log = "True".into();
                award_log = 0;
            } else {
                day_log += ",True";
            }
            award_log += 1;
            crate::save::call(
                world,
                "SP_DailyLogList_Update",
                &[("@UserID", id.into()), ("@UserAwardLog", award_log.into()), ("@DayLog", day_log.into()), ("@LastDate", last.into())],
            )
            .await;
        }
        _ => {}
    }
    if money.point != 0 {
        sb += &format!("{}{}", money.point, t("OpenUpArkHandler.Money"));
        mail::add_money(world, c, d, money.point).await;
    }
    if money.gold != 0 {
        sb += &format!("{}{}", money.gold, t("OpenUpArkHandler.Gold"));
        bag::add_gold(c, d, money.gold);
    }
    if money.gift_token != 0 {
        sb += &format!("{}{}", money.gift_token, t("OpenUpArkHandler.GiftToken"));
        bag::add_gift_token(c, d, money.gift_token);
    }
    if medal != 0 {
        sb += &format!("{}{}", medal, t("OpenUpArkHandler.Medal"));
        add_medal(c, d, world, medal);
    }
    let mut names = Vec::new();
    for item in list {
        names.push(format!("{}x{}", item.template.map(|t| t.name.as_str()).unwrap_or(""), item.count));
        let bt = item.template.map(|t| crate::bag::template_bag_type(t.category_id)).unwrap_or(0);
        // GamePlayer.AddTemplate(item, bagType, count, RouletteTypeGet) always returns true
        mail::add_template_item_view(world, c, d, item, bt, "RouletteTypeGet").await;
    }
    sb += &item_names(&names);
    if sb.encode_utf16().count() > 1 {
        sb.pop();
        sb.push('.');
    }
    out::send_message(c, GM_NOTICE, &sb);
    Ok(())
}

/// AwardMgr.AddDailyAward: once a day (LastAward), DayLoginCount + 1 and the first type-0
/// daily award starts as a buffer of ValidDate minutes.
fn add_daily_award(world: &World, c: &ClientHandle, d: &mut PlayerData) -> bool {
    if now().date() == d.row.dt("LastAward").date() {
        return false;
    }
    d.row.set("DayLoginCount", d.row.i32("DayLoginCount") + 1);
    d.row.set("LastAward", now());
    for &(type_, tid, valid) in &world.tables.daily_award {
        if type_ == 0 && world.template(tid).is_some() {
            let b = crate::buffer::create_minutes(world, tid, valid);
            crate::buffer::start(world, c, d, b);
            return true;
        }
    }
    false
}

/// EventRewardGoodsInfo rows as items (CreateFromTemplate(.., 1, 104) with the row's fields).
async fn reward_goods(world: &World, activity: i32, sub: i32) -> Vec<ItemInfo> {
    let mut list = Vec::new();
    for r in rows(world, DbName::Game, "SP_Get_EventRewardGoods_Type", &[("@ActivityType", activity.into()), ("@SubActivityType", sub.into())]).await {
        let Some(t) = world.template(r.i32("TemplateId")) else { continue };
        let mut item = ItemInfo::create_from_template(t, 1, 104);
        item.strengthen_level = r.i32("StrengthLevel");
        item.attack_compose = r.i32("AttackCompose");
        item.defend_compose = r.i32("DefendCompose");
        item.agility_compose = r.i32("AgilityCompose");
        item.luck_compose = r.i32("LuckCompose");
        item.is_binds = r.bool("IsBind");
        item.count = r.i32("Count");
        item.valid_date = r.i32("ValidDate");
        list.push(item);
    }
    list
}

async fn reward_infos(world: &World, activity: i32, sub: i32) -> Vec<i32> {
    rows(world, DbName::Game, "SP_Get_EventRewardInfo_Type", &[("@ActivityType", activity.into()), ("@SubActivityType", sub.into())])
        .await
        .iter()
        .map(|r| r.i32("Condition"))
        .collect()
}

/// NoviceActivityGetAward (258).
pub async fn novice_activity_get_award(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    let activity = pkg.read_int()?;
    let mut sub = pkg.read_int()?;
    if d.last_open_card + Duration::milliseconds(1500) > now() {
        return Ok(());
    }
    let award_got = if sub == 1 { 1 } else { d.event_process(activity).award_got * 2 + 1 };
    sub = match award_got {
        1 => 1,
        3 => 2,
        7 => 3,
        15 => 4,
        31 => 5,
        63 => 6,
        127 => 7,
        255 => 8,
        511 => 9,
        _ => sub,
    };
    let infos = reward_infos(world, activity, sub).await;
    let goods = reward_goods(world, activity, sub).await;
    for cond in infos {
        if award_got != 999 {
            if cond <= d.event_process(activity).conditions {
                crate::player::update_event_condition_ex(world, c, d, activity, cond, false, award_got).await;
                let items = goods.iter().map(|i| i.clone_item()).collect();
                mail::send_items_to_mail(world, c, d, items, Some("Đây là thư tự động từ phần thưởng Quà Mở Máy Chủ, người chơi vui lòng không reply."), Some(&world.lang.t("Quà Mở Máy Chủ", &[])), MAIL_MANAGE).await;
            } else {
                out::send_message(c, 0, "Điều kiện không đủ! thao tác thất bại.");
            }
        }
    }
    out::send_message(c, GM_NOTICE, &world.lang.t("Nhận quà sự kiện thành công!", &[]));
    d.last_open_card = now();
    Ok(())
}

/// FirstRechargeGetAwardHandler (259).
pub async fn first_recharge_get_award(world: &World, c: &Arc<ClientHandle>, d: &mut PlayerData, pkg: &mut Packet) -> anyhow::Result<()> {
    pkg.read_int()?;
    if d.last_open_card + Duration::milliseconds(500) > now() {
        return Ok(());
    }
    let infos = reward_infos(world, 7, 1).await;
    let goods = reward_goods(world, 7, 1).await;
    if !d.row.bool("IsRecharged") || d.row.bool("IsGetAward") {
        return Ok(());
    }
    let mut translate = "FirstRechargeGetAward.Successfull";
    for _ in infos {
        if d.row.bool("IsRecharged") && !d.row.bool("IsGetAward") {
            let items = goods.iter().map(|i| i.clone_item()).collect();
            let content = world.lang.t("FirstRechargeGetAward.Content", &[]);
            let title = world.lang.t("FirstRechargeGetAward.Title", &[]);
            if !mail::send_items_to_mail(world, c, d, items, Some(&content), Some(&title), MAIL_MANAGE).await {
                translate = "FirstRechargeGetAward.Error";
                let _ = translate;
                return Ok(());
            }
            d.row.set("IsGetAward", true);
        }
    }
    out::send_update_first_recharge(c, d.row.bool("IsRecharged"), d.row.bool("IsGetAward"));
    out::send_message(c, GM_NOTICE, &world.lang.t(translate, &[]));
    d.last_open_card = now();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::item_names;

    #[test]
    fn award_names_merge() {
        let v: Vec<String> = ["Ax1", "Bx1", "Ax1"].iter().map(|s| s.to_string()).collect();
        assert_eq!(item_names(&v), "Ax2,Bx1,");
        let v: Vec<String> = ["Ax1"].iter().map(|s| s.to_string()).collect();
        assert_eq!(item_names(&v), "Ax1,");
    }
}
