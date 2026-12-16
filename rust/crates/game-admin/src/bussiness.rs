//! The Bussiness calls GameAdmin.Web makes: ProduceBussiness (item templates, server notices),
//! ServiceBussiness (Server_Config), PlayerBussiness (SendMail, AddGoods), ItemMgr and
//! WorldEventMgr.SendItemsToMail. Every C# method catches its exceptions (logs, returns false /
//! null / what was read so far); so do these.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDateTime;
use ddt_core::{DbName, P, R};
use game_logic::data::item_template_info::ItemTemplateInfo;
use game_logic::mgr::item_mgr::init_item_template_info;

use crate::app::App;
use crate::item_html;
use crate::json::{obj, Json};

/// ProduceBussiness derives from BaseCrossBussiness: crosszoneString (Project_Game34).
const PRODUCE_DB: DbName = DbName::Game;
/// PlayerBussiness / ServiceBussiness derive from BaseBussiness: conString (Project_Player34).
const PLAYER_DB: DbName = DbName::Player;

fn now() -> NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// `while (reader.Read()) list.Add(InitItemTemplateInfo(reader));` in a try/catch that logs "Init".
async fn read_templates(app: &App, procedure: &str, params: &[(&str, P)]) -> Vec<ItemTemplateInfo> {
    match app.db.call(PRODUCE_DB, procedure, params).await {
        Ok(res) => res.rows().iter().map(init_item_template_info).collect(),
        Err(e) => {
            tracing::error!("Init: {e:#}");
            Vec::new()
        }
    }
}

// ---------------------------------------------------------------- ProduceBussiness

/// ProduceBussiness.GetSingleGoods (Bussiness/ProduceBussiness.cs:2182): SP_Items_Single.
pub async fn get_single_goods(app: &App, goods_id: i32) -> Option<ItemTemplateInfo> {
    read_templates(app, "SP_Items_Single", &[("@ID", goods_id.into())]).await.into_iter().next()
}

/// ProduceBussiness.GetSingleCategory (Bussiness/ProduceBussiness.cs:2148): SP_Items_Category_Single.
pub async fn get_single_category(app: &App, category_id: i32) -> Vec<ItemTemplateInfo> {
    read_templates(app, "SP_Items_Category_Single", &[("@CategoryID", category_id.into())]).await
}

/// ProduceBussiness.GetAllGoods (Bussiness/ProduceBussiness.cs:1077): SP_Items_All.
pub async fn get_all_goods(app: &App) -> Vec<ItemTemplateInfo> {
    read_templates(app, "SP_Items_All", &[]).await
}

/// ProduceBussiness.GetFusionType (Bussiness/ProduceBussiness.cs:2090): SP_Items_FusionType.
pub async fn get_fusion_type(app: &App) -> Vec<ItemTemplateInfo> {
    read_templates(app, "SP_Items_FusionType", &[]).await
}

/// SqlDataProvider/Data/EdictumInfo.cs: the members GameAdmin reads.
pub struct EdictumInfo {
    pub id: i32,
    pub title: String,
    pub text: String,
    pub begin_date: NaiveDateTime,
    pub end_date: NaiveDateTime,
}

/// ProduceBussiness.GetAllEdictum (Bussiness/ProduceBussiness.cs:775): SP_Edictum_All read with
/// InitEdictum (ProduceBussiness.cs:2357; its DateTime casts throw on NULL: the rows read so far).
pub async fn get_all_edictum(app: &App) -> Vec<EdictumInfo> {
    let rows: Vec<R> = match app.db.call(PRODUCE_DB, "SP_Edictum_All", &[]).await {
        Ok(res) => res.into_rows(),
        Err(e) => {
            tracing::error!("GetAllEdictum: {e:#}");
            return Vec::new();
        }
    };
    let mut list = Vec::new();
    for r in &rows {
        let (Some(begin), Some(end)) = (r.opt_dt("BeginDate"), r.opt_dt("EndDate")) else {
            tracing::error!("GetAllEdictum: BeginDate/EndDate is NULL");
            break;
        };
        list.push(EdictumInfo { id: r.i32("ID"), title: r.str("Title"), text: r.str("Text"), begin_date: begin, end_date: end });
    }
    list
}

/// ProduceBussiness.SaveEdictum (Bussiness/ProduceBussiness.cs:737): adds a notice (ID 0) or updates it.
pub async fn save_edictum(app: &App, info: &EdictumInfo) -> bool {
    let r = if info.id == 0 {
        app.db
            .execute(
                PRODUCE_DB,
                "INSERT INTO `Edictum_List` (`Title`, `BeginDate`, `BeginTime`, `EndDate`, `EndTime`, `Text`, `IsExist`) VALUES (?, ?, ?, ?, ?, ?, 0)",
                vec![P::from(&info.title), info.begin_date.into(), info.begin_date.into(), info.end_date.into(), info.end_date.into(), P::from(&info.text)],
            )
            .await
    } else {
        app.db
            .execute(
                PRODUCE_DB,
                "UPDATE `Edictum_List` SET `Title` = ?, `Text` = ?, `BeginDate` = ?, `BeginTime` = ?, `EndDate` = ?, `EndTime` = ? WHERE `ID` = ?",
                vec![P::from(&info.title), P::from(&info.text), info.begin_date.into(), info.begin_date.into(), info.end_date.into(), info.end_date.into(), info.id.into()],
            )
            .await
    };
    match r {
        Ok(_) => true,
        Err(e) => {
            tracing::error!("SaveEdictum: {e:#}");
            false
        }
    }
}

/// ProduceBussiness.DeleteEdictum (Bussiness/ProduceBussiness.cs:762).
pub async fn delete_edictum(app: &App, id: i32) -> bool {
    match app.db.execute(PRODUCE_DB, "DELETE FROM `Edictum_List` WHERE `ID` = ?", vec![id.into()]).await {
        Ok(_) => true,
        Err(e) => {
            tracing::error!("DeleteEdictum: {e:#}");
            false
        }
    }
}

// ---------------------------------------------------------------- Shop administration

#[derive(Clone)]
pub struct ShopItem {
    pub id: i32,
    pub shop_id: i32,
    pub group_id: i32,
    pub template_id: i32,
    pub buy_type: i32,
    pub is_continue: bool,
    pub is_bind: i32,
    pub is_vouch: i32,
    pub label: f64,
    pub beat: f64,
    pub a_unit: i32,
    pub a_price1: i32,
    pub a_value1: i32,
    pub a_price2: i32,
    pub a_value2: i32,
    pub a_price3: i32,
    pub a_value3: i32,
    pub b_unit: i32,
    pub b_price1: i32,
    pub b_value1: i32,
    pub b_price2: i32,
    pub b_value2: i32,
    pub b_price3: i32,
    pub b_value3: i32,
    pub c_unit: i32,
    pub c_price1: i32,
    pub c_value1: i32,
    pub c_price2: i32,
    pub c_value2: i32,
    pub c_price3: i32,
    pub c_value3: i32,
    pub is_cheap: bool,
    pub limit_count: i32,
    pub start_date: String,
    pub end_date: String,
    pub sort: i32,
    pub show_in_shop: bool,
    pub show_type: i32,
}

impl ShopItem {
    fn from_row(row: &R, show_type: Option<i32>) -> ShopItem {
        let date = |name| row.opt_dt(name).map(|d| d.format("%Y-%m-%dT%H:%M:%S").to_string()).unwrap_or_default();
        ShopItem {
            id: row.i32("ID"),
            shop_id: row.i32("ShopID"),
            group_id: row.i32("GroupID"),
            template_id: row.i32("TemplateID"),
            buy_type: row.i32("BuyType"),
            is_continue: row.bool("IsContinue"),
            is_bind: row.i32("IsBind"),
            is_vouch: row.i32("IsVouch"),
            label: row.f64("Label"),
            beat: row.f64("Beat"),
            a_unit: row.i32("AUnit"),
            a_price1: row.i32("APrice1"),
            a_value1: row.i32("AValue1"),
            a_price2: row.i32("APrice2"),
            a_value2: row.i32("AValue2"),
            a_price3: row.i32("APrice3"),
            a_value3: row.i32("AValue3"),
            b_unit: row.i32("BUnit"),
            b_price1: row.i32("BPrice1"),
            b_value1: row.i32("BValue1"),
            b_price2: row.i32("BPrice2"),
            b_value2: row.i32("BValue2"),
            b_price3: row.i32("BPrice3"),
            b_value3: row.i32("BValue3"),
            c_unit: row.i32("CUnit"),
            c_price1: row.i32("CPrice1"),
            c_value1: row.i32("CValue1"),
            c_price2: row.i32("CPrice2"),
            c_value2: row.i32("CValue2"),
            c_price3: row.i32("CPrice3"),
            c_value3: row.i32("CValue3"),
            is_cheap: row.bool("IsCheap"),
            limit_count: row.i32("LimitCount"),
            start_date: date("StartDate"),
            end_date: date("EndDate"),
            sort: row.i32("Sort"),
            show_in_shop: show_type.is_some(),
            show_type: show_type.unwrap_or(1),
        }
    }

    pub fn to_json(
        &self,
        template: Option<&ItemTemplateInfo>,
        category_name: &str,
        icon_url: String,
    ) -> Json {
        obj(vec![
            ("ID", self.id.into()),
            ("ShopID", self.shop_id.into()),
            ("GroupID", self.group_id.into()),
            ("TemplateID", self.template_id.into()),
            ("ItemName", template.map(|item| item.name.as_str()).unwrap_or_default().into()),
            ("CategoryID", template.map(|item| item.category_id).unwrap_or_default().into()),
            ("CategoryName", category_name.into()),
            ("IconUrl", icon_url.into()),
            ("BuyType", self.buy_type.into()),
            ("IsContinue", self.is_continue.into()),
            ("IsBind", self.is_bind.into()),
            ("IsVouch", self.is_vouch.into()),
            ("Label", Json::Float(self.label)),
            ("Beat", Json::Float(self.beat)),
            ("AUnit", self.a_unit.into()),
            ("APrice1", self.a_price1.into()),
            ("AValue1", self.a_value1.into()),
            ("APrice2", self.a_price2.into()),
            ("AValue2", self.a_value2.into()),
            ("APrice3", self.a_price3.into()),
            ("AValue3", self.a_value3.into()),
            ("BUnit", self.b_unit.into()),
            ("BPrice1", self.b_price1.into()),
            ("BValue1", self.b_value1.into()),
            ("BPrice2", self.b_price2.into()),
            ("BValue2", self.b_value2.into()),
            ("BPrice3", self.b_price3.into()),
            ("BValue3", self.b_value3.into()),
            ("CUnit", self.c_unit.into()),
            ("CPrice1", self.c_price1.into()),
            ("CValue1", self.c_value1.into()),
            ("CPrice2", self.c_price2.into()),
            ("CValue2", self.c_value2.into()),
            ("CPrice3", self.c_price3.into()),
            ("CValue3", self.c_value3.into()),
            ("IsCheap", self.is_cheap.into()),
            ("LimitCount", self.limit_count.into()),
            ("StartDate", self.start_date.clone().into()),
            ("EndDate", self.end_date.clone().into()),
            ("Sort", self.sort.into()),
            ("ShowInShop", self.show_in_shop.into()),
            ("ShowType", self.show_type.into()),
        ])
    }
}

/// Read the rows and sale-list membership from the same procedures the game server uses.
pub async fn get_shop_items(app: &App) -> Result<Json, String> {
    let rows = app.db.call(PRODUCE_DB, "SP_Shop_All", &[]).await.map_err(|e| format!("SP_Shop_All: {e:#}"))?;
    let listing_rows = app.db.call(PRODUCE_DB, "SP_ShopGoodsShowList_All", &[]).await.map_err(|e| format!("SP_ShopGoodsShowList_All: {e:#}"))?;
    app.items.init(app).await;
    let templates: HashMap<i32, &ItemTemplateInfo> = app
        .items
        .get_all_templates()
        .into_iter()
        .map(|item| (item.template_id, item))
        .collect();
    let categories = crate::pages::category_names(app);
    let mut listings = HashMap::new();
    for row in listing_rows.rows() {
        listings.entry(row.i32("ShopId")).or_insert(row.i32("Type"));
    }
    Ok(Json::Arr(
        rows.rows()
            .iter()
            .map(|row| {
                let item = ShopItem::from_row(row, listings.get(&row.i32("ID")).copied());
                let template = templates.get(&item.template_id).copied();
                let category_name = template
                    .and_then(|template| categories.get(&template.category_id))
                    .map(String::as_str)
                    .unwrap_or_default();
                let icon_url = item_html::icon_url(template, app.resource()).to_lowercase();
                item.to_json(template, category_name, icon_url)
            })
            .collect(),
    ))
}

pub async fn save_shop_item(app: &App, item: &ShopItem, is_update: bool) -> Result<(), String> {
    let existing = app
        .db
        .query(PRODUCE_DB, "SELECT `ID` FROM `Shop` WHERE `ID` = ? LIMIT 1", vec![item.id.into()])
        .await
        .map_err(|e| format!("Checking shop item ID: {e:#}"))?
        .len()
        > 0;
    if existing != is_update {
        return Err(if is_update { "Không tìm thấy món shop cần sửa.".into() } else { "ID món shop đã tồn tại.".into() });
    }

    let params: Vec<(&str, P)> = vec![
        ("@ID", item.id.into()),
        ("@ShopID", item.shop_id.into()),
        ("@GroupID", item.group_id.into()),
        ("@TemplateID", item.template_id.into()),
        ("@BuyType", item.buy_type.into()),
        ("@IsContinue", item.is_continue.into()),
        ("@IsBind", item.is_bind.into()),
        ("@IsVouch", item.is_vouch.into()),
        ("@Label", item.label.into()),
        ("@Beat", item.beat.into()),
        ("@AUnit", item.a_unit.into()),
        ("@APrice1", item.a_price1.into()),
        ("@AValue1", item.a_value1.into()),
        ("@APrice2", item.a_price2.into()),
        ("@AValue2", item.a_value2.into()),
        ("@APrice3", item.a_price3.into()),
        ("@AValue3", item.a_value3.into()),
        ("@BUnit", item.b_unit.into()),
        ("@BPrice1", item.b_price1.into()),
        ("@BValue1", item.b_value1.into()),
        ("@BPrice2", item.b_price2.into()),
        ("@BValue2", item.b_value2.into()),
        ("@BPrice3", item.b_price3.into()),
        ("@BValue3", item.b_value3.into()),
        ("@CUnit", item.c_unit.into()),
        ("@CPrice1", item.c_price1.into()),
        ("@CValue1", item.c_value1.into()),
        ("@CPrice2", item.c_price2.into()),
        ("@CValue2", item.c_value2.into()),
        ("@CPrice3", item.c_price3.into()),
        ("@Sort", item.sort.into()),
        ("@CValue3", item.c_value3.into()),
        ("@IsCheap", item.is_cheap.into()),
        ("@LimitCount", item.limit_count.into()),
        ("@StartDate", item.start_date.as_str().into()),
        ("@EndDate", item.end_date.as_str().into()),
        ("@setUpdate", if is_update { 0 } else { 1 }.into()),
    ];
    let result = app.db.call(PRODUCE_DB, "SP_Insert_Update_ShopItemList", &params).await.map_err(|e| format!("Saving Shop row: {e:#}"))?;
    if result.ret() != Some(if is_update { 1 } else { 0 }) {
        return Err("Stored procedure did not confirm the Shop row save.".into());
    }

    let show_list_exists = app
        .db
        .query(PRODUCE_DB, "SELECT `ShopId` FROM `ShopGoodsShowList` WHERE `ShopId` = ? LIMIT 1", vec![item.id.into()])
        .await
        .map_err(|e| format!("Checking ShopGoodsShowList: {e:#}"))?
        .len()
        > 0;
    if item.show_in_shop {
        let result = if show_list_exists {
            app.db
                .execute(PRODUCE_DB, "UPDATE `ShopGoodsShowList` SET `Type` = ? WHERE `ShopId` = ?", vec![item.show_type.into(), item.id.into()])
                .await
        } else {
            app.db
                .execute(PRODUCE_DB, "INSERT INTO `ShopGoodsShowList` (`Type`, `ShopId`) VALUES (?, ?)", vec![item.show_type.into(), item.id.into()])
                .await
        };
        result.map_err(|e| format!("Updating ShopGoodsShowList: {e:#}"))?;
    } else {
        app.db
            .execute(PRODUCE_DB, "DELETE FROM `ShopGoodsShowList` WHERE `ShopId` = ?", vec![item.id.into()])
            .await
            .map_err(|e| format!("Removing ShopGoodsShowList entry: {e:#}"))?;
    }
    Ok(())
}

pub async fn delete_shop_item(app: &App, id: i32) -> Result<bool, String> {
    let affected = app
        .db
        .execute(
            PRODUCE_DB,
            "DELETE shop, listing FROM `Shop` AS shop LEFT JOIN `ShopGoodsShowList` AS listing ON listing.`ShopId` = shop.`ID` WHERE shop.`ID` = ?",
            vec![id.into()],
        )
        .await
        .map_err(|e| format!("Deleting shop item: {e:#}"))?;
    Ok(affected > 0)
}

// ---------------------------------------------------------------- ServiceBussiness

/// ServiceBussiness.GetServerPropertyByKey (Bussiness/ServiceBussiness.cs:338): the Value of the
/// last row of SP_Server_Config_Single; None when there is none (or on an error).
pub async fn get_server_property_by_key(app: &App, key: &str) -> Option<String> {
    match app.db.call(PLAYER_DB, "SP_Server_Config_Single", &[("@Key", key.into())]).await {
        Ok(res) => res.rows().last().map(|r| r.str("Value")),
        Err(e) => {
            tracing::error!("GetServerConfig: {e:#}");
            None
        }
    }
}

/// ServiceBussiness.UpdateServerPropertyByKey (Bussiness/ServiceBussiness.cs:496): SP_Server_Config_Update.
pub async fn update_server_property_by_key(app: &App, key: &str, value: &str) -> bool {
    match app.db.call(PLAYER_DB, "SP_Server_Config_Update", &[("@Key", key.into()), ("@Value", value.into())]).await {
        Ok(_) => true,
        Err(e) => {
            tracing::error!("Init: {e:#}");
            false
        }
    }
}

// ---------------------------------------------------------------- PlayerBussiness

/// SqlDataProvider/Data/MailInfo.cs with its constructor's defaults.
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
    pub annex_remark: String,
    pub gold: i32,
    pub money: i32,
    pub gift_token: i32,
    pub type_: i32,
    pub valid_date: i32,
}

/// PlayerBussiness.SendMail (Bussiness/PlayerBussiness.cs:4660): SP_Mail_Send, then
/// CenterServiceClient.MailNotice so an online receiver gets it (a failed notice is logged; the
/// result stays the procedure's).
pub async fn send_mail(app: &App, mail: &mut MailInfo) -> bool {
    let params: Vec<(&str, P)> = vec![
        ("@ID", mail.id.into()),
        ("@Annex1", P::from(&mail.annex[0])),
        ("@Annex2", P::from(&mail.annex[1])),
        ("@Content", P::from(&mail.content)),
        ("@Gold", mail.gold.into()),
        ("@IsExist", true.into()),
        ("@Money", mail.money.into()),
        ("@Receiver", P::from(&mail.receiver)),
        ("@ReceiverID", mail.receiver_id.into()),
        ("@Sender", P::from(&mail.sender)),
        ("@SenderID", mail.sender_id.into()),
        ("@Title", P::from(&mail.title)),
        ("@IfDelS", false.into()),
        ("@IsDelete", false.into()),
        ("@IsDelR", false.into()),
        ("@IsRead", false.into()),
        ("@SendTime", now().into()),
        ("@Type", mail.type_.into()),
        ("@Annex1Name", P::from(&mail.annex_name[0])),
        ("@Annex2Name", P::from(&mail.annex_name[1])),
        ("@Annex3", P::from(&mail.annex[2])),
        ("@Annex4", P::from(&mail.annex[3])),
        ("@Annex5", P::from(&mail.annex[4])),
        ("@Annex3Name", P::from(&mail.annex_name[2])),
        ("@Annex4Name", P::from(&mail.annex_name[3])),
        ("@Annex5Name", P::from(&mail.annex_name[4])),
        ("@ValidDate", mail.valid_date.into()),
        ("@AnnexRemark", P::from(&mail.annex_remark)),
        ("@GiftToken", mail.gift_token.into()),
    ];
    let res = match app.db.call(PLAYER_DB, "SP_Mail_Send", &params).await {
        Ok(res) => res,
        Err(e) => {
            tracing::error!("Init: {e:#}");
            return false;
        }
    };
    match res.out_i32("ID") {
        Some(id) => mail.id = id,
        None => {
            // (int)sqlParameters[0].Value of a DBNull throws: caught, the result stays true.
            tracing::error!("Init: SP_Mail_Send returned no @ID");
            return true;
        }
    }
    if let Err(e) = ddt_core::web::center::mail_notice(&app.http, &app.settings, mail.receiver_id).await {
        tracing::error!("Init: MailNotice: {e:#}");
    }
    true
}

/// The ItemInfo members PlayerBussiness.AddGoods writes (SqlDataProvider/Data/ItemInfo.cs), for an
/// item made by ItemInfo.CreateFromTemplate / CloneFromTemplate.
#[derive(Debug, Clone)]
pub struct NewItem {
    pub template: &'static ItemTemplateInfo,
    pub item_id: i32,
    pub user_id: i32,
    pub place: i32,
    pub agility_compose: i32,
    pub attack_compose: i32,
    pub defend_compose: i32,
    pub luck_compose: i32,
    pub begin_date: NaiveDateTime,
    pub color: String,
    pub count: i32,
    pub is_binds: bool,
    pub is_exist: bool,
    pub is_judge: bool,
    pub strengthen_level: i32,
    pub valid_date: i32,
    pub bag_type: i32,
    pub skin: String,
    pub is_used: bool,
    pub remove_type: i32,
    pub holes: [i32; 6],
    pub strengthen_times: i32,
    pub hole5_level: i32,
    pub hole5_exp: i32,
    pub hole6_level: i32,
    pub hole6_exp: i32,
    pub gold_valid_date: i32,
    pub gold_begin_time: NaiveDateTime,
    pub strengthen_exp: i32,
    pub blood: i32,
    pub latent_energy_cur_str: String,
    pub latent_energy_new_str: String,
    pub latent_energy_end_time: NaiveDateTime,
}

impl NewItem {
    /// ItemInfo.CreateFromTemplate(goods, count, type) (SqlDataProvider/Data/ItemInfo.cs:901). The
    /// members the battle engine's port has come from game_logic's CreateFromTemplate; the rest are
    /// the same object initializer's values.
    pub fn create_from_template(goods: &'static ItemTemplateInfo, count: i32, type_: i32) -> NewItem {
        let item = game_logic::data::item_info::ItemInfo::create_from_template(goods, count, type_).expect("goods is not null");
        let now = item.gold_begin_time.get();
        let skin = item.skin.borrow().clone();
        NewItem {
            template: goods,
            item_id: 0,
            user_id: item.user_id.get(),
            place: item.place.get(),
            agility_compose: item.agility_compose.get(),
            attack_compose: item.attack_compose.get(),
            defend_compose: item.defend_compose.get(),
            luck_compose: item.luck_compose.get(),
            begin_date: now,
            color: String::new(),
            count: item.count.get(),
            is_binds: item.is_binds.get(),
            is_exist: true,
            is_judge: true,
            strengthen_level: item.strengthen_level.get(),
            valid_date: item.valid_date.get(),
            bag_type: 0,
            skin,
            is_used: false,
            remove_type: type_,
            holes: [-1; 6],
            strengthen_times: 0,
            hole5_level: 0,
            hole5_exp: 0,
            hole6_level: 0,
            hole6_exp: 0,
            gold_valid_date: item.gold_valid_date.get(),
            gold_begin_time: now,
            strengthen_exp: 0,
            blood: item.blood.get(),
            latent_energy_cur_str: "0,0,0,0".into(),
            latent_energy_new_str: "0,0,0,0".into(),
            latent_energy_end_time: now,
        }
    }

    /// ItemInfo.ValidDate setter (ItemInfo.cs:681): more than 999 days is 365.
    pub fn set_valid_date(&mut self, value: i32) {
        self.valid_date = if value > 999 { 365 } else { value };
    }

    /// ItemInfo.CloneFromTemplate(goods, item) (ItemInfo.cs:812): a copy (ItemID 0) with OpenHole
    /// applied. Err is the exception OpenHole throws on a malformed template Hole.
    pub fn clone_from_template(&self) -> Result<NewItem, String> {
        let mut info = NewItem { item_id: 0, ..self.clone() };
        open_hole(&mut info)?;
        Ok(info)
    }

    /// ItemInfo.IsGold (IsValidGoldItem, ItemInfo.cs:1181).
    fn is_gold(&self) -> bool {
        self.gold_valid_date > 0 && self.gold_begin_time + chrono::Duration::days(self.gold_valid_date as i64) > now()
    }
}

/// Convert.ToInt32(string): null is 0, otherwise int.Parse (Err: the start of the exception's
/// e.ToString()).
pub fn convert_to_int32(s: Option<&str>) -> Result<i32, String> {
    let Some(s) = s else { return Ok(0) };
    s.trim().parse::<i32>().map_err(|e| match e.kind() {
        std::num::IntErrorKind::PosOverflow | std::num::IntErrorKind::NegOverflow => {
            "System.OverflowException: Value was either too large or too small for an Int32.".to_string()
        }
        _ => format!("System.FormatException: The input string '{s}' was not in a correct format."),
    })
}

/// ItemInfo.OpenHole (ItemInfo.cs:1199): Template.Hole is "level,type|..." per hole; a hole whose
/// level the strengthen level reaches and whose type is not -1 opens (-1 becomes 0).
fn open_hole(item: &mut NewItem) -> Result<(), String> {
    for (i, part) in item.template.hole.split('|').enumerate() {
        let f: Vec<&str> = part.split(',').collect();
        let level = convert_to_int32(Some(f[0]))?;
        if item.strengthen_level < level {
            continue;
        }
        let kind = match f.get(1) {
            Some(v) => convert_to_int32(Some(v))?,
            None => return Err("System.IndexOutOfRangeException: Index was outside the bounds of the array.".into()),
        };
        if kind == -1 {
            continue;
        }
        if i < 6 && item.holes[i] < 0 {
            item.holes[i] = 0;
        }
    }
    Ok(())
}

/// PlayerBussiness.AddGoods (Bussiness/PlayerBussiness.cs:335): SP_Users_Items_Add; sets ItemID.
pub async fn add_goods(app: &App, item: &mut NewItem) -> bool {
    let params: Vec<(&str, P)> = vec![
        ("@ItemID", item.item_id.into()),
        ("@UserID", item.user_id.into()),
        ("@TemplateID", item.template.template_id.into()),
        ("@Place", item.place.into()),
        ("@AgilityCompose", item.agility_compose.into()),
        ("@AttackCompose", item.attack_compose.into()),
        ("@BeginDate", item.begin_date.into()),
        ("@Color", P::from(&item.color)),
        ("@Count", item.count.into()),
        ("@DefendCompose", item.defend_compose.into()),
        ("@IsBinds", item.is_binds.into()),
        ("@IsExist", item.is_exist.into()),
        ("@IsJudge", item.is_judge.into()),
        ("@LuckCompose", item.luck_compose.into()),
        ("@StrengthenLevel", item.strengthen_level.into()),
        ("@ValidDate", item.valid_date.into()),
        ("@BagType", item.bag_type.into()),
        ("@Skin", P::from(&item.skin)),
        ("@IsUsed", item.is_used.into()),
        ("@RemoveType", item.remove_type.into()),
        ("@Hole1", item.holes[0].into()),
        ("@Hole2", item.holes[1].into()),
        ("@Hole3", item.holes[2].into()),
        ("@Hole4", item.holes[3].into()),
        ("@Hole5", item.holes[4].into()),
        ("@Hole6", item.holes[5].into()),
        ("@StrengthenTimes", item.strengthen_times.into()),
        ("@Hole5Level", item.hole5_level.into()),
        ("@Hole5Exp", item.hole5_exp.into()),
        ("@Hole6Level", item.hole6_level.into()),
        ("@Hole6Exp", item.hole6_exp.into()),
        ("@IsGold", item.is_gold().into()),
        ("@goldValidDate", item.gold_valid_date.into()),
        ("@goldBeginTime", item.gold_begin_time.into()),
        ("@StrengthenExp", item.strengthen_exp.into()),
        ("@Blood", item.blood.into()),
        ("@latentEnergyCurStr", P::from(&item.latent_energy_cur_str)),
        ("@latentEnergyNewStr", P::from(&item.latent_energy_new_str)),
        ("@latentEnergyEndTime", item.latent_energy_end_time.into()),
    ];
    match app.db.call(PLAYER_DB, "SP_Users_Items_Add", &params).await {
        Ok(res) => match res.out_i32("ItemID") {
            Some(id) => {
                item.item_id = id;
                true
            }
            None => {
                // (int)para[0].Value of a DBNull throws after RunProcedure succeeded: caught, true.
                tracing::error!("Init item.goldBeginTime: {} item.goldValidDate: {}: no @ItemID", item.gold_begin_time, item.gold_valid_date);
                true
            }
        },
        Err(e) => {
            tracing::error!("Init item.goldBeginTime: {} item.goldValidDate: {}: {e:#}", item.gold_begin_time, item.gold_valid_date);
            false
        }
    }
}

// ---------------------------------------------------------------- ItemMgr

/// ItemMgr's template table (Bussiness/Managers/ItemMgr.cs): every template of SP_Items_All by
/// TemplateID (the first row of an ID wins), in the order read.
pub struct ItemTemplates {
    pub list: Vec<&'static ItemTemplateInfo>,
    by_id: HashMap<i32, &'static ItemTemplateInfo>,
}

/// ItemMgr's static state: None until Init has run. ReLoad (after the Items page edits a template)
/// swaps in a fresh table.
#[derive(Default)]
pub struct ItemMgr {
    table: std::sync::RwLock<Option<Arc<ItemTemplates>>>,
    loading: tokio::sync::Mutex<()>,
}

impl ItemMgr {
    /// Reads SP_Items_All. The templates are leaked: ItemInfo holds them as `&'static`
    /// (game_logic::data::item_info); a reload leaks the old table, which is small and rare.
    async fn load(app: &App) -> Arc<ItemTemplates> {
        let mut list = Vec::new();
        let mut by_id = HashMap::new();
        for t in get_all_goods(app).await {
            if let std::collections::hash_map::Entry::Vacant(e) = by_id.entry(t.template_id) {
                let t: &'static ItemTemplateInfo = game_logic::mgr::leak(t);
                e.insert(t);
                list.push(t);
            }
        }
        Arc::new(ItemTemplates { list, by_id })
    }

    fn current(&self) -> Option<Arc<ItemTemplates>> {
        self.table.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// ItemMgr.Init / LoadItem (ItemMgr.cs:144, 164).
    pub async fn init(&self, app: &App) -> bool {
        if self.current().is_some() {
            return true;
        }
        let _guard = self.loading.lock().await;
        if self.current().is_none() {
            let table = Self::load(app).await;
            *self.table.write().unwrap_or_else(|e| e.into_inner()) = Some(table);
        }
        true
    }

    /// ItemMgr.ReLoad: reads the templates again.
    pub async fn reload(&self, app: &App) {
        let _guard = self.loading.lock().await;
        let table = Self::load(app).await;
        *self.table.write().unwrap_or_else(|e| e.into_inner()) = Some(table);
    }

    /// ItemMgr.FindItemTemplate (ItemMgr.cs:73): loads the templates first when Init has not run.
    pub async fn find_item_template(&self, app: &App, template_id: i32) -> Option<&'static ItemTemplateInfo> {
        self.init(app).await;
        self.current().and_then(|t| t.by_id.get(&template_id).copied())
    }

    /// ItemMgr.GetAllTemplates (ItemMgr.cs:67): empty until the templates are loaded.
    pub fn get_all_templates(&self) -> Vec<&'static ItemTemplateInfo> {
        self.current().map(|t| t.list.clone()).unwrap_or_default()
    }
}

// ---------------------------------------------------------------- WorldEventMgr

/// WorldEventMgr.SendItemsToMail(infos, PlayerId, Nickname, title, content)
/// (Bussiness/Managers/WorldEventMgr.cs:21): items with MaxCount 1 are split into single items,
/// each item is inserted (AddGoods), and they are mailed by 5 (one mail per 5 attachments), from
/// "Hệ Thống", type 9. Returns the last SendMail's result; Err is an exception C# lets out
/// (OpenHole on a malformed Hole).
pub async fn send_items_to_mail(app: &App, infos: Vec<NewItem>, player_id: i32, nickname: &str, title: &str, content: Option<&str>) -> Result<bool, String> {
    let mut flag = false;
    let mut list: Vec<NewItem> = Vec::new();
    for info in infos {
        if info.template.max_count == 1 {
            for _ in 0..info.count {
                let mut item = info.clone_from_template()?;
                item.count = 1;
                list.push(item);
            }
        } else {
            list.push(info);
        }
    }
    let mut i = 0;
    while i < list.len() {
        let mut mail = MailInfo {
            title: title.to_string(),
            receiver: nickname.to_string(),
            receiver_id: player_id,
            sender: "Hệ Thống".into(),
            sender_id: 0,
            type_: 9,
            ..Default::default()
        };
        let mut builder = app.lang.t("Game.Server.GameUtils.CommonBag.AnnexRemark", &[]);
        let mut builder2 = String::new();
        for slot in 0..5 {
            let Some(info) = list.get_mut(i + slot) else { continue };
            if info.item_id == 0 {
                add_goods(app, info).await;
            }
            mail.annex[slot] = info.item_id.to_string();
            mail.annex_name[slot] = info.template.name.clone();
            let line = format!("{}、{}x{};", slot + 1, mail.annex_name[slot], info.count);
            builder += &line;
            builder2 += &line;
        }
        mail.annex_remark = builder;
        mail.content = content.map(str::to_string).unwrap_or(builder2);
        flag = send_mail(app, &mut mail).await;
        i += 5;
    }
    Ok(flag)
}
