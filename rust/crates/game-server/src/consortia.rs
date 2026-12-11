//! Phase 4, guilds: CONSORTIA_CMD (129) through ConsortiaLogicProcessor and its handlers, the
//! Center guild relays (128 ConsortiaResponse, 130 ConsortiaCreate) and the part of ConsortiaMgr
//! they read (the guild levels). Ported sub-codes: 0 tryin, 1 create, 2 disband, 3 renegade/kick,
//! 4 tryin pass, 5 tryin delete, 6 riches offer, 7 apply state, 14 description, 15 placard,
//! 20 chat. The others are logged (duties, invites, ban chat, remarks, grades, chairman change,
//! level up, tasks, donate, equip control, skills, mail, badges, boss).

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use ddt_core::packet::Packet;
use ddt_core::DbName;
use parking_lot::Mutex;

use crate::bag::tr;
use crate::client::ClientHandle;
use crate::out;
use crate::player::{rows, GamePlayer, PlayerData};
use crate::world::{now, World};

// eMessageType
const MSG_NORMAL: i32 = 0;
const MSG_GM_NOTICE: i32 = 0;

/// ConsortiaMgr._consortia (only the level is kept) and ConsortiaExtraMgr's level table.
#[derive(Default)]
struct Mgr {
    /// ConsortiaID -> Level of the existing guilds (SP_Consortia_All, then AddConsortia).
    consortia: HashMap<i32, i32>,
    /// Level -> (NeedGold, Count (MaxCount), Riches): SP_Consortia_Level_All.
    levels: HashMap<i32, (i32, i32, i32)>,
}

static MGR: OnceLock<Mutex<Mgr>> = OnceLock::new();

fn mgr() -> &'static Mutex<Mgr> {
    MGR.get_or_init(|| Mutex::new(Mgr::default()))
}

/// ConsortiaMgr.Init (the guilds) + ConsortiaExtraMgr.Init (the levels).
pub async fn init(world: &World) -> bool {
    let mut m = Mgr::default();
    for r in rows(world, DbName::Player, "SP_Consortia_All", &[]).await {
        if r.bool("IsExist") {
            m.consortia.entry(r.i32("ConsortiaID")).or_insert(r.i32("Level"));
        }
    }
    for r in rows(world, DbName::Player, "SP_Consortia_Level_All", &[]).await {
        m.levels.entry(r.i32("Level")).or_insert((r.i32("NeedGold"), r.i32("Count"), r.i32("Riches")));
    }
    let ok = !m.levels.is_empty();
    *mgr().lock() = m;
    ok
}

/// PlayerInfo.ClearConsortia.
fn clear_consortia_info(d: &mut PlayerData) {
    for k in [
        "ConsortiaID", "RichesOffer", "ConsortiaRepute", "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor", "RichesRob",
        "DutyLevel", "Right", "AddDayGP", "AddWeekGP", "AddDayOffer", "AddWeekOffer", "ConsortiaRiches",
    ] {
        d.row.set(k, 0);
    }
    d.row.set("ConsortiaName", "");
    d.row.set("DutyName", "");
}

/// GamePlayer.ClearConsortia(isclear): with an empty guild bag nothing else happens; with items
/// C# calls OnPropertiesChanged and mails the guild bag (SendAllItemsToMail): not ported.
fn clear_consortia(me: &GamePlayer, d: &mut PlayerData, isclear: bool) {
    if isclear {
        clear_consortia_info(d);
        me.set_consortia_id(0);
    }
    if d.row.i32("ConsortiaID") == 0 && d.consortia_bag.items.iter().any(|x| x.is_some()) {
        tracing::warn!("ClearConsortia: mailing the guild bag of {} is not ported", me.id);
    }
}

fn cmd(sub: u8) -> Packet {
    let mut p = Packet::new(129);
    p.write_byte(sub);
    p
}

/// ConsortiaHandler (129) -> ConsortiaLogicProcessor.OnGameData.
pub async fn handle(world: &Arc<World>, client: &Arc<ClientHandle>, me: &Arc<GamePlayer>, pkg: &mut Packet) -> anyhow::Result<()> {
    let sub = pkg.read_int()?;
    if sub == 20 {
        return chat(world, client, me, pkg).await;
    }
    let mut g = me.data.lock().await;
    let Some(d) = g.as_mut() else { return Ok(()) };
    let cid = d.row.i32("ConsortiaID");
    let nick = d.row.str("NickName");
    match sub {
        // ConsortiaTryin
        0 => {
            if cid != 0 {
                return Ok(());
            }
            let num = pkg.read_int()?;
            let mut msg = "ConsortiaApplyLoginHandler.ADD_Failed";
            let mut ok = false;
            let r = world
                .db
                .call(
                    DbName::Player,
                    "SP_ConsortiaApplyUser_Add",
                    &[
                        ("@ID", 0.into()),
                        ("@ApplyDate", now().into()),
                        ("@ConsortiaID", num.into()),
                        ("@ConsortiaName", "".into()),
                        ("@IsExist", true.into()),
                        ("@Remark", "".into()),
                        ("@UserID", me.id.into()),
                        ("@UserName", nick.clone().into()),
                    ],
                )
                .await;
            match r.map(|r| r.ret()) {
                Ok(Some(0)) => {
                    msg = if num != 0 { "ConsortiaApplyLoginHandler.ADD_Success" } else { "ConsortiaApplyLoginHandler.DELETE_Success" };
                    ok = true;
                }
                Ok(Some(2)) => msg = "ConsortiaBussiness.AddConsortiaApplyUsers.Msg2",
                Ok(Some(6)) => msg = "ConsortiaBussiness.AddConsortiaApplyUsers.Msg6",
                Ok(Some(7)) => msg = "ConsortiaBussiness.AddConsortiaApplyUsers.Msg7",
                Ok(_) => {}
                Err(e) => tracing::error!("SP_ConsortiaApplyUser_Add: {e:#}"),
            }
            let mut p = cmd(0);
            p.write_int(num);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsortiaCreate
        1 => {
            if cid != 0 {
                return Ok(());
            }
            let level = mgr().lock().levels.get(&1).copied();
            let text = pkg.read_string()?;
            if text.is_empty() || text.len() > 12 {
                out::send_message(client, MSG_GM_NOTICE, &tr(world, "ConsortiaCreateHandler.Long", &[]));
                return Ok(());
            }
            // a missing level-1 row throws NullReferenceException in C# (no answer)
            let Some((need_gold, max_count, riches)) = level else { return Ok(()) };
            let (mut ok, mut id) = (false, 0);
            let mut msg = "ConsortiaCreateHandler.Failed";
            let (mut duty_level, mut duty_name, mut right) = (0, String::new(), 0);
            let (money_need, grade_need) = (500, 5);
            if d.row.i32("Gold") >= need_gold && d.row.i32("Grade") >= grade_need && d.row.i32("Money") + d.row.i32("MoneyLock") >= money_need {
                let r = world
                    .db
                    .call(
                        DbName::Player,
                        "SP_Consortia_Add",
                        &[
                            ("@ConsortiaID", 0.into()),
                            ("@BuildDate", now().into()),
                            ("@CelebCount", 0.into()),
                            ("@ChairmanID", me.id.into()),
                            ("@ChairmanName", nick.clone().into()),
                            ("@ConsortiaName", text.clone().into()),
                            ("@CreatorID", me.id.into()),
                            ("@CreatorName", nick.clone().into()),
                            ("@Description", "".into()),
                            ("@Honor", 0.into()),
                            ("@IP", "".into()),
                            ("@IsExist", true.into()),
                            ("@Level", 1.into()),
                            ("@MaxCount", max_count.into()),
                            ("@Placard", "".into()),
                            ("@Port", 0.into()),
                            ("@Repute", 0.into()),
                            ("@Count", 1.into()),
                            ("@Riches", riches.into()),
                            ("@tempDutyLevel", 0.into()),
                            ("@tempDutyName", "".into()),
                            ("@tempRight", 0.into()),
                        ],
                    )
                    .await;
                match r {
                    Ok(r) if r.ret() == Some(0) => {
                        id = r.out_i32("ConsortiaID").unwrap_or(0);
                        duty_level = r.out_i32("tempDutyLevel").unwrap_or(0);
                        duty_name = r.out_str("tempDutyName").unwrap_or_default();
                        right = r.out_i32("tempRight").unwrap_or(0);
                        set_consortia_id(d, id);
                        d.row.set("ConsortiaName", text.clone());
                        d.row.set("DutyLevel", duty_level);
                        d.row.set("DutyName", duty_name.clone());
                        d.row.set("Right", right);
                        d.row.set("ConsortiaLevel", 1);
                        me.set_consortia_id(id);
                        crate::bag::remove_gold(client, d, need_gold);
                        crate::shop::remove_money(world, client, d, money_need).await;
                        msg = "ConsortiaCreateHandler.Success";
                        ok = true;
                        // LoginServer.SendConsortiaCreate
                        let mut c = Packet::new(130);
                        c.write_int(id);
                        c.write_int(d.row.i32("Offer"));
                        c.write_string(&text);
                        world.send_center(&mut c);
                    }
                    Ok(r) if r.ret() == Some(2) => msg = "ConsortiaBussiness.AddConsortia.Msg2",
                    Ok(_) => {}
                    Err(e) => tracing::error!("SP_Consortia_Add: {e:#}"),
                }
            }
            let mut p = cmd(1);
            p.write_string(&text);
            p.write_bool(ok);
            p.write_int(id);
            p.write_string(&text);
            p.write_string(&tr(world, msg, &[]));
            p.write_int(duty_level);
            p.write_string(&duty_name);
            p.write_int(right);
            client.send(&mut p);
        }
        // ConsortiaDisband
        2 => {
            if cid == 0 {
                return Ok(());
            }
            if !crate::bag::is_pass_check_code(world, d) {
                // ShowCheckCode (the captcha, 200): not ported
                tracing::warn!("ConsortiaDisband: ShowCheckCode not ported");
                return Ok(());
            }
            let name = d.row.str("ConsortiaName");
            let mut ok = false;
            let mut msg = "ConsortiaDisbandHandler.Failed";
            match world.db.call(DbName::Player, "SP_Consortia_Delete", &[("@ConsortiaID", cid.into()), ("@UserID", me.id.into())]).await {
                Ok(r) if r.ret() == Some(0) => {
                    ok = true;
                    msg = "ConsortiaDisbandHandler.Success1";
                    clear_consortia(me, d, true);
                    let mut c = Packet::new(128);
                    c.write_byte(2);
                    c.write_int(cid);
                    world.send_center(&mut c);
                }
                Ok(r) if r.ret() == Some(2) => msg = "ConsortiaBussiness.DeleteConsortia.Msg2",
                Ok(r) if r.ret() == Some(3) => msg = "ConsortiaBussiness.DeleteConsortia.Msg3",
                Ok(_) => {}
                Err(e) => tracing::error!("SP_Consortia_Delete: {e:#}"),
            }
            let mut temp = tr(world, msg, &[]);
            if msg == "ConsortiaDisbandHandler.Success1" {
                temp += &name;
                temp += &tr(world, "ConsortiaDisbandHandler.Success2", &[]);
            }
            let mut p = cmd(2);
            if ok {
                p.write_bool(true);
            }
            p.write_int(me.id);
            p.write_string(&temp);
            client.send(&mut p);
        }
        // ConsortiaRenegade (leave, or kick another member)
        3 => {
            if cid == 0 {
                return Ok(());
            }
            let id = pkg.read_int()?;
            let own = id == me.id;
            let mut msg = if own { "ConsortiaUserDeleteHandler.ExitFailed" } else { "ConsortiaUserDeleteHandler.KickFailed" };
            let mut ok = false;
            let r = world
                .db
                .call(DbName::Player, "SP_ConsortiaUser_Delete", &[("@UserID", me.id.into()), ("@KickUserID", id.into()), ("@ConsortiaID", cid.into()), ("@NickName", "".into())])
                .await;
            match r {
                Ok(r) if r.ret() == Some(0) => {
                    let nick_name = r.out_str("NickName").unwrap_or_default();
                    msg = if own { "ConsortiaUserDeleteHandler.ExitSuccess" } else { "ConsortiaUserDeleteHandler.KickSuccess" };
                    if own {
                        clear_consortia(me, d, true);
                        crate::mail::send_mail_response(world, me.id, crate::mail::MAIL_RESP_RECEIVER);
                    }
                    let mut c = Packet::new(128);
                    c.write_byte(3);
                    c.write_int(id);
                    c.write_int(cid);
                    c.write_bool(!own);
                    c.write_string(&nick_name);
                    c.write_string(&nick);
                    world.send_center(&mut c);
                    ok = true;
                }
                Ok(r) => {
                    if let Some(m) = match r.ret() {
                        Some(2) => Some("ConsortiaBussiness.DeleteConsortiaUser.Msg2"),
                        Some(3) => Some("ConsortiaBussiness.DeleteConsortiaUser.Msg3"),
                        Some(4) => Some("ConsortiaBussiness.DeleteConsortiaUser.Msg4"),
                        Some(5) => Some("ConsortiaBussiness.DeleteConsortiaUser.Msg5"),
                        _ => None,
                    } {
                        msg = m;
                    }
                }
                Err(e) => tracing::error!("SP_ConsortiaUser_Delete: {e:#}"),
            }
            let mut p = cmd(3);
            p.write_int(id);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsortiaTryinPass
        4 => {
            if cid == 0 {
                return Ok(());
            }
            let num = pkg.read_int()?;
            let mut ok = false;
            let mut msg = "ConsortiaApplyLoginPassHandler.Failed";
            let r = world
                .db
                .call(
                    DbName::Player,
                    "SP_ConsortiaApplyUser_Pass",
                    &[
                        ("@ID", num.into()),
                        ("@UserID", me.id.into()),
                        ("@UserName", nick.clone().into()),
                        ("@ConsortiaID", cid.into()),
                        ("@tempID", 0.into()),
                        ("@tempName", "".into()),
                        ("@tempDutyID", 0.into()),
                        ("@tempDutyName", "".into()),
                        ("@tempOffer", 0.into()),
                        ("@tempRichesOffer", 0.into()),
                        ("@tempRichesRob", 0.into()),
                        ("@tempLastDate", now().into()),
                        ("@tempWin", 0.into()),
                        ("@tempTotal", 0.into()),
                        ("@tempEscape", 0.into()),
                        ("@tempGrade", 0.into()),
                        ("@tempLevel", 0.into()),
                        ("@tempCUID", 0.into()),
                        ("@tempState", 0.into()),
                        ("@tempSex", false.into()),
                        ("@tempDutyRight", 0.into()),
                        ("@tempConsortiaRepute", 0.into()),
                        // C# passes consortiaRepute (0) for the login name too
                        ("@tempLoginName", "0".into()),
                    ],
                )
                .await;
            match r {
                Ok(r) if r.ret() == Some(0) => {
                    msg = "ConsortiaApplyLoginPassHandler.Success";
                    ok = true;
                    let uid = r.out_i32("tempID").unwrap_or(0);
                    if uid != 0 {
                        let o = |k: &str| r.out_i32(k).unwrap_or(0);
                        let last = r.out_str("tempLastDate").and_then(|s| ddt_core::db::parse_net_date(&s)).unwrap_or_else(now);
                        // LoginServer.SendConsortiaUserPass(isInvite: false)
                        let mut c = Packet::with_client(128, me.id);
                        c.write_byte(1);
                        c.write_int(o("tempCUID"));
                        c.write_bool(false);
                        c.write_int(cid);
                        c.write_string(&d.row.str("ConsortiaName"));
                        c.write_int(uid);
                        c.write_string(&r.out_str("tempName").unwrap_or_default());
                        c.write_int(me.id);
                        c.write_string(&nick);
                        c.write_int(o("tempDutyID"));
                        c.write_string(&r.out_str("tempDutyName").unwrap_or_default());
                        c.write_int(o("tempOffer"));
                        c.write_int(o("tempRichesOffer"));
                        c.write_int(o("tempRichesRob"));
                        c.write_datetime(&last);
                        c.write_int(o("tempGrade"));
                        c.write_int(o("tempLevel"));
                        c.write_int(o("tempState"));
                        // C# `info.Sex = (bool)sqlParameters[20].Value` throws InvalidCastException: p_tempSex
                        // is INT in the MariaDB proc, so Sql_DbObject.CopyOutputs boxes an Int32. The catch
                        // logs it and the call still returns true. Sex, Right, consortiaRepute and LoginName
                        // keep their defaults (false, 0, 0, "").
                        c.write_bool(false);
                        c.write_int(0);
                        c.write_int(o("tempWin"));
                        c.write_int(o("tempTotal"));
                        c.write_int(o("tempEscape"));
                        c.write_int(0);
                        c.write_string("");
                        // ConsortiaUserInfo.FightPower / AchievementPoint / honor / UseOffer: not set
                        c.write_int(0);
                        c.write_int(0);
                        c.write_string("");
                        c.write_int(0);
                        world.send_center(&mut c);
                    }
                }
                Ok(r) => {
                    if let Some(m) = match r.ret() {
                        Some(2) => Some("ConsortiaBussiness.PassConsortiaApplyUsers.Msg2"),
                        Some(3) => Some("ConsortiaBussiness.PassConsortiaApplyUsers.Msg3"),
                        Some(6) => Some("ConsortiaBussiness.PassConsortiaApplyUsers.Msg6"),
                        _ => None,
                    } {
                        msg = m;
                    }
                }
                Err(e) => tracing::error!("SP_ConsortiaApplyUser_Pass: {e:#}"),
            }
            let mut p = cmd(4);
            p.write_int(num);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsortiaTryinDel
        5 => {
            let num = pkg.read_int()?;
            let mut ok = false;
            let mut msg = "ConsortiaApplyAllyDeleteHandler.Failed";
            match world.db.call(DbName::Player, "SP_ConsortiaApplyUser_Delete", &[("@ID", num.into()), ("@UserID", me.id.into()), ("@ConsortiaID", cid.into())]).await {
                Ok(r) if r.ret() == Some(0) || r.ret() == Some(3) => {
                    // C# tests Player.PlayerCharacter.ID == 0 (never true): always Success2
                    msg = "ConsortiaApplyAllyDeleteHandler.Success2";
                    ok = true;
                }
                Ok(r) if r.ret() == Some(2) => msg = "ConsortiaBussiness.DeleteConsortiaApplyUsers.Msg2",
                Ok(_) => {}
                Err(e) => tracing::error!("SP_ConsortiaApplyUser_Delete: {e:#}"),
            }
            let mut p = cmd(5);
            p.write_int(num);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsortiaRichesOffer
        6 => {
            if cid == 0 {
                return Ok(());
            }
            let money = pkg.read_int()?;
            if d.row.bool("HasBagPassword") && d.row.bool("IsLocked") {
                out::send_message(client, MSG_NORMAL, &tr(world, "Bag.Locked", &[]));
                return Ok(());
            }
            if money < 1 || d.row.i32("Money") < money {
                out::send_message(client, MSG_NORMAL, &tr(world, "ConsortiaRichesOfferHandler.NoMoney", &[]));
                return Ok(());
            }
            let mut riches = money / 2;
            if riches <= 0 {
                out::send_message(client, MSG_NORMAL, &tr(world, "ConsortiaRichesOfferHandler.RichIsNotFound", &[&2]));
                return Ok(());
            }
            let mut ok = false;
            let mut msg = "ConsortiaRichesOfferHandler.Failed";
            let r = world
                .db
                .call(DbName::Player, "SP_Consortia_Riches_Add", &[("@ConsortiaID", cid.into()), ("@Riches", riches.into()), ("@Type", 5.into()), ("@UserName", nick.clone().into())])
                .await;
            match r {
                Ok(r) => {
                    riches = r.out_i32("Riches").unwrap_or(riches);
                    if r.ret() == Some(0) {
                        ok = true;
                        d.row.set("RichesOffer", d.row.i32("RichesOffer") + riches);
                        d.row.set("RichesRob", d.row.i32("RichesRob") + riches);
                        crate::shop::remove_money(world, client, d, money).await;
                        msg = "ConsortiaRichesOfferHandler.Successed";
                        let mut c = Packet::new(128);
                        c.write_byte(9);
                        c.write_int(cid);
                        c.write_int(me.id);
                        c.write_string(&nick);
                        c.write_int(riches);
                        world.send_center(&mut c);
                    }
                }
                Err(e) => tracing::error!("SP_Consortia_Riches_Add: {e:#}"),
            }
            let mut p = cmd(6);
            p.write_int(money);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsotiaApplyState
        7 => {
            if cid == 0 {
                return Ok(());
            }
            let flag = pkg.read_bool()?;
            let mut ok = false;
            let mut msg = "CONSORTIA_APPLY_STATE.Failed";
            match world.db.call(DbName::Player, "SP_Consortia_Apply_State", &[("@ConsortiaID", cid.into()), ("@UserID", me.id.into()), ("@State", flag.into())]).await {
                Ok(r) if r.ret() == Some(0) => {
                    msg = "CONSORTIA_APPLY_STATE.Success";
                    ok = true;
                }
                Ok(r) if r.ret() == Some(2) => msg = "ConsortiaBussiness.UpdateConsotiaApplyState.Msg2",
                Ok(_) => {}
                Err(e) => tracing::error!("SP_Consortia_Apply_State: {e:#}"),
            }
            let mut p = cmd(7);
            p.write_bool(flag);
            p.write_bool(ok);
            p.write_string(&tr(world, msg, &[]));
            client.send(&mut p);
        }
        // ConsortiaDescriptionUpdate / ConsortiaPlacardUpdate (no ConsortiaID check in C#)
        14 | 15 => {
            let text = pkg.read_string()?;
            let (key, proc_, col) = if sub == 14 {
                ("ConsortiaDescriptionUpdateHandler", "SP_ConsortiaDescription_Update", "@Description")
            } else {
                ("ConsortiaPlacardUpdateHandler", "SP_ConsortiaPlacard_Update", "@Placard")
            };
            if text.len() > 300 {
                out::send_message(client, MSG_GM_NOTICE, &tr(world, &format!("{key}.Long"), &[]));
                return Ok(());
            }
            let mut ok = false;
            let mut msg = format!("{key}.Failed");
            match world.db.call(DbName::Player, proc_, &[("@ConsortiaID", cid.into()), ("@UserID", me.id.into()), (col, text.clone().into())]).await {
                Ok(r) if r.ret() == Some(0) => {
                    msg = format!("{key}.Success");
                    ok = true;
                }
                Ok(r) if r.ret() == Some(2) => {
                    msg = if sub == 14 { "ConsortiaBussiness.UpdateConsortiaDescription.Msg2" } else { "ConsortiaBussiness.UpdateConsortiaPlacard.Msg2" }.to_string()
                }
                Ok(_) => {}
                Err(e) => tracing::error!("{proc_}: {e:#}"),
            }
            let mut p = cmd(sub as u8);
            p.write_string(&text);
            p.write_bool(ok);
            p.write_string(&tr(world, &msg, &[]));
            client.send(&mut p);
        }
        other => {
            // the other ConsortiaPackageType handlers are not ported yet
            tracing::warn!("CONSORTIA_CMD {other}: not ported");
        }
    }
    Ok(())
}

/// ConsortiaChat (129/20): the client packet itself (client id = sender, ConsortiaID appended) to
/// every guild member here, then to Center.
async fn chat(world: &Arc<World>, client: &Arc<ClientHandle>, me: &Arc<GamePlayer>, pkg: &mut Packet) -> anyhow::Result<()> {
    let (cid, ban) = match me.data.lock().await.as_ref() {
        Some(d) => (d.row.i32("ConsortiaID"), d.row.bool("IsBanChat")),
        None => return Ok(()),
    };
    if cid == 0 {
        return Ok(());
    }
    if ban {
        out::send_message(client, MSG_GM_NOTICE, &tr(world, "ConsortiaChatHandler.IsBanChat", &[]));
        return Ok(());
    }
    pkg.client_id = me.id;
    pkg.read_byte()?;
    pkg.read_string()?;
    pkg.read_string()?;
    pkg.write_int(cid);
    for (_, c) in world.players_snapshot() {
        if c.player().map(|p| p.consortia_id() == cid).unwrap_or(false) {
            c.send(&mut pkg.clone());
        }
    }
    world.send_center(pkg);
    Ok(())
}

/// LoginServerConnector.HandleConsortiaCreate (130): ConsortiaMgr.AddConsortia (level 1).
pub fn center_create(p: &mut Packet) -> anyhow::Result<()> {
    let id = p.read_int()?;
    p.read_int()?;
    mgr().lock().consortia.entry(id).or_insert(1);
    Ok(())
}

/// LoginServerConnector.HandleConsortiaResponse (128). Sub-codes 1 (user pass), 2 (delete),
/// 3 (user delete) and 9 (riches offer) are ported; the others are logged.
pub async fn center_response(world: &World, p: &mut Packet) -> anyhow::Result<()> {
    let sub = p.read_byte()?;
    match sub {
        1 => {
            p.read_int()?;
            p.read_bool()?;
            let cid = p.read_int()?;
            let cname = p.read_string()?;
            let uid = p.read_int()?;
            p.read_string()?;
            p.read_int()?;
            p.read_string()?;
            p.read_int()?;
            let duty_name = p.read_string()?;
            p.read_int()?;
            p.read_int()?;
            p.read_int()?;
            p.read_datetime()?;
            p.read_int()?;
            let duty_level = p.read_int()?;
            p.read_int()?;
            p.read_bool()?;
            let right = p.read_int()?;
            p.read_int()?;
            p.read_int()?;
            p.read_int()?;
            let repute = p.read_int()?;
            for (id, c) in world.players_snapshot() {
                let Some(pl) = c.player() else { continue };
                if id == uid {
                    let mut g = pl.data.lock().await;
                    if let Some(d) = g.as_mut() {
                        // BeginChanges / CommitChanges -> OnPropertiesChanged
                        set_consortia_id(d, cid);
                        d.row.set("ConsortiaName", cname.clone());
                        d.row.set("DutyName", duty_name.clone());
                        d.row.set("DutyLevel", duty_level);
                        d.row.set("Right", right);
                        d.row.set("ConsortiaRepute", repute);
                        if let Some(l) = mgr().lock().consortia.get(&cid) {
                            d.row.set("ConsortiaLevel", *l);
                        }
                        pl.set_consortia_id(cid);
                        crate::props::on_properties_changed(&c, d);
                    }
                }
                if pl.consortia_id() == cid {
                    c.send(&mut p.clone());
                }
            }
        }
        2 => {
            let cid = p.read_int()?;
            for (_, c) in world.players_snapshot() {
                let Some(pl) = c.player() else { continue };
                if pl.consortia_id() != cid {
                    continue;
                }
                let mut g = pl.data.lock().await;
                if let Some(d) = g.as_mut() {
                    clear_consortia(&pl, d, true);
                    // AddRobRiches(-RichesRob): a value <= 0 changes nothing
                }
                c.send(&mut p.clone());
            }
        }
        3 => {
            let id = p.read_int()?;
            let cid = p.read_int()?;
            for (pid, c) in world.players_snapshot() {
                let Some(pl) = c.player() else { continue };
                if pl.consortia_id() == cid || pid == id {
                    if pid == id {
                        let mut g = pl.data.lock().await;
                        if let Some(d) = g.as_mut() {
                            clear_consortia(&pl, d, true);
                        }
                    }
                    c.send(&mut p.clone());
                }
            }
        }
        9 => {
            let cid = p.read_int()?;
            for (_, c) in world.players_snapshot() {
                if c.player().map(|x| x.consortia_id() == cid).unwrap_or(false) {
                    c.send(&mut p.clone());
                }
            }
        }
        other => tracing::warn!("ConsortiaResponse {other}: not ported"),
    }
    Ok(())
}

/// LoginServerConnector.HandleChatConsortia (Center 19): to the guild's members here.
pub fn center_chat(world: &World, p: &mut Packet) -> anyhow::Result<()> {
    p.read_byte()?;
    p.read_bool()?;
    p.read_string()?;
    p.read_string()?;
    let cid = p.read_int()?;
    for (_, c) in world.players_snapshot() {
        if c.player().map(|x| x.consortia_id() == cid).unwrap_or(false) {
            c.send(&mut p.clone());
        }
    }
    Ok(())
}

/// The PlayerInfo.ConsortiaID setter: RichesRob and RichesOffer are reset when the old or the new id is 0.
pub fn set_consortia_id(d: &mut PlayerData, id: i32) {
    if d.row.i32("ConsortiaID") == 0 || id == 0 {
        d.row.set("RichesRob", 0);
        d.row.set("RichesOffer", 0);
    }
    d.row.set("ConsortiaID", id);
}
