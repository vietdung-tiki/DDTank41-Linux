//! Template lists the client loads as static XML (Tank.Request/<Name>.xml), rebuilt from the
//! database by these admin-only handlers.

use ddt_core::{DbName, El};

use crate::app::App;
use crate::ctx::{Ctx, HandlerResult, Resp};
use crate::legacy::create_compress_xml;
use crate::registry::Registry;

pub fn register(r: &mut Registry) {
    r.add("/Request/BallList.ashx", crate::h!(ball_list));
}

/// `if (ValidAdminIP) Write(Bulid()) else Write("IP is not valid!")`, the shape of every builder.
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

// ---------------------------------------------------------------- BallList

async fn ball_list(ctx: &mut Ctx) -> HandlerResult {
    let app = ctx.app.clone();
    admin_only(ctx, build_ball_list(&app)).await
}

/// BallList.Bulid: SP_Ball_All -> FlashUtils.CreateBallInfo.
pub async fn build_ball_list(app: &App) -> String {
    let mut result = El::new("Result");
    let ok = match app.db.call(DbName::Game, "SP_Ball_All", &[]).await {
        Ok(rows) => {
            for b in rows.rows() {
                result.add(
                    El::new("Item")
                        .a("ID", b.i32("ID"))
                        .a("Power", b.f64("Power"))
                        .a("Radii", b.i32("Radii"))
                        .a("FlyingPartical", b.str("FlyingPartical"))
                        .a("BombPartical", b.str("BombPartical"))
                        .a("Crater", b.str("Crater"))
                        .a("AttackResponse", b.i32("AttackResponse"))
                        .a("IsSpin", b.bool("IsSpin"))
                        .a("SpinV", b.i32("SpinV"))
                        .a("SpinVA", b.f64("SpinVA"))
                        .a("Amount", b.i32("Amount"))
                        .a("Wind", b.i32("Wind"))
                        .a("DragIndex", b.i32("DragIndex"))
                        .a("Weight", b.i32("Weight"))
                        .a("Shake", b.bool("Shake"))
                        .a("ShootSound", b.str("ShootSound"))
                        .a("BombSound", b.str("BombSound"))
                        .a("ActionType", b.i32("ActionType"))
                        .a("Mass", b.i32("Mass")),
                );
            }
            true
        }
        Err(e) => {
            tracing::error!("BallList: {e:#}");
            false
        }
    };
    create_compress_xml(app, &finish(result, ok), "BallList", true)
}
