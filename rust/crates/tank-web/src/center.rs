//! Client for Center.Service's ICenterService (CenterServiceClient in the C# code), over its SOAP 1.1
//! endpoint: the shared client in ddt_core::web::center, with this host's HTTP client and settings.

use anyhow::Result;

pub use ddt_core::web::center::{Arg, ServerData};

use crate::app::App;

pub fn endpoint(app: &App) -> String {
    ddt_core::web::center::endpoint(&app.settings)
}

/// Calls an operation and returns the response body's XML.
pub async fn call(app: &App, op: &str, args: &[Arg<'_>]) -> Result<String> {
    ddt_core::web::center::call(&app.http, &app.settings, op, args).await
}

pub async fn call_bool(app: &App, op: &str, args: &[Arg<'_>]) -> Result<bool> {
    ddt_core::web::center::call_bool(&app.http, &app.settings, op, args).await
}

pub async fn call_int(app: &App, op: &str, args: &[Arg<'_>]) -> Result<i32> {
    ddt_core::web::center::call_int(&app.http, &app.settings, op, args).await
}

/// ICenterService.GetServerList.
pub async fn get_server_list(app: &App) -> Result<Vec<ServerData>> {
    ddt_core::web::center::get_server_list(&app.http, &app.settings).await
}

/// ICenterService.ValidateLoginAndGetID(name, password, zoneId, ref userID, ref isFirst).
pub async fn validate_login_and_get_id(app: &App, name: &str, password: &str, zone_id: i32) -> Result<Option<(i32, bool)>> {
    ddt_core::web::center::validate_login_and_get_id(&app.http, &app.settings, name, password, zone_id).await
}

/// ICenterService.CreatePlayer(id, name, password, isFirst).
pub async fn create_player(app: &App, id: i32, name: &str, password: &str, is_first: bool) -> Result<bool> {
    ddt_core::web::center::create_player(&app.http, &app.settings, id, name, password, is_first).await
}

/// ICenterService.ActivePlayer(isActive).
pub async fn active_player(app: &App, is_active: bool) -> Result<bool> {
    ddt_core::web::center::active_player(&app.http, &app.settings, is_active).await
}

/// ICenterService.MailNotice(playerID).
pub async fn mail_notice(app: &App, player_id: i32) -> Result<bool> {
    ddt_core::web::center::mail_notice(&app.http, &app.settings, player_id).await
}
