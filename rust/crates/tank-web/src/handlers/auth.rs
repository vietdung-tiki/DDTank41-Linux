//! Login and account handlers: the Tank.Flash site login (checkuser, quick register, captcha) and
//! the Tank.Request account API (Login, character creation, rename, server list, transit
//! redirects, reward / charge hooks).

use std::sync::OnceLock;

use anyhow::{anyhow, bail, Result};
use base64::Engine;
use chrono::{Duration, Local, NaiveDateTime, Timelike};
use ddt_core::{md5_hex, DbName, El, P, R};
use rand::Rng;
use rsa::{BigUint, Pkcs1v15Encrypt, RsaPrivateKey};

use crate::app::App;
use crate::center;
use crate::ctx::{parse_net_bool, parse_net_int, Ctx, HandlerResult, Resp};
use crate::legacy::{convert_sql, url_decode, url_encode};
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    // Tank.Flash (site root)
    r.add("/checkuser.ashx", crate::h!(checkuser));
    r.add("/auth/forgotpass.ashx", crate::h!(forgotpass));
    r.add("/auth/register.ashx", crate::h!(flash_register));
    r.add("/auth/validatecode.ashx", crate::h!(validatecode));
    r.add("/CreatShortCut.ashx", crate::h!(flash_creat_short_cut));
    // Tank.Request
    r.add("/Request/CreatShortCut.ashx", crate::h!(request_creat_short_cut));
    r.add("/Request/AccountRegister.ashx", crate::h!(account_register));
    r.add("/Request/CheckRegistration.ashx", crate::h!(check_registration));
    r.add("/Request/KeyGenerator.ashx", crate::h!(key_generator));
    r.add("/Request/GetSID.ashx", crate::h!(get_sid));
    r.add("/Request/Login.ashx", crate::h!(login));
    r.add("/Request/LoginSelectList.ashx", crate::h!(login_select_list));
    r.add("/Request/NickNameCheck.ashx", crate::h!(nick_name_check));
    r.add("/Request/RenameNick.ashx", crate::h!(rename_nick));
    r.add("/Request/VisualizeRegister.ashx", crate::h!(visualize_register));
    r.add("/Request/VisualizeItemLoad.ashx", crate::h!(visualize_item_load));
    r.add("/Request/ExitGameTransit.ashx", crate::h!(exit_game_transit));
    r.add("/Request/FavoriteTransit.ashx", crate::h!(favorite_transit));
    r.add("/Request/PayTransit.ashx", crate::h!(pay_transit));
    r.add("/Request/ChargeTest.ashx", crate::h!(charge_test));
    r.add("/Request/SentReward.ashx", crate::h!(sent_reward));
    r.add("/Request/ServerList.ashx", crate::h!(server_list));
    r.add("/Request/ActivePullDown.ashx", crate::h!(active_pull_down));
    r.add("/Request/LogTime.ashx", crate::h!(log_time));
}

// ================================================================ helpers

fn text_plain(s: impl Into<String>) -> Resp {
    Resp::typed("text/plain", s)
}

/// ASP.NET Core's session middleware marks the response that establishes a new session cookie
/// uncacheable. (Belongs in server.rs, next to the Set-Cookie it pairs with.)
fn session_headers(ctx: &Ctx, r: Resp) -> Resp {
    if ctx.session.new_cookie().is_some() {
        r.header("Cache-Control", "no-cache,no-store").header("Expires", "-1").header("Pragma", "no-cache")
    } else {
        r
    }
}

/// `new XElement("Result")` + value/message attributes, written with ToString(false).
fn result_xml(value: bool, message: &str) -> String {
    El::new("Result").a("value", value).a("message", message).to_xml()
}

/// BaseInterface.md5: lower-case hex of the UTF-8 bytes.
fn md5(s: &str) -> String {
    md5_hex(s)
}

/// BaseInterface.CreateInterface: null (later a NullReferenceException) unless InterName names a
/// known site; a missing InterName throws right away.
fn create_interface(app: &App) -> Result<bool> {
    let name = app.setting("InterName").ok_or_else(|| anyhow!("InterName is not set"))?.to_lowercase();
    Ok(matches!(name.as_str(), "qunying" | "sevenroad" | "duowan"))
}

/// Convert.ToInt32(string): null gives 0, otherwise int.Parse (throws).
fn convert_to_int32(v: Option<&str>) -> Result<i32> {
    match v {
        None => Ok(0),
        Some(s) => parse_net_int(s).ok_or_else(|| anyhow!("not an int: {s:?}")),
    }
}

/// UTF-16 length, what C# string.Length counts.
fn cs_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// string.Format(fmt, args) with {n} placeholders; None where .NET throws (null format, bad
/// index, unbalanced braces).
fn try_net_format(fmt: Option<&str>, args: &[&str]) -> Option<String> {
    let fmt = fmt?;
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                out.push('}');
            }
            '}' => return None,
            '{' => {
                let mut spec = String::new();
                let mut closed = false;
                for d in chars.by_ref() {
                    if d == '}' {
                        closed = true;
                        break;
                    }
                    spec.push(d);
                }
                if !closed {
                    return None;
                }
                let index = spec.split([':', ',']).next().unwrap_or("").trim();
                out.push_str(args.get(index.parse::<usize>().ok()?)?);
            }
            _ => out.push(c),
        }
    }
    Some(out)
}

/// `context.Response.Redirect(url, false)` under the System.Web adapters: 302 with Location and the
/// "Object moved" page. Kestrel refuses a Location with non-ASCII / control characters: the
/// handler's catch then leaves a bare 302 with no Location and no body.
fn redirect(url: &str) -> Resp {
    let valid = url.bytes().all(|b| b == b'\t' || (0x20..0x7f).contains(&b));
    let mut r = Resp::redirect(url);
    if valid {
        r.body = format!(
            "<html><head><title>Object moved</title></head><body>\n<h2>Object moved to <a href=\"{url}\">here</a>.</h2>\n</body></html>\n"
        )
        .into_bytes();
    } else {
        r.headers.clear();
    }
    r
}

/// DateTime.Now written by XAttribute (XmlConvert, RoundtripKind, Local): fraction without
/// trailing zeros plus the UTC offset.
fn now_local_xml(offset_days: i64) -> String {
    let now = Local::now() + Duration::days(offset_days);
    let ticks = now.nanosecond() / 100;
    let mut frac = if ticks == 0 { String::new() } else { format!(".{ticks:07}") };
    while frac.ends_with('0') {
        frac.pop();
    }
    format!("{}{}{}", now.format("%Y-%m-%dT%H:%M:%S"), frac, now.format("%:z"))
}

// ---------------------------------------------------------------- RSA (StaticFunction.RsaCryptor)

struct RsaXml {
    n: BigUint,
    e: BigUint,
    d: Option<BigUint>,
    p: Option<BigUint>,
    q: Option<BigUint>,
}

/// Convert.FromBase64String: whitespace is ignored, length must be a multiple of 4.
pub fn net_from_base64(s: Option<&str>) -> Result<Vec<u8>> {
    let s = s.ok_or_else(|| anyhow!("Value cannot be null. (Parameter 's')"))?;
    let clean: String = s.chars().filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n')).collect();
    let engine = base64::engine::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        base64::engine::GeneralPurposeConfig::new()
            .with_decode_allow_trailing_bits(true)
            .with_decode_padding_mode(base64::engine::DecodePaddingMode::RequireCanonical),
    );
    Ok(engine.decode(clean.as_bytes())?)
}

fn b64(data: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(data)
}

/// RSACryptoServiceProvider.FromXmlString.
fn parse_rsa_xml(xml: &str) -> Result<RsaXml> {
    let tag = |name: &str| -> Result<Option<BigUint>> {
        let open = format!("<{name}>");
        let close = format!("</{name}>");
        match (xml.find(&open), xml.find(&close)) {
            (Some(a), Some(b)) if b >= a + open.len() => {
                Ok(Some(BigUint::from_bytes_be(&net_from_base64(Some(&xml[a + open.len()..b]))?)))
            }
            _ => Ok(None),
        }
    };
    Ok(RsaXml {
        n: tag("Modulus")?.ok_or_else(|| anyhow!("RSA key without Modulus"))?,
        e: tag("Exponent")?.ok_or_else(|| anyhow!("RSA key without Exponent"))?,
        d: tag("D")?,
        p: tag("P")?,
        q: tag("Q")?,
    })
}

fn rsa_key_xml(app: &App) -> Result<RsaXml> {
    parse_rsa_xml(app.setting("privateKey").ok_or_else(|| anyhow!("privateKey is not set"))?)
}

/// CryptoHelper.RsaDecryt2(StaticFunction.RsaCryptor, src): base64, left-padded to the key size,
/// PKCS#1 v1.5.
pub fn rsa_decrypt2(app: &App, src: Option<&str>) -> Result<Vec<u8>> {
    let k = rsa_key_xml(app)?;
    let data = net_from_base64(src)?;
    let (d, p, q) = match (k.d, k.p, k.q) {
        (Some(d), Some(p), Some(q)) => (d, p, q),
        _ => bail!("RSA key has no private part"),
    };
    let key = RsaPrivateKey::from_components(k.n.clone(), k.e, d, vec![p, q])?;
    let key_bytes = (k.n.bits() as usize).div_ceil(8);
    let mut data = data;
    if data.len() < key_bytes {
        let mut padded = vec![0u8; key_bytes - data.len()];
        padded.extend_from_slice(&data);
        data = padded;
    }
    Ok(key.decrypt(Pkcs1v15Encrypt, &data)?)
}

/// Encoding.UTF8.GetString(src, 7, src.Length - 7): the client prefixes 7 bytes.
fn decrypted_text(src: &[u8]) -> Result<String> {
    if src.len() < 7 {
        bail!("decrypted data shorter than 7 bytes");
    }
    Ok(String::from_utf8_lossy(&src[7..]).into_owned())
}

// ---------------------------------------------------------------- PlayerInfo (InitPlayerInfo)

#[derive(Debug, Clone, Default)]
struct PlayerInfo {
    id: i32,
    user_name: Option<String>,
    nick_name: String,
    grade: i32,
    repute: i32,
    sex: bool,
    win: i32,
    total: i32,
    escape: i32,
    consortia_name: Option<String>,
    rename: bool,
    type_vip: i32,
    vip_level: i32,
    consortia_rename: bool,
    chairman_name: Option<String>,
    is_first: i32,
    consortia_id: i32,
    duty_name: Option<String>,
    gp: i32,
    style: String,
    gold: i32,
    colors: String,
    attack: i32,
    defence: i32,
    agility: i32,
    luck: i32,
    hide: i32,
    offer: i32,
    skin: Option<String>,
    repute_offer: i32,
    consortia_honor: i32,
    consortia_level: i32,
    consortia_repute: i32,
    money: i32,
    money_lock: i32,
    anti_addiction: i32,
    is_married: bool,
    spouse_id: i32,
    spouse_name: Option<String>,
    marry_info_id: i32,
    is_created_marry_room: bool,
    is_got_ring: bool,
    nimbus: i32,
    fight_power: i32,
    answer_site: i32,
    weakless_guild_progress_str: Option<String>,
}

/// Columns InitPlayerInfo casts directly ((int)reader["X"]...): a NULL there throws.
const STRICT_COLUMNS: &[&str] = &[
    "Password", "IsConsortia", "Agility", "Attack", "hp", "ConsortiaID", "Defence", "Gold", "GP", "Grade", "UserID", "Luck", "Money",
    "NickName", "Sex", "State", "Hide", "Repute", "Offer", "Win", "Total", "Escape", "IsBanChat", "ReputeOffer", "ConsortiaRepute",
    "ConsortiaLevel", "StoreLevel", "ShopLevel", "SmithLevel", "ConsortiaHonor", "RichesOffer", "RichesRob", "AntiAddiction", "DutyLevel",
    "Right", "AddDayGP", "AddDayOffer", "AddWeekGP", "AddWeekOffer", "ConsortiaRiches", "CheckCount", "IsMarried", "SpouseID",
    "MarryInfoID", "IsCreatedMarryRoom", "DayLoginCount", "SelfMarryRoomID", "IsGotRing", "Rename", "ConsortiaRename", "IsFirst",
    "Nimbus", "LastAward", "GiftToken", "QuestSite", "FightPower", "LastFindDate", "AnswerSite", "Medal", "ChatCount",
    "SpaPubGoldRoomLimit", "LastSpaDate", "FightLabPermission", "SpaPubMoneyRoomLimit", "IsInSpaPubGoldToday", "IsInSpaPubMoneyToday",
    "AchievementPoint", "LastWeekly", "LastWeeklyVersion", "BadgeID", "typeVIP", "VIPLevel", "VIPExp", "VIPExpireDay",
    "VIPNextLevelDaysNeeded", "LastVIPPackTime", "CanTakeVipReward", "WeaklessGuildProgressStr", "IsOldPlayer", "LastDate", "VIPLastDate",
    "Score", "OptionOnOff", "isOldPlayerHasValidEquitAtLogin", "badLuckNumber", "OnlineTime", "luckyNum", "lastLuckyNumDate",
    "lastLuckNum", "IsShowConsortia", "NewDay", "Honor", "BoxGetDate", "AlreadyGetBox", "BoxProgression", "GetBoxLevel", "IsRecharged",
    "IsGetAward", "apprenticeshipState", "masterID", "graduatesCount", "evolutionGrade", "evolutionExp", "hardCurrency", "EliteScore",
    "LastGetEgg", "IsFistGetPet", "LastRefreshPet", "petScore", "accumulativeLoginDays", "accumulativeAwardDays", "honorId",
    "damageScores", "totemId", "myHonor", "MaxBuyHonor", "necklaceExp", "necklaceExpAdd",
];

/// Columns read with a null check or ToString(): they must exist but may be NULL.
const LENIENT_COLUMNS: &[&str] = &[
    "Colors", "Style", "UserName", "ConsortiaName", "Skin", "DutyName", "ChairmanName", "SpouseName", "PasswordTwo", "PvePermission",
    "PasswordQuestion1", "PasswordQuestion2", "masterOrApprentices", "honourOfMaster", "freezesDate", "charmGP",
    "ShopFinallyGottenTime", "MoneyLock",
];

/// PlayerBussiness.InitPlayerInfo: fails where the C# casts would throw.
fn init_player_info(r: &R) -> Result<PlayerInfo> {
    for c in STRICT_COLUMNS {
        if !r.has(c) || r.is_null(c) {
            bail!("InitPlayerInfo: column {c} is missing or NULL");
        }
    }
    for c in LENIENT_COLUMNS {
        if !r.has(c) {
            bail!("InitPlayerInfo: column {c} is missing");
        }
    }
    if r.dt("LastFindDate").date() == Local::now().date_naive() && (!r.has("FailedPasswordAttemptCount") || r.is_null("FailedPasswordAttemptCount")) {
        bail!("InitPlayerInfo: FailedPasswordAttemptCount is NULL");
    }
    Ok(PlayerInfo {
        id: r.i32("UserID"),
        user_name: Some(r.str("UserName")),
        nick_name: r.str("NickName"),
        grade: r.i32("Grade"),
        repute: r.i32("Repute"),
        sex: r.bool("Sex"),
        win: r.i32("Win"),
        total: r.i32("Total"),
        escape: r.i32("Escape"),
        consortia_name: Some(r.str("ConsortiaName")),
        rename: r.bool("Rename"),
        type_vip: r.i32("typeVIP"),
        vip_level: r.i32("VIPLevel"),
        consortia_rename: r.bool("ConsortiaRename"),
        chairman_name: Some(r.str("ChairmanName")),
        is_first: r.i32("IsFirst"),
        consortia_id: r.i32("ConsortiaID"),
        duty_name: Some(r.str("DutyName")),
        gp: r.i32("GP"),
        style: r.str("Style"),
        gold: r.i32("Gold"),
        colors: r.str("Colors"),
        attack: r.i32("Attack"),
        defence: r.i32("Defence"),
        agility: r.i32("Agility"),
        luck: r.i32("Luck"),
        hide: r.i32("Hide"),
        offer: r.i32("Offer"),
        skin: Some(r.str("Skin")),
        repute_offer: r.i32("ReputeOffer"),
        consortia_honor: r.i32("ConsortiaHonor"),
        consortia_level: r.i32("ConsortiaLevel"),
        consortia_repute: r.i32("ConsortiaRepute"),
        money: r.i32("Money"),
        money_lock: if r.is_null("MoneyLock") { 0 } else { r.i32("MoneyLock") },
        anti_addiction: r.i32("AntiAddiction"),
        is_married: r.bool("IsMarried"),
        spouse_id: r.i32("SpouseID"),
        spouse_name: Some(r.str("SpouseName")),
        marry_info_id: r.i32("MarryInfoID"),
        is_created_marry_room: r.bool("IsCreatedMarryRoom"),
        is_got_ring: r.bool("IsGotRing"),
        nimbus: r.i32("Nimbus"),
        fight_power: r.i32("FightPower"),
        answer_site: r.i32("AnswerSite"),
        weakless_guild_progress_str: Some(r.str("WeaklessGuildProgressStr")),
    })
}

/// A procedure returning players read with InitPlayerInfo. `Err` where GetReader failed (the C#
/// then dereferences a null reader); rows after one that fails to read are dropped with the error.
async fn read_players(app: &App, proc_: &str, params: &[(&str, P)]) -> Result<(Vec<PlayerInfo>, Option<anyhow::Error>)> {
    let rows = app.db.call(DbName::Player, proc_, params).await?;
    let mut out = Vec::new();
    for r in rows.rows() {
        match init_player_info(r) {
            Ok(p) => out.push(p),
            Err(e) => return Ok((out, Some(e))),
        }
    }
    Ok((out, None))
}

/// PlayerBussiness.GetUserSingleByNickName (rethrows any error).
async fn get_user_single_by_nick_name(app: &App, nick: &str) -> Result<Option<PlayerInfo>> {
    let rows = app.db.call(DbName::Player, "SP_Users_SingleByNickName", &[("@NickName", nick.into())]).await?;
    match rows.rows().first() {
        Some(r) => Ok(Some(init_player_info(r)?)),
        None => Ok(None),
    }
}

/// PlayerBussiness.GetUserSingleByUserName (errors give null).
async fn get_user_single_by_user_name(app: &App, user: &str) -> Option<PlayerInfo> {
    match read_players(app, "SP_Users_SingleByUserName", &[("@UserName", user.into())]).await {
        Ok((list, _)) => list.into_iter().next(),
        Err(e) => {
            tracing::error!("GetUserSingleByUserName: {e:#}");
            None
        }
    }
}

// ================================================================ Tank.Flash

/// checkuser.ashx: site login against Db_Membership; stores the account in the session.
async fn checkuser(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let username = ctx.req("username").map(str::to_string);
    let password = ctx.req("password").map(str::to_string);
    let site_title = app.setting("SiteTitle").unwrap_or("DanDanTang").to_string();
    let u = username.clone().unwrap_or_default();
    let p = password.clone().unwrap_or_default();
    if check_username(&app, &site_title, username.as_deref(), password.as_deref()).await {
        ctx.session.set("username", u.clone());
        ctx.session.set("password", p.clone());
        app.loading.add(&u, &p);
        Ok(session_headers(ctx, Resp::text("ok")))
    } else if check_username(&app, "GameAdmin", username.as_deref(), password.as_deref()).await {
        ctx.session.set("username", u.clone());
        ctx.session.set("password", p.clone());
        app.loading.add_admin(&u, &p, true);
        Ok(session_headers(ctx, Resp::text("ok")))
    } else {
        Ok(Resp::text("Tài khoản hoặc mật khẩu không đúng!"))
    }
}

/// MemberShipBussiness.CheckUsername(applicationName, username, password): Mem_Users_Accede.
async fn check_username(app: &App, application: &str, user: Option<&str>, pass: Option<&str>) -> bool {
    match app
        .db
        .call(
            DbName::Membership,
            "Mem_Users_Accede",
            &[("@ApplicationName", application.into()), ("@UserName", user.into()), ("@Password", pass.into())],
        )
        .await
    {
        Ok(r) => r.out_i64("@UserId").unwrap_or(0) > 0,
        Err(e) => {
            tracing::error!("Mem_Users_Accede: {e:#}");
            false
        }
    }
}

async fn forgotpass(_ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text("Request False!"))
}

/// auth/register.ashx: quick account creation ("ok", "exit" or an error text).
async fn flash_register(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let username = ctx.req("username").unwrap_or("").trim().to_string();
    let password = ctx.req("password").unwrap_or("").to_string();
    let message = if username.is_empty() {
        app.lang.t("Tank.Flash.auth.register.NoUsername", &[])
    } else if cs_len(&username) > 50 || username.contains(',') {
        app.lang.t("Tank.Flash.auth.register.BadUsername", &[])
    } else if password.is_empty() {
        app.lang.t("Tank.Flash.auth.register.NoPassword", &[])
    } else {
        let site_title = app.setting("SiteTitle").unwrap_or("DanDanTang").to_string();
        let r: Result<String> = async {
            if exists_username(&app, &username).await? {
                return Ok("exit".to_string());
            }
            if create_username(&app, &site_title, &username, &md5(&password), "", 1, "MD5", false).await? {
                Ok("ok".to_string())
            } else {
                Ok(app.lang.t("Tank.Flash.auth.register.Fail", &[]))
            }
        }
        .await;
        r.unwrap_or_else(|e| {
            tracing::error!("register: {e:#}");
            app.lang.t("Tank.Flash.auth.register.Fail", &[])
        })
    };
    Ok(text_plain(message))
}

/// MemberShipBussiness.ExistsUsername: `(int)@UserCOUNT > 0` (throws when it is null).
async fn exists_username(app: &App, user: &str) -> Result<bool> {
    let r = app.db.call(DbName::Membership, "Mem_UserInfo_SearchName", &[("@UserName", user.into())]).await?;
    Ok(r.out_i64("@UserCOUNT").ok_or_else(|| anyhow!("@UserCOUNT is null"))? > 0)
}

/// MemberShipBussiness.CreateUsername.
#[allow(clippy::too_many_arguments)]
async fn create_username(app: &App, application: &str, user: &str, pass: &str, email: &str, format: i32, salt: &str, sex: bool) -> Result<bool> {
    let r = app
        .db
        .call(
            DbName::Membership,
            "Mem_Users_CreateUser",
            &[
                ("@ApplicationName", application.into()),
                ("@UserName", user.into()),
                ("@password", pass.into()),
                ("@email", email.into()),
                ("@PasswordFormat", format.into()),
                ("@PasswordSalt", salt.into()),
                ("@UserSex", sex.into()),
            ],
        )
        .await;
    match r {
        Err(e) => {
            tracing::error!("Mem_Users_CreateUser: {e:#}");
            Ok(false)
        }
        Ok(r) => Ok(r.out_i64("@UserId").ok_or_else(|| anyhow!("@UserId is null"))? > 0),
    }
}

/// auth/validatecode.ashx: a 4-digit code kept in Session["CheckCode"], drawn as a PNG.
async fn validatecode(ctx: &mut Ctx) -> HandlerResult {
    let code: String = {
        let mut rng = rand::rng();
        (0..4).map(|_| b"1234567890"[rng.random_range(0..10)] as char).collect()
    };
    let png = captcha_png(&code);
    ctx.session.set("CheckCode", code);
    Ok(session_headers(ctx, Resp::bytes("image/Gif", png)))
}

/// CheckCode.CreateImage: a curve and rotated digits on a transparent 30*n x 32 canvas.
fn captcha_png(code: &str) -> Vec<u8> {
    const GLYPHS: [[u8; 7]; 10] = [
        [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
    ];
    let mut rng = rand::rng();
    let width = code.chars().count() as i32 * 30;
    let height = 32i32;
    let mut px = vec![0u8; (width * height * 4) as usize];
    // Color.Gray / Color.DimGray
    let grey: u8 = if rng.random_range(0..2) == 0 { 128 } else { 105 };
    let put = |x: i32, y: i32, px: &mut Vec<u8>| {
        if x >= 0 && y >= 0 && x < width && y < height {
            let i = ((y * width + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[grey, grey, grey, 255]);
        }
    };
    let x1 = rng.random_range(0..(width / 2).max(1));
    let x2 = rng.random_range(width * 3 / 4..width.max(width * 3 / 4 + 1));
    let y1 = rng.random_range(0..height);
    let y2 = rng.random_range(0..height);
    let pts = [(x1 as f64, y1 as f64), (((x1 + x2) / 4) as f64, 0.0), (((x1 + x2) * 3 / 4) as f64, height as f64), (x2 as f64, y2 as f64)];
    for i in 0..=400 {
        let t = i as f64 / 400.0;
        let u = 1.0 - t;
        let x = u * u * u * pts[0].0 + 3.0 * u * u * t * pts[1].0 + 3.0 * u * t * t * pts[2].0 + t * t * t * pts[3].0;
        let y = u * u * u * pts[0].1 + 3.0 * u * u * t * pts[1].1 + 3.0 * u * t * t * pts[2].1 + t * t * t * pts[3].1;
        let (x, y) = (x.round() as i32, y.round() as i32);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            put(x + dx, y + dy, &mut px);
        }
    }
    for (j, ch) in code.chars().enumerate() {
        let glyph = &GLYPHS[ch.to_digit(10).unwrap_or(0) as usize];
        let angle = (rng.random_range(-30..30) as f64).to_radians();
        let (s, c) = angle.sin_cos();
        let (cx, cy) = (16.0 + 18.0 * j as f64, 16.0);
        for y in 0..height {
            for x in (cx as i32 - 16).max(0)..(cx as i32 + 16).min(width) {
                let dx = x as f64 + 0.5 - cx;
                let dy = y as f64 + 0.5 - cy;
                let u = dx * c + dy * s;
                let v = -dx * s + dy * c;
                let gx = ((u + 7.5) / 3.0).floor();
                let gy = ((v + 10.5) / 3.0).floor();
                if (0.0..5.0).contains(&gx) && (0.0..7.0).contains(&gy) && glyph[gy as usize] & (0b10000 >> gx as u32) != 0 {
                    put(x, y, &mut px);
                }
            }
        }
    }
    encode_png(width as u32, height as u32, &px)
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// RGBA8 PNG, filter 0 on every row.
fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(rgba.len() + height as usize);
    for row in rgba.chunks(width as usize * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let chunk = |kind: &[u8], data: &[u8], out: &mut Vec<u8>| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(b"IHDR", &ihdr, &mut out);
    chunk(b"IDAT", &ddt_core::zlib::compress(&raw), &mut out);
    chunk(b"IEND", &[], &mut out);
    out
}

/// CreatShortCut.ashx (site): setting Content-Type "application/octet-stream;" throws under the
/// System.Web adapters, so the handler always answers its catch text (a NullReferenceException
/// first when there is no User-Agent).
async fn flash_creat_short_cut(ctx: &mut Ctx) -> HandlerResult {
    let body = if ctx.header("user-agent").is_none() {
        "Error:System.NullReferenceException: Object reference not set to an instance of an object.\n   at Tank.Flash.CreatShortCut.ProcessRequest(HttpContext context)"
    } else {
        // The stack trace once the JIT has inlined the header parsing (the first request after a
        // .NET start also lists two MediaTypeHeaderValue frames).
        "Error:System.FormatException: Invalid media type 'application/octet-stream;'.\n   at System.Web.HttpResponse.set_ContentType(String value)\n   at Tank.Flash.CreatShortCut.ProcessRequest(HttpContext context)"
    };
    Ok(Resp::text(body))
}

// ================================================================ Tank.Request

async fn request_creat_short_cut(_ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text("Not support right now"))
}

/// AccountRegister.ashx: PlayerBussiness.RegisterUser (SP_Account_Register), arguments as the C#
/// passes them (the password also as the nickname).
async fn account_register(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let username = ctx.req("username").map(url_decode);
    let password = ctx.req("password").map(url_decode);
    let nick_name = password.clone();
    let ok = match app
        .db
        .call(
            DbName::Player,
            "SP_Account_Register",
            &[
                ("@UserName", username.into()),
                ("@Password", nick_name.into()),
                ("@NickName", password.into()),
                ("@Sex", false.into()),
                ("@Money", 100.into()),
                ("@GiftToken", 100.into()),
                ("@Gold", 100.into()),
            ],
        )
        .await
    {
        Ok(r) => r.ret() == Some(0),
        Err(e) => {
            tracing::error!("Init Register: {e:#}");
            false
        }
    };
    Ok(text_plain(El::new("Result").a("value", "vl").a("message", ok).to_xml()))
}

/// CheckRegistration.ashx: a constant zlib-compressed answer. These are the bytes zlib.net
/// (level 9) produces for `<Result value="true" message="Registered!" status="1" />`.
const CHECK_REGISTRATION: &[u8] = &[
    0x78, 0xda, 0xb3, 0x09, 0x4a, 0x2d, 0x2e, 0xcd, 0x29, 0x51, 0x28, 0x4b, 0xcc, 0x29, 0x4d, 0xb5, 0x55, 0x2a, 0x29, 0x2a, 0x4d, 0x55,
    0x52, 0xc8, 0x4d, 0x2d, 0x2e, 0x4e, 0x4c, 0x07, 0x72, 0x83, 0x52, 0xd3, 0x33, 0x8b, 0x4b, 0x52, 0x8b, 0x52, 0x53, 0x14, 0x95, 0x14,
    0x8a, 0x4b, 0x12, 0x4b, 0x4a, 0x8b, 0x6d, 0x95, 0x0c, 0x95, 0x14, 0xf4, 0xed, 0x00, 0x3a, 0x32, 0x12, 0xf2,
];

async fn check_registration(_ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::bytes("text/plain", CHECK_REGISTRATION.to_vec()))
}

/// Big-endian bytes left-padded to `len` (RSAParameters field sizes).
fn be_padded(v: &BigUint, len: usize) -> Vec<u8> {
    let b = v.to_bytes_be();
    if b.len() >= len {
        return b;
    }
    let mut out = vec![0u8; len - b.len()];
    out.extend_from_slice(&b);
    out
}

/// KeyGenerator.ashx: a fresh 2048-bit key as ToXmlString(true) plus the public part in hex.
async fn key_generator(_ctx: &mut Ctx) -> HandlerResult {
    let key = tokio::task::spawn_blocking(|| RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048)).await??;
    use rsa::traits::{PrivateKeyParts, PublicKeyParts};
    let n = key.n().clone();
    let e = key.e().clone();
    let d = key.d().clone();
    let primes = key.primes();
    let (p, q) = (primes[0].clone(), primes[1].clone());
    let one = BigUint::from(1u32);
    let dp = &d % (&p - &one);
    let dq = &d % (&q - &one);
    let inverse_q = q.modpow(&(&p - BigUint::from(2u32)), &p);
    let size = (n.bits() as usize).div_ceil(8);
    let half = size.div_ceil(2);
    let modulus = be_padded(&n, size);
    let exponent = e.to_bytes_be();
    let xml = format!(
        "<RSAKeyValue><Modulus>{}</Modulus><Exponent>{}</Exponent><P>{}</P><Q>{}</Q><DP>{}</DP><DQ>{}</DQ><InverseQ>{}</InverseQ><D>{}</D></RSAKeyValue>",
        b64(&modulus),
        b64(&exponent),
        b64(&be_padded(&p, half)),
        b64(&be_padded(&q, half)),
        b64(&be_padded(&dp, half)),
        b64(&be_padded(&dq, half)),
        b64(&be_padded(&inverse_q, half)),
        b64(&be_padded(&d, size)),
    );
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02X}")).collect::<String>();
    let list = El::new("list")
        .c(El::new("private").a("key", xml))
        .c(El::new("public").a("model", hex(&modulus)).a("exponent", hex(&exponent)));
    Ok(text_plain(list.to_xml()))
}

/// GetSID.ashx: the public half of the configured privateKey, base64.
async fn get_sid(ctx: &mut Ctx) -> HandlerResult {
    let k = rsa_key_xml(&ctx.app)?;
    let node = El::new("result").a("m1", b64(&k.n.to_bytes_be())).a("m2", b64(&k.e.to_bytes_be()));
    Ok(text_plain(node.to_xml()))
}

// ---------------------------------------------------------------- Login

struct LoginState {
    value: bool,
    message: String,
    result: El,
}

/// Login.ashx: decrypts "name,pwd,newPwd,nickname", logs the account in (creating its character
/// row on first login) and answers the player's summary.
async fn login(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let p = ctx.req("p").map(str::to_string);
    let mut st = LoginState { value: false, message: app.lang.t("Tank.Request.Login.Fail1", &[]), result: El::new("Result") };
    if let Err(e) = login_try(ctx, p.as_deref(), &mut st).await {
        // catch: Convert.FromBase64String(p) again for the log; when that throws, the exception
        // leaves the handler and the client gets an empty HTTP 500.
        net_from_base64(p.as_deref()).map_err(|_| e)?;
        st.value = false;
        st.message = app.lang.t("Tank.Request.Login.Fail2", &[]);
    }
    st.result.set("value", st.value);
    st.result.set("message", st.message.as_str());
    Ok(text_plain(st.result.to_xml()))
}

async fn login_try(ctx: &Ctx, p: Option<&str>, st: &mut LoginState) -> Result<()> {
    let app = ctx.app.clone();
    let inter = create_interface(&app)?;
    let site = ctx.req("site").map(url_decode).unwrap_or_default();
    let ip = ctx.remote_ip.clone();
    let p = match p {
        Some(p) if !p.is_empty() => p,
        _ => return Ok(()),
    };
    let src = rsa_decrypt2(&app, Some(p))?;
    let text = decrypted_text(&src)?;
    let parts: Vec<&str> = text.split(',').collect();
    if parts.len() != 4 {
        return Ok(());
    }
    let (name, _pwd, new_pwd, nickname) = (parts[0], parts[1], parts[2], parts[3]);
    let mut is_first = 0;
    let mut is_active = false;
    let mut is_error = false;
    let first_validate = app.players.is_first(name);
    if !inter {
        bail!("BaseInterface.CreateInterface returned null");
    }
    let _zone: i32 = app.setting("ServerID").and_then(parse_net_int).ok_or_else(|| anyhow!("ServerID is not an int"))?;
    let player =
        create_login(&app, name, new_pwd, &mut st.message, &mut is_first, &ip, &mut is_error, first_validate, &mut is_active, &site, nickname).await;
    // isActive: StaticsMgr.RegCountAdd() (registration counter of the statistics log).
    match player {
        Some(player) if !is_error => {
            if is_first == 0 {
                app.players.update(name, new_pwd);
            } else {
                app.players.remove(name);
            }
            let style = if player.style.is_empty() { ",,,,,,,,".to_string() } else { player.style.clone() };
            let colors = if player.colors.is_empty() { ",,,,,,,,".to_string() } else { player.colors.clone() };
            let item = El::new("Item")
                .a("ID", player.id)
                .a("IsFirst", is_first)
                .a("NickName", player.nick_name.as_str())
                .a("Date", "")
                .a("IsConsortia", 0)
                .a("ConsortiaID", player.consortia_id)
                .a("Sex", player.sex)
                .a("WinCount", player.win)
                .a("TotalCount", player.total)
                .a("EscapeCount", player.escape)
                .a("DutyName", player.duty_name.as_deref().unwrap_or(""))
                .a("GP", player.gp)
                .a("Honor", "")
                .a("Style", style)
                .a("Gold", player.gold)
                .a("Colors", colors)
                .a("Attack", player.attack)
                .a("Defence", player.defence)
                .a("Agility", player.agility)
                .a("Luck", player.luck)
                .a("Grade", player.grade)
                .a("Hide", player.hide)
                .a("Repute", player.repute)
                .a("ConsortiaName", player.consortia_name.as_deref().unwrap_or(""))
                .a("Offer", player.offer)
                .a("Skin", player.skin.as_deref().unwrap_or(""))
                .a("ReputeOffer", player.repute_offer)
                .a("ConsortiaHonor", player.consortia_honor)
                .a("ConsortiaLevel", player.consortia_level)
                .a("ConsortiaRepute", player.consortia_repute)
                .a("Money", player.money.wrapping_add(player.money_lock))
                .a("AntiAddiction", player.anti_addiction)
                .a("IsMarried", player.is_married)
                .a("SpouseID", player.spouse_id)
                .a("SpouseName", player.spouse_name.as_deref().unwrap_or(""))
                .a("MarryInfoID", player.marry_info_id)
                .a("IsCreatedMarryRoom", player.is_created_marry_room)
                .a("IsGotRing", player.is_got_ring)
                .a("LoginName", player.user_name.as_deref().unwrap_or(""))
                .a("Nimbus", player.nimbus)
                .a("FightPower", player.fight_power)
                .a("AnswerSite", player.answer_site)
                .a("WeaklessGuildProgressStr", player.weakless_guild_progress_str.as_deref().unwrap_or(""))
                .a("IsOldPlayer", false);
            st.result.add(item);
            st.value = true;
            st.message = app.lang.t("Tank.Request.Login.Success", &[]);
        }
        _ => {
            tracing::error!("PlayerManager.Remove(name)");
            app.players.remove(name);
        }
    }
    Ok(())
}

/// BaseInterface.CreateLogin: any error is logged and gives null.
#[allow(clippy::too_many_arguments)]
async fn create_login(
    app: &App,
    name: &str,
    password: &str,
    message: &mut String,
    is_first: &mut i32,
    ip: &str,
    is_error: &mut bool,
    first_validate: bool,
    is_active: &mut bool,
    site: &str,
    nickname: &str,
) -> Option<PlayerInfo> {
    let r: Result<Option<PlayerInfo>> = async {
        let mut is_exist = true;
        let mut forbid = crate::legacy::now();
        let player = login_game(app, name, is_first, &mut is_exist, is_error, first_validate, &mut forbid, nickname).await;
        match player {
            None => {
                let gold = app.setting("DefaultGold").and_then(parse_net_int).ok_or_else(|| anyhow!("DefaultGold is not an int"))?;
                let money = app.setting("DefaultMoney").and_then(parse_net_int).ok_or_else(|| anyhow!("DefaultMoney is not an int"))?;
                match active_player(app, name, password, true, gold, money, ip, site).await {
                    None => {
                        tracing::error!("cant active ActivePlayer");
                        *message = app.lang.t("BaseInterface.LoginAndUpdate.Fail", &[]);
                        Ok(None)
                    }
                    Some(p) => {
                        *is_active = true;
                        center::active_player(app, true).await?;
                        Ok(Some(p))
                    }
                }
            }
            Some(p) => {
                let now = crate::legacy::now();
                if !is_exist || forbid > now {
                    let (y, mo, d, h, mi) = (
                        chrono::Datelike::year(&forbid),
                        chrono::Datelike::month(&forbid),
                        chrono::Datelike::day(&forbid),
                        forbid.hour(),
                        forbid.minute(),
                    );
                    *message = app.lang.t("ManageBussiness.Forbid1", &[&y, &mo, &d, &h, &mi]);
                    return Ok(None);
                }
                center::create_player(app, p.id, name, password, *is_first == 0).await?;
                Ok(Some(p))
            }
        }
    }
    .await;
    r.unwrap_or_else(|e| {
        tracing::error!("LoginAndUpdate: {e:#}");
        None
    })
}

/// PlayerBussiness.LoginGame(username, ref isFirst, ref isExist, ref isError, firstValidate,
/// ref forbidDate, nickname): SP_Users_LoginWeb.
#[allow(clippy::too_many_arguments)]
async fn login_game(
    app: &App,
    username: &str,
    is_first: &mut i32,
    is_exist: &mut bool,
    is_error: &mut bool,
    first_validate: bool,
    forbid: &mut NaiveDateTime,
    nickname: &str,
) -> Option<PlayerInfo> {
    let r: Result<Option<PlayerInfo>> = async {
        let rows = app
            .db
            .call(
                DbName::Player,
                "SP_Users_LoginWeb",
                &[("@UserName", username.into()), ("@Password", "".into()), ("@FirstValidate", first_validate.into()), ("@Nickname", nickname.into())],
            )
            .await?;
        let Some(r) = rows.rows().first() else { return Ok(None) };
        for c in ["IsFirst", "IsExist", "ForbidDate"] {
            if !r.has(c) || r.is_null(c) {
                bail!("SP_Users_LoginWeb: {c} is missing or NULL");
            }
        }
        *is_first = r.i32("IsFirst");
        *is_exist = r.bool("IsExist");
        *forbid = r.dt("ForbidDate");
        if *is_first > 1 {
            *is_first -= 1;
        }
        Ok(Some(init_player_info(r)?))
    }
    .await;
    r.unwrap_or_else(|e| {
        *is_error = true;
        tracing::error!("Init: {e:#}");
        None
    })
}

/// PlayerBussiness.ActivePlayer: creates the character row; None when the call failed.
#[allow(clippy::too_many_arguments)]
async fn active_player(app: &App, user: &str, pass: &str, sex: bool, gold: i32, money: i32, ip: &str, site: &str) -> Option<PlayerInfo> {
    // ActivePlayer ignores gold/money: it sends the new PlayerInfo's zeros.
    let _ = (gold, money);
    let mut player = PlayerInfo {
        colors: ",,,,,,".into(),
        skin: Some(String::new()),
        gp: 1,
        grade: 1,
        sex,
        style: ",,,,,,".into(),
        hide: 1111111111,
        // PlayerInfo.AntiAddiction never set: _antiAddiction (0) + minutes since _antiDate
        // (DateTime.MinValue).
        anti_addiction: (crate::legacy::now() - ddt_core::netfmt::dt_min()).num_minutes() as i32,
        ..Default::default()
    };
    match app
        .db
        .call(
            DbName::Player,
            "SP_Users_Active",
            &[
                ("@Attack", 0.into()),
                ("@Colors", ",,,,,,".into()),
                ("@ConsortiaID", 0.into()),
                ("@Defence", 0.into()),
                ("@Gold", 0.into()),
                ("@GP", 1.into()),
                ("@Grade", 1.into()),
                ("@Luck", 0.into()),
                ("@Money", 0.into()),
                ("@Style", ",,,,,,".into()),
                ("@Agility", 0.into()),
                ("@State", 0.into()),
                ("@UserName", user.into()),
                ("@PassWord", pass.into()),
                ("@Sex", sex.into()),
                ("@Hide", 1111111111.into()),
                ("@ActiveIP", ip.into()),
                ("@Skin", "".into()),
                ("@Site", site.into()),
            ],
        )
        .await
    {
        Ok(r) => {
            player.id = r.out_i32("@UserID").unwrap_or(0);
            Some(player)
        }
        Err(e) => {
            tracing::error!("Init: {e:#}");
            None
        }
    }
}

// ---------------------------------------------------------------- LoginSelectList

/// LoginSelectList.ashx: the characters of an account.
async fn login_select_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let user = ctx.req("username").map(url_decode);
    let mut result = El::new("Result");
    let mut ok = false;
    let list = match read_players(&app, "SP_Users_LoginList", &[("@UserName", user.into())]).await {
        Ok((list, err)) => {
            if let Some(e) = err {
                tracing::error!("Init: {e:#}");
            }
            list
        }
        Err(e) => {
            tracing::error!("Init: {e:#}");
            Vec::new()
        }
    };
    if !list.is_empty() {
        for p in list.iter().filter(|p| !p.nick_name.is_empty()) {
            result.add(create_user_login_list(p));
        }
        ok = true;
    }
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    Ok(text_plain(result.to_xml()))
}

/// FlashUtils.CreateUserLoginList.
fn create_user_login_list(p: &PlayerInfo) -> El {
    El::new("Item")
        .a("ID", p.id)
        .a("UserName", p.user_name.as_deref().unwrap_or(""))
        .a("NickName", p.nick_name.as_str())
        .a("Grade", p.grade)
        .a("Repute", p.repute)
        .a("Sex", p.sex)
        .a("WinCount", p.win)
        .a("TotalCount", p.total)
        .a("ConsortiaName", p.consortia_name.as_deref().unwrap_or(""))
        .a("Rename", p.rename)
        .a("IsVIP", p.type_vip > 0)
        .a("VIPLevel", p.vip_level)
        .a("ConsortiaRename", if p.consortia_rename { Some(p.nick_name.as_str()) == p.chairman_name.as_deref() } else { false })
        .a("EscapeCount", p.escape)
        .a("IsFirst", p.is_first)
        .a("LastDate", now_local_xml(-1))
}

// ---------------------------------------------------------------- NickNameCheck / RenameNick

fn nick_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new("^[a-za-z0-9àáâãèéêìíòóôõùúăđĩũơàáâãèéêìíòóôõùúăđĩũơưăạảấầẩẫậắằẳẵặẹẻẽềềểếưăạảấầẩẫậắằẳẵặẹẻẽềềểếễệỉịọỏốồổỗộớờởỡợụủứừễệỉịọỏốồổỗộớờởỡợụủứừửữựỳỵýỷỹửữựỳỵỷỹ\\s|_.]+(?:\n)?$")
            .expect("nickname regex")
    })
}

/// NickNameCheck.ashx: whether a nickname is free (at most 14 UTF-8 bytes, letters only).
async fn nick_name_check(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut value = false;
    let mut message = app.lang.t(" Tên người chơi đã tồn tại", &[]);
    if let Some(raw) = ctx.req("NickName") {
        let nick = convert_sql(&url_decode(raw));
        if nick.len() <= 14 {
            if !nick.is_empty() {
                if !nick_regex().is_match(&nick) {
                    message = app.lang.t("UseReworkNameHandler.HasSpecialCharacters", &[]);
                } else {
                    match get_user_single_by_nick_name(&app, &nick).await {
                        Ok(None) => {
                            value = true;
                            message = app.lang.t("Tank.Request.NickNameCheck.Right", &[]);
                        }
                        Ok(Some(_)) => {}
                        Err(e) => {
                            tracing::error!("NickNameCheck: {e:#}");
                            value = false;
                        }
                    }
                }
            }
        } else {
            message = app.lang.t("Tank.Request.NickNameCheck.Long", &[]);
        }
    }
    Ok(text_plain(result_xml(value, &message)))
}

/// RenameNick.ashx: decrypts "name,pwd,newPwd,nickname,newNickname" and renames the character.
async fn rename_nick(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut value = false;
    let mut message = app.lang.t(" thay đổi tên nhân vật thất bại.", &[]);
    let r: Result<()> = async {
        create_interface(&app)?;
        let p = ctx.req("p");
        if let Some(p) = p.filter(|p| !p.is_empty()) {
            let src = rsa_decrypt2(&app, Some(p))?;
            let text = decrypted_text(&src)?;
            let parts: Vec<&str> = text.split(',').collect();
            if parts.len() == 5 {
                let (name, new_pwd, nickname, new_nickname) = (parts[0], parts[2], parts[3], parts[4]);
                if rename_nick_db(&app, name, nickname, new_nickname, &mut message).await {
                    app.players.update(name, new_pwd);
                    value = true;
                    message = app.lang.t(" thay đổi tên nhân vật thành công.", &[]);
                }
            }
        }
        Ok(())
    }
    .await;
    if let Err(e) = r {
        tracing::error!("RenameNick: {e:#}");
        value = false;
        message = app.lang.t(" thay đổi tên nhân vật thất bại ..", &[]);
    }
    Ok(text_plain(result_xml(value, &message)))
}

/// PlayerBussiness.RenameNick(userName, nickName, newNickName, ref msg).
async fn rename_nick_db(app: &App, user: &str, nick: &str, new_nick: &str, msg: &mut String) -> bool {
    match app
        .db
        .call(DbName::Player, "SP_Users_RenameNick", &[("@UserName", user.into()), ("@NickName", nick.into()), ("@NewNickName", new_nick.into())])
        .await
    {
        Ok(r) => match r.ret() {
            Some(v) => {
                if v == 4 || v == 5 {
                    *msg = app.lang.t(" tên nhân vật đã tồn tại.", &[]);
                }
                v == 0
            }
            None => false,
        },
        Err(e) => {
            tracing::error!("RenameNick: {e:#}");
            false
        }
    }
}

// ---------------------------------------------------------------- VisualizeRegister

/// HttpServerUtility.MapPath of a path relative to the handler's folder under the System.Web
/// adapters: "/Request/" + path below AppDomainAppPath (the Tank.Request folder), which gives
/// Tank.Request/Request/... (a folder that does not exist).
fn map_path(app: &App, rel: &str) -> std::path::PathBuf {
    let rel = rel.trim_start_matches("./");
    app.request_path().join("Request").join(rel)
}

/// Illegalcharacters/FileSystem: the forbidden characters / "GM|word|word" lines, read as GB2312.
fn illegal_lines(app: &App) -> Vec<String> {
    let Some(rel) = app.setting("IllegalCharacters") else { return Vec::new() };
    match std::fs::read(map_path(app, rel)) {
        Ok(bytes) => {
            let (text, _, _) = encoding_rs::GBK.decode(&bytes);
            text.lines().map(|l| l.trim_end_matches('\r').to_string()).filter(|l| !l.is_empty()).collect()
        }
        Err(_) => Vec::new(),
    }
}

/// FileSystem.checkIllegalChar.
fn check_illegal_char(app: &App, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    for line in illegal_lines(app) {
        if !line.starts_with("GM") {
            if line.chars().any(|c| c != ' ' && name.contains(c)) {
                return true;
            }
        } else if line.split('|').any(|k| name.contains(k)) {
            return true;
        }
    }
    false
}

/// VisualizeRegister.ashx: creates the character with the default look of its sex.
async fn visualize_register(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut value = false;
    let mut message = app.lang.t("Tank.Request.VisualizeRegister.Fail1", &[]);
    let r: Result<()> = async {
        let name = ctx.req("Name").unwrap_or("").to_string();
        let pass = ctx.req("Pass").unwrap_or("").to_string();
        let nick = ctx.req("NickName").ok_or_else(|| anyhow!("NickName is null"))?.trim().replace(',', "");
        let mut sex = -1;
        let must_sex = app.setting("MustSex").and_then(parse_net_bool).ok_or_else(|| anyhow!("MustSex is not a bool"))?;
        if must_sex {
            sex = if ctx.req("Sex").and_then(parse_net_bool).ok_or_else(|| anyhow!("Sex is not a bool"))? { 1 } else { 0 };
        }
        if nick.len() > 14 {
            message = app.lang.t("Tank.Request.VisualizeRegister.Long", &[]);
            return Ok(());
        }
        if check_illegal_char(&app, &nick) {
            message = app.lang.t("Tank.Request.VisualizeRegister.Illegalcharacters", &[]);
            return Ok(());
        }
        if name.is_empty() || pass.is_empty() || nick.is_empty() {
            message = app.lang.t("!string.IsNullOrEmpty(name) && !", &[]);
            return Ok(());
        }
        let styles = app
            .setting(if sex == 1 { "BoyVisualizeItem" } else { "GrilVisualizeItem" })
            .ok_or_else(|| anyhow!("VisualizeItem is not set"))?;
        let first: Vec<&str> = styles.split(';').next().unwrap_or("").split(',').collect();
        if first.len() < 5 {
            bail!("style list too short");
        }
        let style = first[..5].join(",");
        let valid_date = app.setting("ValidDate").and_then(parse_net_int).ok_or_else(|| anyhow!("ValidDate is not an int"))?;
        if register_player(&app, &name, &pass, &nick, &style, &style, sex, &mut message, valid_date).await {
            value = true;
            message = app.lang.t("Tank.Request.VisualizeRegister.Success", &[]);
            if ctx.req("OldPlayer") == Some("true") {
                set_old_player(&app, &name).await;
            }
        }
        Ok(())
    }
    .await;
    if let Err(e) = r {
        tracing::error!("VisualizeRegister: {e:#}");
    }
    Ok(text_plain(result_xml(value, &message)))
}

/// PlayerBussiness.RegisterPlayer (colors all empty, HatColor = ClothColor, as the C# passes them).
#[allow(clippy::too_many_arguments)]
async fn register_player(app: &App, user: &str, pass: &str, nick: &str, b_style: &str, g_style: &str, sex: i32, msg: &mut String, valid_date: i32) -> bool {
    let ids = |s: &str| -> Option<Vec<i32>> {
        let v: Vec<&str> = s.split(',').collect();
        if v.len() < 5 {
            return None;
        }
        v[..5].iter().map(|x| parse_net_int(x)).collect()
    };
    let (Some(b), Some(g)) = (ids(b_style), ids(g_style)) else {
        tracing::error!("Init: bad style {b_style:?}");
        return false;
    };
    let r = app
        .db
        .call(
            DbName::Player,
            "SP_Users_RegisterNotValidate",
            &[
                ("@UserName", user.into()),
                ("@PassWord", pass.into()),
                ("@NickName", nick.into()),
                ("@BArmID", b[0].into()),
                ("@BHairID", b[1].into()),
                ("@BFaceID", b[2].into()),
                ("@BClothID", b[3].into()),
                ("@BHatID", b[4].into()),
                ("@GArmID", g[0].into()),
                ("@GHairID", g[1].into()),
                ("@GFaceID", g[2].into()),
                ("@GClothID", g[3].into()),
                ("@GHatID", g[4].into()),
                ("@ArmColor", "".into()),
                ("@HairColor", "".into()),
                ("@FaceColor", "".into()),
                ("@ClothColor", "".into()),
                ("@HatColor", "".into()),
                ("@Sex", sex.into()),
                ("@StyleDate", valid_date.into()),
            ],
        )
        .await;
    match r.map(|r| r.ret()) {
        Ok(Some(num)) => {
            if num == 2 {
                *msg = app.lang.t("PlayerBussiness.RegisterPlayer.Msg2", &[]);
            } else if num == 3 {
                *msg = app.lang.t("PlayerBussiness.RegisterPlayer.Msg3", &[]);
            }
            num == 0
        }
        Ok(None) => false,
        Err(e) => {
            tracing::error!("Init: {e:#}");
            false
        }
    }
}

/// PlayerBussiness.SetOldPlayer.
async fn set_old_player(app: &App, user: &str) {
    if let Err(e) = app.db.execute(DbName::Player, "UPDATE `Sys_Users_Detail` SET `IsOldPlayer` = 1 WHERE `UserName` = ?", vec![user.into()]).await {
        tracing::error!("SetOldPlayer: {e:#}");
    }
}

/// VisualizeItemLoad.ashx: the default look list of a sex.
async fn visualize_item_load(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let sex = ctx.req_bool("sex")?;
    let mut result = El::new("Result");
    let mut value = false;
    let mut message = "Fail!";
    match app.setting(if sex { "BoyVisualizeItem" } else { "GrilVisualizeItem" }) {
        Some(content) => {
            result.set("content", content);
            value = true;
            message = "Success!";
        }
        None => tracing::error!("VisualizeItemLoad: no visualize item setting"),
    }
    result.set("value", value);
    result.set("message", message);
    Ok(text_plain(result.to_xml()))
}

// ---------------------------------------------------------------- transit redirects

/// The site prefix ("site_") is stripped from the username when a site is given.
fn strip_site_prefix(user: &str) -> String {
    match user.find('_') {
        Some(i) => user[i + 1..].to_string(),
        None => user.to_string(),
    }
}

/// Shared tail of the transit handlers: string.Format(url, username, site) then Redirect; any
/// exception leaves an empty text/plain answer.
fn transit(app: &App, url: Option<String>, fallback_key: &str, username: &str, site: &str) -> Resp {
    let url = match url.filter(|u| !u.is_empty()) {
        Some(u) => Some(u),
        None => app.setting(fallback_key).map(str::to_string),
    };
    match try_net_format(url.as_deref(), &[username, site]) {
        Some(u) => redirect(&u),
        None => text_plain(""),
    }
}

async fn exit_game_transit(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut username = match ctx.req("username") {
        Some(u) if !u.is_empty() => url_decode(u).trim().to_string(),
        _ => String::new(),
    };
    let site = ctx.req("site").map(|s| url_decode(s).to_lowercase()).unwrap_or_default();
    let mut url = None;
    if !site.is_empty() {
        url = app.setting(&format!("ExitURL_{site}")).map(str::to_string);
        username = strip_site_prefix(&username);
    }
    Ok(transit(&app, url, "ExitURL", &username, &site))
}

async fn favorite_transit(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut username = ctx.req("username").map(url_decode).unwrap_or_default();
    let site = ctx.req("site").map(|s| url_decode(s).to_lowercase()).unwrap_or_default();
    let mut url = None;
    if !site.is_empty() {
        url = app.setting(&format!("FavoriteUrl_{site}")).map(str::to_string);
        username = strip_site_prefix(&username);
    }
    Ok(transit(&app, url, "FavoriteUrl", &username, &site))
}

async fn pay_transit(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut username = match ctx.req("username") {
        Some(u) if !u.is_empty() => url_decode(u.trim()),
        _ => String::new(),
    };
    let site = ctx.req("site").map(|s| url_decode(s).to_lowercase()).unwrap_or_default();
    let mut url = None;
    if !site.is_empty() {
        url = app.setting(&format!("PayURL_{site}")).map(str::to_string);
        username = strip_site_prefix(&username);
    }
    Ok(transit(&app, url, "PayURL", &username, &site))
}

// ---------------------------------------------------------------- ChargeTest

/// decimal.Parse (NumberStyles.Number) then ToString(): sign, digits with group commas, a
/// fraction; the scale is kept.
fn net_decimal(s: &str) -> Option<String> {
    let t = s.trim();
    let (neg, body) = match t.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let (int_part, frac) = match body.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (body, None),
    };
    let int_digits: String = int_part.chars().filter(|c| *c != ',').collect();
    if int_part.starts_with(',') || !int_digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if let Some(f) = frac {
        if !f.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    if int_digits.is_empty() && frac.map(|f| f.is_empty()).unwrap_or(true) {
        return None;
    }
    let mut i = int_digits.trim_start_matches('0').to_string();
    if i.is_empty() {
        i = "0".into();
    }
    let mut out = String::new();
    let zero = i == "0" && frac.map(|f| f.chars().all(|c| c == '0')).unwrap_or(true);
    if neg && !zero {
        out.push('-');
    }
    out.push_str(&i);
    if let Some(f) = frac.filter(|f| !f.is_empty()) {
        out.push('.');
        out.push_str(f);
    }
    Some(out)
}

const CHARGE_TRACE_TAIL: &str = "   at Tank.Request.ChargeTest.ProcessRequest(HttpContext context)";

/// The text Int32.Parse / Decimal.Parse exceptions print (ex.ToString()).
fn parse_exception(v: Option<&str>, ty: &str, overflow: bool) -> String {
    match v {
        None => format!("System.ArgumentNullException: Value cannot be null. (Parameter 's')\n   at System.{ty}.Parse(String s)\n{CHARGE_TRACE_TAIL}"),
        Some(_) if overflow => format!(
            "System.OverflowException: Value was either too large or too small for {}.\n   at System.Number.ThrowOverflowException[TInteger]()\n   at System.{ty}.Parse(String s)\n{CHARGE_TRACE_TAIL}",
            if ty == "Int32" { "an Int32" } else { "a Decimal" }
        ),
        Some(s) => format!(
            "System.FormatException: The input string '{s}' was not in a correct format.\n   at System.Number.ThrowFormatException[TChar](ReadOnlySpan`1 value)\n   at System.{ty}.Parse(String s)\n{CHARGE_TRACE_TAIL}"
        ),
    }
}

/// ChargeTest.ashx: forwards a test charge to the original operator's site (key-checked).
async fn charge_test(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let charge_id = ctx.req("chargeID").unwrap_or("").to_string();
    let user_name = ctx.req("userName").unwrap_or("").to_string();
    let money_raw = ctx.req("money");
    let money = match money_raw.map(|m| (m, m.trim().parse::<i64>())) {
        Some((_, Ok(v))) if i32::try_from(v).is_ok() => v as i32,
        Some((m, Ok(_))) => return Ok(Resp::text(parse_exception(Some(m), "Int32", true))),
        Some((m, Err(_))) => {
            let overflow = { let t = m.trim(); let d = t.trim_start_matches(['-', '+']); !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()) };
            return Ok(Resp::text(parse_exception(Some(m), "Int32", overflow)));
        }
        None => return Ok(Resp::text(parse_exception(None, "Int32", false))),
    };
    let pay_way = ctx.req("payWay").unwrap_or("").to_string();
    let need_raw = ctx.req("needMoney");
    let need_money = match need_raw.map(|n| (n, net_decimal(n))) {
        Some((_, Some(v))) => v,
        Some((n, None)) => return Ok(Resp::text(parse_exception(Some(n), "Decimal", false))),
        None => return Ok(Resp::text(parse_exception(None, "Decimal", false))),
    };
    let nickname = ctx.req("nickname").map(url_decode).unwrap_or_default();
    let chargekey = ctx.req("chargekey").map(url_decode);
    let site = "";
    let key = app.setting("ChargeKey").map(str::to_string);
    let Some(charge_key) = key.clone() else {
        return Ok(Resp::text(
            "System.ArgumentNullException: Value cannot be null. (Parameter 's')\n   at System.Text.Encoding.GetBytes(String s)\n   at Bussiness.Interface.BaseInterface.md5(String str)\n   at Tank.Request.ChargeTest.ProcessRequest(HttpContext context)",
        ));
    };
    if chargekey.as_deref() != Some(md5(&charge_key).as_str()) {
        return Ok(Resp::text("Wrong key!"));
    }
    let key = key.unwrap_or_default();
    let v = md5(&format!("{charge_id}{user_name}{money}{pay_way}{need_money}{key}"));
    let mut url = format!("http://gn-quest.3brogames.com/ChargeMoney.aspx?content={charge_id}|{user_name}|{money}|{pay_way}|{need_money}|{v}");
    url.push_str(&format!("&site={site}"));
    url.push_str(&format!("&nickname={}", url_encode(&nickname)));
    match crate::legacy::request_content(&app, &url).await {
        Ok(s) => Ok(Resp::text(s)),
        Err(e) => Ok(Resp::text(format!("System.Net.WebException: {e}"))),
    }
}

// ---------------------------------------------------------------- SentReward

/// SentReward.ashx: mails gold/money/items to an account, for the operator's tools.
/// Answers 0 ok, 1 fail, 2 no such account, 3 bad IP, 4 bad items, 5 bad key, 6 bad content, 7 expired.
async fn sent_reward(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let r: Result<i32> = async {
        let mut result = 1;
        let ips = app.setting("SentRewardIP").unwrap_or("");
        if ips.is_empty() || ips.split('|').any(|x| x == ctx.remote_ip) {
            let content = ctx.req("content").map(url_decode);
            let key = app.setting("SentRewardKey").unwrap_or("").to_string();
            if !create_interface(&app)? {
                bail!("BaseInterface.CreateInterface returned null");
            }
            let params = unencrypt_sent_reward(&app, content.as_deref(), &mut result, &key);
            if params.len() == 8 && result != 5 && result != 6 && result != 7 {
                let gold = parse_net_int(&params[3]).ok_or_else(|| anyhow!("gold is not an int"))?;
                let money = parse_net_int(&params[4]).ok_or_else(|| anyhow!("money is not an int"))?;
                let mut param = params[5].clone();
                if check_param(&mut param)? {
                    result = send_mail_and_item_by_user_name(&app, &params[0], &params[1], &params[2], gold, money, &param).await;
                } else {
                    result = 4;
                }
            }
        } else {
            result = 3;
        }
        Ok(result)
    }
    .await;
    match r {
        Ok(v) => Ok(text_plain(v.to_string())),
        Err(e) => {
            tracing::error!("SentReward: {e:#}");
            Ok(text_plain(""))
        }
    }
}

/// BaseInterface.UnEncryptSentReward: "title#content#user#gold#money#param#time#md5".
fn unencrypt_sent_reward(app: &App, content: Option<&str>, result: &mut i32, key: &str) -> Vec<String> {
    let r: Result<Vec<String>> = (|| {
        let content = content.ok_or_else(|| anyhow!("content is null"))?;
        let parts: Vec<String> = content.split('#').map(str::to_string).collect();
        if parts.len() != 8 {
            *result = 6;
            return Ok(Vec::new());
        }
        let span = app.setting("SentRewardTimeSpan").filter(|s| !s.is_empty()).unwrap_or("1");
        let num = parse_net_int(span).ok_or_else(|| anyhow!("SentRewardTimeSpan is not an int"))?;
        // TimeSpan (Days, Hours, Minutes) of now - time, components truncated toward zero.
        let (days, hours, minutes) = if parts[6].is_empty() {
            (0i64, 1i64, 1i64)
        } else {
            let secs: f64 = parts[6].trim().parse().map_err(|_| anyhow!("time is not a number"))?;
            let ticks_added = secs * 1e7;
            if !ticks_added.is_finite() || ticks_added.abs() > 3.0e18 {
                bail!("time out of range");
            }
            let now = Local::now();
            let now_ticks = now.timestamp() as i128 * 10_000_000 + (now.timestamp_subsec_nanos() / 100) as i128;
            let ticks = (now_ticks - ticks_added as i128) as i64;
            (ticks / 864_000_000_000, (ticks / 36_000_000_000) % 24, (ticks / 600_000_000) % 60)
        };
        if days == 0 && hours == 0 && minutes < num as i64 {
            if key.is_empty() {
                return Ok(parts);
            }
            if md5(&format!("{}{}{}{}{}{}", parts[2], parts[3], parts[4], parts[5], parts[6], key)) == parts[7].to_lowercase() {
                return Ok(parts);
            }
            *result = 5;
        } else {
            *result = 7;
        }
        Ok(Vec::new())
    })();
    r.unwrap_or_else(|e| {
        tracing::error!("UnEncryptSentReward: {e:#}");
        Vec::new()
    })
}

/// SentReward.checkParam: normalises "templateID,count,validDate,strengthen,att,def,agi,luck,bind|..."
/// (an Err where the C# throws).
fn check_param(param: &mut String) -> Result<bool> {
    if param.is_empty() {
        return Ok(false);
    }
    let goods: Vec<String> = param.split('|').map(str::to_string).collect();
    let mut out = Vec::with_capacity(goods.len());
    for g in &goods {
        let mut a: Vec<String> = g.split(',').map(str::to_string).collect();
        if a.len() < 9 {
            // the C# indexes [2]..[8] after parsing [2] and [3]
            if a.len() > 2 {
                parse_net_int(&a[2]).ok_or_else(|| anyhow!("bad validDate"))?;
            }
            if a.len() > 3 {
                parse_net_int(&a[3]).ok_or_else(|| anyhow!("bad strengthen"))?;
            }
            bail!("item has fewer than 9 fields");
        }
        let v2 = parse_net_int(&a[2]).ok_or_else(|| anyhow!("bad validDate"))?;
        if v2 < 0 || a[2].is_empty() {
            a[2] = "1".into();
        }
        let v3 = parse_net_int(&a[3]).ok_or_else(|| anyhow!("bad strengthen"))?;
        if !(0..=9).contains(&v3) || a[3].is_empty() {
            a[3] = "0".into();
        }
        for x in a.iter_mut().take(8).skip(4) {
            if !(x == "0" || x == "10" || x == "20" || x == "30" || (x == "40" && !x.is_empty())) {
                *x = "0".into();
            }
        }
        if !(a[8] == "1" || (a[8] == "0" && !a[8].is_empty())) {
            a[8] = "1".into();
        }
        out.push(a[..9].join(","));
    }
    *param = out.join("|");
    Ok(true)
}

/// PlayerBussiness.SendMailAndItemByUserName -> SendMailAndItem (SP_Admin_SendAllItem).
async fn send_mail_and_item_by_user_name(app: &App, title: &str, content: &str, user: &str, gold: i32, money: i32, param: &str) -> i32 {
    let Some(player) = get_user_single_by_user_name(app, user).await else { return 2 };
    let r = app
        .db
        .call(
            DbName::Player,
            "SP_Admin_SendAllItem",
            &[
                ("@Title", title.into()),
                ("@Content", content.into()),
                ("@UserID", player.id.into()),
                ("@Gold", gold.into()),
                ("@Money", money.into()),
                ("@GiftToken", P::Null),
                ("@Param", param.into()),
            ],
        )
        .await;
    let num = match r.map(|r| r.ret()) {
        Ok(Some(n)) => n,
        Ok(None) => return 1,
        Err(e) => {
            tracing::error!("Init: {e:#}");
            return 1;
        }
    };
    if num != 0 {
        return num;
    }
    if let Err(e) = center::mail_notice(app, player.id).await {
        tracing::error!("Init: {e:#}");
    }
    num
}

// ---------------------------------------------------------------- ServerList / ActivePullDown / LogTime

/// ServerList.ashx: the game servers from Center (port - 69, as the original).
async fn server_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let mut result = El::new("Result");
    let mut value = false;
    let mut message = "Fail!";
    let mut total = 0i32;
    match center::get_server_list(&app).await {
        Ok(list) => {
            for s in list.iter().filter(|s| s.state != -1) {
                total = total.wrapping_add(s.online);
                result.add(
                    El::new("Item")
                        .a("ID", s.id)
                        .a("Name", s.name.as_str())
                        .a("IP", s.ip.as_str())
                        .a("Port", s.port.wrapping_sub(69))
                        .a("State", s.state)
                        .a("MustLevel", s.must_level)
                        .a("LowestLevel", s.lowest_level)
                        .a("Online", s.online)
                        .a("Remark", ""),
                );
            }
            value = true;
            message = "Success!";
        }
        Err(e) => tracing::error!("Load server list error: {e:#}"),
    }
    result.set("value", value);
    result.set("message", message);
    result.set("total", total);
    Ok(text_plain(result.to_xml()))
}

/// ActivePullDown.ashx: redeems a gift code (activeKey, RSA-encrypted) for an activity.
async fn active_pull_down(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    let selfid = convert_to_int32(ctx.req("selfid"))?;
    let active_id = convert_to_int32(ctx.req("activeID"))?;
    let active_key = ctx.req("activeKey").map(str::to_string);
    let mut value = false;
    let mut message = "ActivePullDownHandler.Fail".to_string();
    let mut award_id = String::new();
    if active_key.as_deref() != Some("") {
        let src = rsa_decrypt2(&app, active_key.as_deref())?;
        award_id = String::from_utf8_lossy(&src).into_owned();
    }
    let r: Result<()> = async {
        if pull_down(&app, active_id, &award_id, selfid, &mut message).await == 0 {
            center::mail_notice(&app, selfid).await?;
        }
        value = true;
        message = app.lang.t(&message, &[]);
        Ok(())
    }
    .await;
    if let Err(e) = r {
        tracing::error!("ActivePullDown: {e:#}");
    }
    Ok(text_plain(result_xml(value, &message)))
}

/// PlayerBussiness.PullDown: SP_Active_PullDown, with its result texts.
async fn pull_down(app: &App, active_id: i32, award_id: &str, user_id: i32, msg: &mut String) -> i32 {
    let r = app
        .db
        .call(DbName::Player, "SP_Active_PullDown", &[("@ActiveID", active_id.into()), ("@AwardID", award_id.into()), ("@UserID", user_id.into())])
        .await;
    let result = match r.map(|r| r.ret()) {
        Ok(Some(v)) => v,
        Ok(None) => return 1,
        Err(e) => {
            tracing::error!("Init: {e:#}");
            return 1;
        }
    };
    *msg = match result {
        0 => "Nhận lãnh thành công, vật phẩm đã gửi đến thư người dùng.",
        1 => "Lỗi không xác định.",
        2 => "Tên người dùngkhông tồn tại.",
        3 => "Nhận vật phẩm  thất bại.",
        4 => "Số này không tồn tại, hãy kiểm tra lại.",
        5 => "Số này đã nhận thưởng, không thể nhận nữa.",
        6 => "Bạn đã nhận phần thưởng này rồi",
        7 => "Hoạt động chưa bắt đầu.",
        8 => "Hoạt động đã quá hạn.",
        _ => "Nhận thưởng thất bại.",
    }
    .to_string();
    result
}

/// LogTime.ashx: builds a guild-ally page but never writes it: the answer is always empty. (The
/// C# also ran ConsortiaBussiness.GetConsortiaAllyPage, a read-only query whose result it drops.)
async fn log_time(_ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(""))
}
