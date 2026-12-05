//! CreateAllXml.ashx: rebuilds every template XML file the client loads, in the C# order.

use crate::ctx::{Ctx, HandlerResult, Resp};
use crate::handlers::{templates_a as a, templates_b as b};
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/CreateAllXml.ashx", crate::h!(create_all_xml));
}

async fn create_all_xml(ctx: &mut Ctx) -> HandlerResult {
    if !ctx.admin_ip_ok() {
        return Ok(Resp::text("IP is not valid!"));
    }
    let app = ctx.app.clone();
    let app = &*app;
    let mut out = String::new();
    out += &a::build_active_list(app).await;
    out += &a::build_ball_list(app).await;
    out += &a::build_load_maps_items(app).await;
    out += &a::build_load_pve_items(app).await;
    out += &b::build_quest_list(app).await;
    out += &b::build_template_all_list(app).await;
    out += &b::build_shop_item_list(app).await;
    out += &a::build_load_items_category(app).await;
    out += &a::build_item_strengthen_list(app).await;
    out += &b::build_map_server_list(app).await;
    out += &a::build_consortia_level_list(app).await;
    out += &a::build_daily_award_list(app).await;
    out += &b::build_npc_info_list(app).await;
    out += &b::build_login_award_item_template(app).await;
    out += &a::build_event_reward_item_list(app).await;
    out += &b::build_server_config(app).await;
    out += &b::build_shop_goods_show_list(app).await;
    out += &b::build_new_title(app).await;
    out += &b::build_pet_skill_element_info(app).await;
    out += &b::build_pet_skill_info(app).await;
    out += &b::build_pet_skill_template_info(app).await;
    out += &b::build_pet_template_info(app).await;
    out += &a::build_card_update_condition(app).await;
    out += &a::build_card_update_info(app).await;
    out += &a::build_activity_system_items(app).await;
    out += &b::build_suit_template_info_list(app).await;
    out += &a::build_daily_league_level_list(app).await;
    out += &a::build_daily_league_award_list(app).await;
    Ok(Resp::typed("text/plain", out))
}
