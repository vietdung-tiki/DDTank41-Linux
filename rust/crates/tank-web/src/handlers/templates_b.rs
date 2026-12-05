//! Template lists the client loads as static XML (Tank.Request/<Name>.xml), part B: item, shop,
//! quest, pet, suit, NPC, title... templates, rebuilt from the database by these handlers.
//!
//! The Bussiness readers (ProduceBussiness / MapBussiness / ServiceBussiness) catch their own
//! exceptions and return what they had read so far, so a failing procedure gives an empty list
//! and the builder still reports "Success!". A cast the C# does directly (`(int)reader["X"]`,
//! `(string)reader["X"]`) throws on NULL, which ends the list at that row: the `c*` helpers
//! return None there and the row loops stop.

use chrono::{NaiveDateTime, Timelike};
use ddt_core::{DbName, El, R};

use crate::app::App;
use crate::ctx::{Ctx, HandlerResult, Resp};
use crate::legacy::create_compress_xml;
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/LoginAwardItemTemplate.ashx", crate::h!(login_award_item_template));
    r.add("/Request/MapServerList.ashx", crate::h!(map_server_list));
    r.add("/Request/MapWeekList.ashx", crate::h!(map_week_list));
    r.add("/Request/newtitle.ashx", crate::h!(new_title));
    r.add("/Request/NPCInfoList.ashx", crate::h!(npc_info_list));
    r.add("/Request/petskillelementinfo.ashx", crate::h!(pet_skill_element_info));
    r.add("/Request/petskillinfo.ashx", crate::h!(pet_skill_info));
    r.add("/Request/petskilltemplateinfo.ashx", crate::h!(pet_skill_template_info));
    r.add("/Request/pettemplateinfo.ashx", crate::h!(pet_template_info));
    r.add("/Request/QuestList.ashx", crate::h!(quest_list));
    r.add("/Request/runetemplatelist.ashx", crate::h!(rune_template_list));
    r.add("/Request/serverconfig.ashx", crate::h!(server_config));
    r.add("/Request/shopcheapitemlist.ashx", crate::h!(shop_cheap_item_list));
    r.add("/Request/ShopGoodsShowList.ashx", crate::h!(shop_goods_show_list));
    r.add("/Request/ShopItemList.ashx", crate::h!(shop_item_list));
    r.add("/Request/suitpartequipinfolist.ashx", crate::h!(suit_part_equip_info_list));
    r.add("/Request/suittemplateinfolist.ashx", crate::h!(suit_template_info_list));
    r.add("/Request/TemplateAllList.ashx", crate::h!(template_all_list));
    r.add("/Request/totemhonortemplate.ashx", crate::h!(totem_honor_template));
}

/// `if (ValidAdminIP) Write(Bulid()) else Write("IP is not valid!")`, the shape of most builders.
async fn admin_only(ctx: &Ctx, build: impl std::future::Future<Output = String>) -> HandlerResult {
    if ctx.admin_ip_ok() {
        Ok(Resp::text(build.await))
    } else {
        Ok(Resp::text("IP is not valid!"))
    }
}

/// Wraps a list of items as the builders do: value/message attributes after the items.
fn finish(mut result: El, ok: bool) -> El {
    result.set("value", ok);
    result.set("message", if ok { "Success!" } else { "Fail!" });
    result
}

/// `db.GetReader(ref reader, proc)` inside the Bussiness method's try/catch: rows, or none.
async fn rows(app: &App, db: DbName, procedure: &str) -> Vec<R> {
    match app.db.call(db, procedure, &[]).await {
        Ok(r) => r.into_rows(),
        Err(e) => {
            tracing::error!("{procedure}: {e:#}");
            Vec::new()
        }
    }
}

/// Maps rows until the first one whose conversion throws in C# (None), as the readers do.
fn read_all(rows: &[R], f: impl Fn(&R) -> Option<El>) -> Vec<El> {
    rows.iter().map_while(f).collect()
}

/// `(int)reader[c]`.
fn ci(r: &R, c: &str) -> Option<i32> {
    (!r.is_null(c)).then(|| r.i32(c))
}

/// `(bool)reader[c]`.
fn cb(r: &R, c: &str) -> Option<bool> {
    (!r.is_null(c)).then(|| r.bool(c))
}

/// `(string)reader[c]`.
fn cs(r: &R, c: &str) -> Option<String> {
    (!r.is_null(c)).then(|| r.str(c))
}

/// `(DateTime)reader[c]`.
fn cdt(r: &R, c: &str) -> Option<NaiveDateTime> {
    (!r.is_null(c)).then(|| r.dt(c))
}

/// `(decimal)reader[c]`: decimal keeps the column's scale, as its text does.
fn cdec(r: &R, c: &str) -> Option<String> {
    (!r.is_null(c)).then(|| r.decimal_str(c))
}

/// `reader[c].ToString()` (NULL gives "").
fn ts(r: &R, c: &str) -> String {
    r.str(c)
}

/// A decimal value written by XAttribute: XmlConvert.ToString(decimal), the invariant text.
struct Dec(String);

impl ddt_core::XVal for Dec {
    fn xval(&self) -> String {
        self.0.clone()
    }
}

/// `int.Parse(reader[c].ToString())`.
fn pi(r: &R, c: &str) -> Option<i32> {
    ts(r, c).trim().parse().ok()
}

/// `bool.Parse(reader[c].ToString())`: a bit column reads as a bool, whose text parses.
fn pb(r: &R, c: &str) -> Option<bool> {
    cb(r, c)
}

/// `DateTime.Parse(reader[c].ToString())`: the text has whole seconds only.
fn pdt(r: &R, c: &str) -> Option<NaiveDateTime> {
    cdt(r, c).and_then(|d| d.with_nanosecond(0))
}

// ---------------------------------------------------------------- LoginAwardItemTemplate

async fn login_award_item_template(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_login_award_item_template(&app)).await
}

/// GetAccumulAtiveLoginAwardInfos -> FlashUtils.CreateAccumulAtiveLoginAwards.
pub async fn build_login_award_item_template(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_AccumulAtiveLoginAward_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        let id = ci(r, "ID")?;
        let reward_item_id = ci(r, "RewardItemID")?;
        let ty = ci(r, "Type")?;
        let is_select = cb(r, "IsSelect")?;
        let is_bind = cb(r, "IsBind")?;
        let valid = ci(r, "RewardItemValid")?;
        let count = ci(r, "RewardItemCount")?;
        let strengthen = ci(r, "StrengthenLevel")?;
        let _attack = ci(r, "AttackCompose")?;
        let defend = ci(r, "DefendCompose")?;
        let agility = ci(r, "AgilityCompose")?;
        let luck = ci(r, "LuckCompose")?;
        Some(
            El::new("Item")
                .a("ID", id)
                .a("Count", ty)
                .a("RewardItemID", reward_item_id)
                .a("IsSelect", is_select)
                .a("IsBind", is_bind)
                .a("RewardItemValid", valid)
                .a("RewardItemCount", count)
                .a("StrengthenLevel", strengthen)
                .a("DefendCompose", defend)
                .a("AgilityCompose", agility)
                .a("LuckCompose", luck),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "loginawarditemtemplate", true)
}

// ---------------------------------------------------------------- MapServerList

async fn map_server_list(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_map_server_list(&ctx.app).await))
}

/// MapBussiness.GetAllServerMap -> FlashUtils.CreateMapServer.
pub async fn build_map_server_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_Maps_Server_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        Some(
            El::new("Item")
                .a("ServerID", ci(r, "ServerID")?)
                .a("OpenMap", ts(r, "OpenMap"))
                .a("IsSpecial", ci(r, "IsSpecial")?),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "MapServerList", true)
}

// ---------------------------------------------------------------- MapWeekList

/// Nothing is read any more: always the "success" answer, as text/plain.
async fn map_week_list(_ctx: &mut Ctx) -> HandlerResult {
    let node = El::new("Result").a("value", true).a("message", "获取成功!");
    Ok(Resp::typed("text/plain", node.to_xml()))
}

// ---------------------------------------------------------------- newtitle

async fn new_title(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_new_title(&app)).await
}

/// GetAllNewTitle -> FlashUtils.CreateNewTitleInfo, plus a "total" attribute; newtitleinfo.xml, plain text.
pub async fn build_new_title(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_New_Title_All").await;
    let items = read_all(&rs, |r| {
        let id = ci(r, "ID")?;
        let order = ci(r, "Order")?;
        let show = ci(r, "Show")?;
        let name = cs(r, "Name")?;
        let pic = ci(r, "Pic")?;
        let att = ci(r, "Att")?;
        let def = ci(r, "Def")?;
        let agi = ci(r, "Agi")?;
        let luck = ci(r, "Luck")?;
        let desc = cs(r, "Desc")?;
        Some(
            El::new("Item")
                .a("ID", id)
                .a("Order", order)
                .a("Show", show)
                .a("Name", name)
                .a("Pic", pic)
                .a("Att", att)
                .a("Def", def)
                .a("Agi", agi)
                .a("Luck", luck)
                .a("Desc", desc),
        )
    });
    let mut result = El::new("Result");
    result.set("total", items.len() as i32);
    for e in items {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "newtitleinfo", false)
}

// ---------------------------------------------------------------- NPCInfoList

async fn npc_info_list(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_npc_info_list(&ctx.app).await))
}

/// GetAllNPCInfo -> FlashUtils.CreatNPCInfo.
pub async fn build_npc_info_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_NPC_Info_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        // Read (and cast) by the reader but not written.
        for c in ["X", "Y", "Width", "Height", "Attack", "CurrentBallId", "speed"] {
            ci(r, c)?;
        }
        Some(
            El::new("Item")
                .a("ID", ci(r, "ID")?)
                .a("Name", ts(r, "Name"))
                .a("Level", ci(r, "Level")?)
                .a("Camp", ci(r, "Camp")?)
                .a("Type", ci(r, "Type")?)
                .a("Blood", ci(r, "Blood")?)
                .a("MoveMin", ci(r, "MoveMin")?)
                .a("MoveMax", ci(r, "MoveMax")?)
                .a("BaseDamage", ci(r, "BaseDamage")?)
                .a("BaseGuard", ci(r, "BaseGuard")?)
                .a("Defence", ci(r, "Defence")?)
                .a("Agility", ci(r, "Agility")?)
                .a("Lucky", ci(r, "Lucky")?)
                .a("ModelID", ts(r, "ModelID"))
                .a("ResourcesPath", ts(r, "ResourcesPath"))
                .a("DropRate", ts(r, "DropRate"))
                .a("Experience", ci(r, "Experience")?)
                .a("Delay", ci(r, "Delay")?)
                .a("Immunity", ci(r, "Immunity")?)
                .a("Alert", ci(r, "Alert")?)
                .a("Range", ci(r, "Range")?)
                .a("Preserve", ci(r, "Preserve")?)
                .a("Script", ts(r, "Script"))
                .a("FireX", ci(r, "FireX")?)
                .a("FireY", ci(r, "FireY")?)
                .a("DropId", ci(r, "DropId")?)
                .a("MagicAttack", 0)
                .a("MagicDefence", 0),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "NPCInfoList", true)
}

// ---------------------------------------------------------------- petskillelementinfo

async fn pet_skill_element_info(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_pet_skill_element_info(&ctx.app).await))
}

/// GetAllPetSkillElementInfo -> FlashUtils.CreatePetSkillElement; plain text.
pub async fn build_pet_skill_element_info(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_PetSkillElementInfo_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        Some(
            El::new("item")
                .a("ID", ci(r, "ID")?)
                .a("Name", ts(r, "Name"))
                .a("EffectPic", ts(r, "EffectPic"))
                .a("Description", ts(r, "Description"))
                .a("Pic", ci(r, "Pic")?),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "petskillelementinfo", false)
}

// ---------------------------------------------------------------- petskillinfo

async fn pet_skill_info(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_pet_skill_info(&ctx.app).await))
}

/// GetAllPetSkillInfo -> FlashUtils.CreatePetSkillInfo; plain text.
pub async fn build_pet_skill_info(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_PetSkillInfo_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        ci(r, "Damage")?;
        ci(r, "DamageCrit")?;
        Some(
            El::new("item")
                .a("ID", ci(r, "ID")?)
                .a("Name", ts(r, "Name"))
                .a("ElementIDs", ts(r, "ElementIDs"))
                .a("Description", ts(r, "Description"))
                .a("BallType", ci(r, "BallType")?)
                .a("NewBallID", ci(r, "NewBallID")?)
                .a("CostMP", ci(r, "CostMP")?)
                .a("Pic", ci(r, "Pic")?)
                .a("Action", ts(r, "Action"))
                .a("EffectPic", ts(r, "EffectPic"))
                .a("Delay", ci(r, "Delay")?)
                .a("ColdDown", ci(r, "ColdDown")?)
                .a("GameType", ci(r, "GameType")?)
                .a("Probability", ci(r, "Probability")?),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "petskillinfo", false)
}

// ---------------------------------------------------------------- petskilltemplateinfo

async fn pet_skill_template_info(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_pet_skill_template_info(&ctx.app).await))
}

/// GetAllPetSkillTemplateInfo -> FlashUtils.CreatePetSkillTemplate (GetType written as 1); plain text.
pub async fn build_pet_skill_template_info(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_PetSkillTemplateInfo_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        ci(r, "GetType")?;
        Some(
            El::new("item")
                .a("PetTemplateID", ci(r, "PetTemplateID")?)
                .a("KindID", ci(r, "KindID")?)
                .a("GetType", 1)
                .a("SkillID", ci(r, "SkillID")?)
                .a("SkillBookID", ci(r, "SkillBookID")?)
                .a("MinLevel", ci(r, "MinLevel")?)
                .a("DeleteSkillIDs", ts(r, "DeleteSkillIDs")),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "petskilltemplateinfo", false)
}

// ---------------------------------------------------------------- pettemplateinfo

async fn pet_template_info(ctx: &mut Ctx) -> HandlerResult {
    Ok(Resp::text(build_pet_template_info(&ctx.app).await))
}

/// GetAllPetTemplateInfo -> FlashUtils.CreatePetTemplate; plain text.
pub async fn build_pet_template_info(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_PetTemplateInfo_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        ci(r, "WashGetCount")?;
        let mut item = El::new("item")
            .a("TemplateID", ci(r, "TemplateID")?)
            .a("Name", cs(r, "Name")?)
            .a("KindID", ci(r, "KindID")?)
            .a("Description", cs(r, "Description")?)
            .a("Pic", cs(r, "Pic")?)
            .a("RareLevel", ci(r, "RareLevel")?)
            .a("MP", ci(r, "MP")?)
            .a("StarLevel", ci(r, "StarLevel")?)
            .a("GameAssetUrl", cs(r, "GameAssetUrl")?);
        for c in [
            "HighAgility",
            "HighAgilityGrow",
            "HighAttack",
            "HighAttackGrow",
            "HighBlood",
            "HighBloodGrow",
            "HighDamage",
            "HighDamageGrow",
            "HighDefence",
            "HighDefenceGrow",
            "HighGuard",
            "HighGuardGrow",
            "HighLuck",
            "HighLuckGrow",
        ] {
            item.set(c, ci(r, c)?);
        }
        Some(item)
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "pettemplateinfo", false)
}

// ---------------------------------------------------------------- QuestList

async fn quest_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_quest_list(&app)).await
}

fn quest_condiction(r: &R) -> Option<(i32, El)> {
    let quest_id = ci(r, "QuestID")?;
    Some((
        quest_id,
        El::new("Item_Condiction")
            .a("QuestID", quest_id)
            .a("CondictionID", ci(r, "CondictionID")?)
            .a("CondictionTitle", ts(r, "CondictionTitle"))
            .a("CondictionType", ci(r, "CondictionType")?)
            .a("Para1", ci(r, "Para1")?)
            .a("Para2", ci(r, "Para2")?)
            .a("isOpitional", cb(r, "isOpitional")?),
    ))
}

fn quest_goods(r: &R) -> Option<(i32, El)> {
    let quest_id = ci(r, "QuestID")?;
    let reward_item_id = ci(r, "RewardItemID")?;
    let is_select = cb(r, "IsSelect")?;
    let is_bind = cb(r, "IsBind")?;
    Some((
        quest_id,
        El::new("Item_Good")
            .a("QuestID", quest_id)
            .a("RewardItemID", reward_item_id)
            .a("IsSelect", is_select)
            .a("RewardItemValid", ci(r, "RewardItemValid")?)
            .a("RewardItemCount", ci(r, "RewardItemCount")?)
            .a("StrengthenLevel", ci(r, "StrengthenLevel")?)
            .a("AttackCompose", ci(r, "AttackCompose")?)
            .a("DefendCompose", ci(r, "DefendCompose")?)
            .a("AgilityCompose", ci(r, "AgilityCompose")?)
            .a("LuckCompose", ci(r, "LuckCompose")?)
            .a("IsCount", cb(r, "IsCount")?)
            .a("IsBind", is_bind),
    ))
}

fn quest_info(r: &R) -> Option<(i32, El)> {
    let id = ci(r, "ID")?;
    let mut e = El::new("Item")
        .a("ID", id)
        .a("QuestID", ci(r, "QuestID")?)
        .a("Title", ts(r, "Title"))
        .a("Detail", ts(r, "Detail"))
        .a("Objective", ts(r, "Objective"))
        .a("NeedMinLevel", ci(r, "NeedMinLevel")?)
        .a("NeedMaxLevel", ci(r, "NeedMaxLevel")?)
        .a("PreQuestID", ts(r, "PreQuestID"))
        .a("NextQuestID", ts(r, "NextQuestID"))
        .a("IsOther", ci(r, "IsOther")?)
        .a("CanRepeat", cb(r, "CanRepeat")?);
    for c in [
        "RepeatInterval",
        "RepeatMax",
        "RewardGP",
        "RewardGold",
        "RewardGiftToken",
        "RewardOffer",
        "RewardRiches",
        "RewardBuffID",
        "RewardBuffDate",
        "RewardMoney",
    ] {
        e.set(c, ci(r, c)?);
    }
    let e = e
        .a("Rands", Dec(cdec(r, "Rands")?))
        .a("RandDouble", ci(r, "RandDouble")?)
        .a("TimeMode", cb(r, "TimeMode")?)
        .a("StartDate", cdt(r, "StartDate")?)
        .a("EndDate", cdt(r, "EndDate")?)
        .a("MapID", ci(r, "MapID")?)
        .a("AutoEquip", cb(r, "AutoEquip")?)
        .a("RewardMedal", ci(r, "RewardMedal")?)
        .a("Rank", ts(r, "Rank"))
        .a("StarLev", ci(r, "StarLev")?)
        .a("NotMustCount", ci(r, "NotMustCount")?);
    Some((id, e))
}

/// GetALlQuest + GetAllQuestGoods + GetAllQuestCondiction: each quest with its conditions, then
/// its rewards (matched on QuestID == quest.ID).
pub async fn build_quest_list(app: &App) -> String {
    let quests = rows(app, DbName::Game, "SP_Quest_All").await;
    let goods = rows(app, DbName::Game, "SP_Quest_Goods_All").await;
    let conds = rows(app, DbName::Game, "SP_Quest_Condiction_All").await;
    let quests: Vec<(i32, El)> = quests.iter().map_while(quest_info).collect();
    let goods: Vec<(i32, El)> = goods.iter().map_while(quest_goods).collect();
    let conds: Vec<(i32, El)> = conds.iter().map_while(quest_condiction).collect();
    let mut result = El::new("Result");
    for (id, mut q) in quests {
        for (_, c) in conds.iter().filter(|(qid, _)| *qid == id) {
            q.add(c.clone());
        }
        for (_, g) in goods.iter().filter(|(qid, _)| *qid == id) {
            q.add(g.clone());
        }
        result.add(q);
    }
    create_compress_xml(app, &finish(result, true), "QuestList", true)
}

// ---------------------------------------------------------------- runetemplatelist

async fn rune_template_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_rune_template_list(&app)).await
}

/// An empty RuneTemplate element, written twice: runetemplatelist_out.xml (text) and
/// runetemplatelist.xml (compressed, whose message is returned).
pub async fn build_rune_template_list(app: &App) -> String {
    let result = finish(El::new("Result"), true).c(El::new("RuneTemplate"));
    create_compress_xml(app, &result, "runetemplatelist_out", false);
    create_compress_xml(app, &result, "runetemplatelist", true)
}

// ---------------------------------------------------------------- serverconfig

async fn server_config(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_server_config(&app)).await
}

/// ServiceBussiness.GetAllServerProperty -> FlashUtils.CreateServerConfig; ServerConfig.xml, plain text.
pub async fn build_server_config(app: &App) -> String {
    let rs = rows(app, DbName::Player, "SP_Server_Config").await;
    let mut result = El::new("Result");
    for r in &rs {
        result.add(El::new("Item").a("Name", ts(r, "Name")).a("Value", ts(r, "Value")));
    }
    create_compress_xml(app, &finish(result, true), "ServerConfig", false)
}

// ---------------------------------------------------------------- shop

struct ShopItem {
    id: i32,
    shop_id: i32,
    group_id: i32,
    template_id: i32,
    buy_type: i32,
    is_vouch: i32,
    label: f32,
    beat: String,
    prices: [i32; 21],
    is_bind: i32,
    is_continue: bool,
    is_cheap: bool,
    limit_count: i32,
    start_date: NaiveDateTime,
    end_date: NaiveDateTime,
}

const SHOP_PRICES: [&str; 21] = [
    "AUnit", "APrice1", "AValue1", "APrice2", "AValue2", "APrice3", "AValue3", "BUnit", "BPrice1", "BValue1", "BPrice2", "BValue2",
    "BPrice3", "BValue3", "CUnit", "CPrice1", "CValue1", "CPrice2", "CValue2", "CPrice3", "CValue3",
];

impl ShopItem {
    fn price(&self, name: &str) -> i32 {
        self.prices[SHOP_PRICES.iter().position(|p| *p == name).unwrap_or(0)]
    }
}

/// ProduceBussiness.GetALllShop (SP_Shop_All), every field parsed from its text.
async fn all_shop(app: &App) -> Vec<ShopItem> {
    let rs = rows(app, DbName::Game, "SP_Shop_All").await;
    rs.iter()
        .map_while(|r| {
            let id = pi(r, "ID")?;
            let shop_id = pi(r, "ShopID")?;
            let group_id = pi(r, "GroupID")?;
            let template_id = pi(r, "TemplateID")?;
            let buy_type = pi(r, "BuyType")?;
            let is_vouch = pi(r, "IsVouch")?;
            let label = pi(r, "Label")? as f32;
            // decimal.Parse of the text keeps its digits as written.
            let beat = ts(r, "Beat").trim().to_string();
            beat.parse::<f64>().ok()?;
            let mut prices = [0; 21];
            for (i, c) in SHOP_PRICES.iter().enumerate() {
                prices[i] = pi(r, c)?;
            }
            Some(ShopItem {
                id,
                shop_id,
                group_id,
                template_id,
                buy_type,
                is_vouch,
                label,
                beat,
                prices,
                is_bind: pi(r, "IsBind")?,
                is_continue: pb(r, "IsContinue")?,
                is_cheap: pb(r, "IsCheap")?,
                limit_count: pi(r, "LimitCount")?,
                start_date: pdt(r, "StartDate")?,
                end_date: pdt(r, "EndDate")?,
            })
        })
        .collect()
}

async fn shop_item_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_shop_item_list(&app)).await
}

/// GetALllShop -> FlashUtils.CreateShopInfo, inside a Store element.
pub async fn build_shop_item_list(app: &App) -> String {
    let mut store = El::new("Store");
    for s in all_shop(app).await {
        let mut e = El::new("Item")
            .a("ID", s.id)
            .a("ShopID", s.shop_id)
            .a("GroupID", s.group_id)
            .a("TemplateID", s.template_id)
            .a("BuyType", s.buy_type)
            .a("IsContinue", s.is_continue)
            .a("IsBind", s.is_bind)
            .a("IsVouch", s.is_vouch)
            .a("Label", s.label)
            .a("Beat", Dec(s.beat.clone()));
        for (i, c) in SHOP_PRICES.iter().enumerate() {
            e.set(c, s.prices[i]);
        }
        store.add(
            e.a("IsCheap", s.is_cheap)
                .a("LimitCount", s.limit_count)
                .a("StartDate", s.start_date)
                .a("EndDate", s.end_date),
        );
    }
    let result = El::new("Result").c(store);
    create_compress_xml(app, &finish(result, true), "ShopItemList", true)
}

/// Not a builder: the cheap items (IsCheap, still on sale, Label 4) as text/plain.
async fn shop_cheap_item_list(ctx: &mut Ctx) -> HandlerResult {
    let now = crate::legacy::now();
    let mut result = El::new("Result");
    for s in all_shop(&ctx.app).await {
        if s.is_cheap && s.end_date > now && s.label == 4.0 {
            result.add(
                El::new("Item")
                    .a("ID", s.id)
                    .a("TemplateID", s.template_id)
                    .a("AUnit", s.price("AUnit"))
                    .a("APrice", s.price("APrice1"))
                    .a("AValue", s.price("AValue1"))
                    .a("BUnit", s.price("BUnit"))
                    .a("BPrice", s.price("BPrice1"))
                    .a("BValue", s.price("BValue1"))
                    .a("CUnit", s.price("CUnit"))
                    .a("CPrice", s.price("CPrice1"))
                    .a("CValue", s.price("CValue1"))
                    .a("StartDate", s.start_date)
                    .a("EndDate", s.end_date)
                    .a("BuyType", s.buy_type),
            );
        }
    }
    Ok(Resp::typed("text/plain", finish(result, true).to_xml()))
}

// ---------------------------------------------------------------- ShopGoodsShowList

async fn shop_goods_show_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_shop_goods_show_list(&app)).await
}

/// GetAllShopGoodsShowList -> FlashUtils.CreateShopShowInfo, inside a Store element.
pub async fn build_shop_goods_show_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_ShopGoodsShowList_All").await;
    let mut store = El::new("Store");
    for e in read_all(&rs, |r| Some(El::new("Item").a("Type", ci(r, "Type")?).a("ShopId", ci(r, "ShopId")?))) {
        store.add(e);
    }
    let result = El::new("Result").c(store);
    create_compress_xml(app, &finish(result, true), "ShopGoodsShowList", true)
}

// ---------------------------------------------------------------- suits

async fn suit_part_equip_info_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_suit_part_equip_info_list(&app)).await
}

/// Load_Suit_TemplateID -> FlashUtils.CreateSuit_TemplateID.
pub async fn build_suit_part_equip_info_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_Suit_TemplateID").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        Some(
            El::new("Item")
                .a("ID", ci(r, "ID")?)
                .a("ContainEquip", cs(r, "ContainEquip")?)
                .a("PartName", cs(r, "PartName")?),
        )
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "suitpartequipinfolist", true)
}

async fn suit_template_info_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_suit_template_info_list(&app)).await
}

/// Load_Suit_TemplateInfo -> FlashUtils.CreateSuit_TemplateInfo.
pub async fn build_suit_template_info_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_Suit_TemplateInfo").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        let mut e = El::new("Item").a("SuitId", ci(r, "SuitId")?).a("SuitName", cs(r, "SuitName")?);
        for i in 1..=5 {
            let n = format!("EqipCount{i}");
            e.set(&n, ci(r, &n)?);
            let n = format!("SkillDescribe{i}");
            e.set(&n, cs(r, &n)?);
            let n = format!("Skill{i}");
            e.set(&n, cs(r, &n)?);
        }
        Some(e)
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "suittemplateinfolist", true)
}

// ---------------------------------------------------------------- TemplateAllList

async fn template_all_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_template_all_list(&app)).await
}

/// ProduceBussiness.InitItemTemplateInfo + FlashUtils.CreateItemInfo.
fn item_template(r: &R) -> Option<El> {
    let i = |c: &str| ci(r, c);
    let b = |c: &str| cb(r, c);
    let agility = i("Agility")?;
    let attack = i("Attack")?;
    let can_delete = b("CanDelete")?;
    let can_drop = b("CanDrop")?;
    let can_equip = b("CanEquip")?;
    let can_use = b("CanUse")?;
    let category = i("CategoryID")?;
    let defence = i("Defence")?;
    let level = i("Level")?;
    let luck = i("Luck")?;
    let max_count = i("MaxCount")?;
    let need_sex = i("NeedSex")?;
    let mut props = [0; 8];
    for (k, p) in props.iter_mut().enumerate() {
        *p = i(&format!("Property{}", k + 1))?;
    }
    let quality = i("Quality")?;
    let template_id = i("TemplateID")?;
    let can_compose = b("CanCompose")?;
    let can_strengthen = b("CanStrengthen")?;
    let need_level = i("NeedLevel")?;
    let bind_type = i("BindType")?;
    let fusion_type = i("FusionType")?;
    let fusion_rate = i("FusionRate")?;
    let fusion_need_rate = i("FusionNeedRate")?;
    let refinery_level = i("RefineryLevel")?;
    let reclaim_value = i("ReclaimValue")?;
    let reclaim_type = i("ReclaimType")?;
    let can_recycle = i("CanRecycle")?;
    let suit_id = i("SuitID")?;
    let mut e = El::new("Item")
        .a("AddTime", ts(r, "AddTime"))
        .a("Agility", agility)
        .a("Attack", attack)
        .a("CanCompose", can_compose)
        .a("CanDelete", can_delete)
        .a("CanDrop", can_drop)
        .a("CanEquip", can_equip)
        .a("CanStrengthen", can_strengthen)
        .a("CanUse", can_use)
        .a("CategoryID", category)
        .a("Colors", ts(r, "Colors"))
        .a("Defence", defence)
        .a("Description", ts(r, "Description"))
        .a("Level", level)
        .a("Luck", luck)
        .a("MaxCount", max_count)
        .a("Name", ts(r, "Name"))
        .a("NeedLevel", need_level)
        .a("NeedSex", need_sex)
        .a("Pic", ts(r, "Pic"))
        .a("Data", ts(r, "Data"));
    for (k, p) in props.iter().enumerate() {
        e.set(&format!("Property{}", k + 1), *p);
    }
    Some(
        e.a("Quality", quality)
            .a("Script", ts(r, "Script"))
            .a("BindType", bind_type)
            .a("FusionType", fusion_type)
            .a("FusionRate", fusion_rate)
            .a("FusionNeedRate", fusion_need_rate)
            .a("TemplateID", template_id)
            .a("RefineryLevel", refinery_level)
            .a("Hole", ts(r, "Hole"))
            .a("ReclaimValue", reclaim_value)
            .a("ReclaimType", reclaim_type)
            .a("CanRecycle", can_recycle)
            .a("SuitId", suit_id),
    )
}

/// GetAllGoods (SP_Items_All) -> CreateItemInfo, inside an ItemTemplate element; TemplateAlllist.xml.
pub async fn build_template_all_list(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_Items_All").await;
    let mut template = El::new("ItemTemplate");
    for e in read_all(&rs, item_template) {
        template.add(e);
    }
    let result = El::new("Result").c(template);
    create_compress_xml(app, &finish(result, true), "TemplateAlllist", true)
}

// ---------------------------------------------------------------- totemhonortemplate

async fn totem_honor_template(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_totem_honor_template(&app)).await
}

/// GetAllTotemHonorTemplate -> FlashUtils.CreateTotemHonorTemplate; plain text.
pub async fn build_totem_honor_template(app: &App) -> String {
    let rs = rows(app, DbName::Game, "SP_TotemHonorTemplate_All").await;
    let mut result = El::new("Result");
    for e in read_all(&rs, |r| {
        let id = ci(r, "ID")?;
        let need_money = ci(r, "NeedMoney")?;
        let ty = ci(r, "Type")?;
        let add_honor = ci(r, "AddHonor")?;
        Some(El::new("item").a("ID", id).a("Type", ty).a("NeedMoney", need_money).a("AddHonor", add_honor))
    }) {
        result.add(e);
    }
    create_compress_xml(app, &finish(result, true), "totemhonortemplate", false)
}
