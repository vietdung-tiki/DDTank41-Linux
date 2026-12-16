//! The "Items" page (Admin/items.aspx, AdminMethods.cs GetItemTemplates / ReloadShop): every item
//! template, filtered and paged here, with the shop rows that sell it; and the button that makes the
//! client and the game servers read the shop again.

use std::collections::HashMap;

use ddt_core::DbName;

use crate::app::App;
use crate::item_html;
use crate::json::{obj, Json};

/// Shop tabs (ShopGoodsShowList.Type) the client never lists: renew, room props, mini game and world
/// boss rewards, farm, quick buy... A shop row only in these is not "on sale".
pub const HIDDEN_TABS: &[i32] = &[49, 56, 72, 88, 89, 91, 92, 99, 110, 200];

#[derive(Default)]
struct Sale {
    ids: Vec<i32>,
    on_sale: bool,
}

/// GetItemTemplates: Keyword matches the name (accents ignored) or the TemplateID; CategoryID 0 = all;
/// Sex -1 = all, else NeedSex; Sale 0 = all, 1 on sale, 2 in the shop table but not on sale, 3 not in
/// the shop table. Categories counts what the other filters leave, before the category filter.
pub async fn get_item_templates(
    app: &App,
    keyword: Option<&str>,
    category_id: i32,
    sex: i32,
    sale: i32,
    page: i32,
    page_size: i32,
) -> Result<Json, String> {
    app.items.init(app).await;
    let rows = app.db.call(DbName::Game, "SP_Shop_All", &[]).await.map_err(|e| format!("SP_Shop_All: {e:#}"))?;
    let listing_rows = app
        .db
        .call(DbName::Game, "SP_ShopGoodsShowList_All", &[])
        .await
        .map_err(|e| format!("SP_ShopGoodsShowList_All: {e:#}"))?;
    let mut tabs: HashMap<i32, Vec<i32>> = HashMap::new();
    for row in listing_rows.rows() {
        tabs.entry(row.i32("ShopId")).or_default().push(row.i32("Type"));
    }
    let now = chrono::Local::now().naive_local();
    let mut sales: HashMap<i32, Sale> = HashMap::new();
    for row in rows.rows() {
        let id = row.i32("ID");
        let entry = sales.entry(row.i32("TemplateID")).or_default();
        if !entry.ids.contains(&id) {
            entry.ids.push(id);
        }
        let visible = tabs.get(&id).is_some_and(|t| t.iter().any(|t| !HIDDEN_TABS.contains(t)));
        let started = row.opt_dt("StartDate").is_none_or(|d| d <= now);
        let not_ended = row.opt_dt("EndDate").is_none_or(|d| d > now);
        if visible && started && not_ended {
            entry.on_sale = true;
        }
    }

    let folded = crate::methods::fold_text(keyword.unwrap_or("").trim());
    let mut items = app.items.get_all_templates();
    items.sort_by_key(|i| i.template_id);
    let sale_state = |template_id: i32| match sales.get(&template_id) {
        Some(s) if s.on_sale => 1,
        Some(_) => 2,
        None => 3,
    };
    let base: Vec<_> = items
        .into_iter()
        .filter(|i| folded.is_empty() || i.template_id.to_string().contains(&folded) || crate::methods::fold_text(&i.name).contains(&folded))
        .filter(|i| sex < 0 || i.need_sex == sex)
        .filter(|i| sale <= 0 || sale_state(i.template_id) == sale)
        .collect();

    let names = crate::pages::category_names(app);
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for i in &base {
        *counts.entry(i.category_id).or_default() += 1;
    }
    let mut category_ids: Vec<i32> = counts.keys().copied().collect();
    category_ids.sort();
    let categories: Vec<Json> = category_ids
        .into_iter()
        .map(|id| {
            obj(vec![
                ("ID", id.into()),
                ("Name", names.get(&id).cloned().unwrap_or_else(|| format!("Danh mục {id}")).into()),
                ("Count", counts[&id].into()),
            ])
        })
        .collect();

    let filtered: Vec<_> = base.into_iter().filter(|i| category_id == 0 || i.category_id == category_id).collect();
    let page_size = page_size.clamp(10, 200);
    let page_count = ((filtered.len() as i32) + page_size - 1) / page_size;
    let page = page.clamp(1, page_count.max(1));
    let start = ((page - 1) * page_size) as usize;
    let list: Vec<Json> = filtered
        .iter()
        .skip(start)
        .take(page_size as usize)
        .map(|i| {
            let s = sales.get(&i.template_id);
            obj(vec![
                ("TemplateID", i.template_id.into()),
                ("Name", i.name.as_str().into()),
                ("CategoryID", i.category_id.into()),
                ("CategoryName", names.get(&i.category_id).cloned().unwrap_or_default().into()),
                ("NeedSex", i.need_sex.into()),
                ("Level", i.level.into()),
                ("Quality", i.quality.into()),
                ("Description", i.description.as_str().into()),
                ("Attack", i.attack.into()),
                ("Defence", i.defence.into()),
                ("Agility", i.agility.into()),
                ("Luck", i.luck.into()),
                ("MaxCount", i.max_count.into()),
                ("IconUrl", item_html::icon_url(Some(i), app.resource()).to_lowercase().into()),
                ("ShopIDs", Json::Arr(s.map(|s| s.ids.iter().map(|&id| id.into()).collect()).unwrap_or_default())),
                ("OnSale", s.is_some_and(|s| s.on_sale).into()),
            ])
        })
        .collect();
    Ok(obj(vec![
        ("Total", (filtered.len() as i32).into()),
        ("Page", page.into()),
        ("PageSize", page_size.into()),
        ("PageCount", page_count.max(1).into()),
        ("Items", Json::Arr(list)),
        ("Categories", Json::Arr(categories)),
    ]))
}

/// ReloadShop: Tank.Web rebuilds ShopItemList.xml and ShopGoodsShowList.xml (the shop the client
/// loads; only an admin IP may ask, and this program runs next to it), then the center server makes
/// every game server re-read the shop tables.
pub async fn reload_shop(app: &App) -> Json {
    let base = app.setting("Admin.RequestUrl").filter(|u| !u.is_empty()).unwrap_or("http://127.0.0.1:16200/Request/");
    let base = base.trim_end_matches('/');
    let mut xml = true;
    for page in ["ShopItemList.ashx", "ShopGoodsShowList.ashx"] {
        let ok = match app.http.get(format!("{base}/{page}")).timeout(std::time::Duration::from_secs(120)).send().await {
            Ok(r) => r.status().is_success() && r.text().await.map(|t| !t.contains("IP is not valid")).unwrap_or(false),
            Err(e) => {
                tracing::warn!("ReloadShop {page}: {e}");
                false
            }
        };
        xml &= ok;
    }
    let servers = match ddt_core::web::center::reload(&app.http, &app.settings, "shop").await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!("ReloadShop: center reload failed: {e:#}");
            false
        }
    };
    tracing::info!("ReloadShop: client XML {xml}, game servers {servers}");
    obj(vec![("Xml", xml.into()), ("Servers", servers.into())])
}
