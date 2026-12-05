//! URL -> handler table (what LegacyHandlerMap built from the .ashx directives). Paths match
//! case-insensitively, as under IIS / ASP.NET Core routing.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

use crate::ctx::{Ctx, HandlerResult};

pub type BoxFut = Pin<Box<dyn Future<Output = (Ctx, HandlerResult)> + Send>>;
pub type HandlerFn = fn(Ctx) -> BoxFut;

#[derive(Default)]
pub struct Registry {
    map: HashMap<String, (String, HandlerFn)>,
}

impl Registry {
    /// `path` as the site serves it, e.g. "/Request/Login.ashx".
    pub fn add(&mut self, path: &str, f: HandlerFn) {
        if self.map.insert(path.to_ascii_lowercase(), (path.to_string(), f)).is_some() {
            panic!("handler registered twice: {path}");
        }
    }

    pub fn get(&self, path: &str) -> Option<HandlerFn> {
        self.map.get(&path.to_ascii_lowercase()).map(|(_, f)| *f)
    }

    pub fn paths(&self) -> Vec<String> {
        let mut v: Vec<String> = self.map.values().map(|(p, _)| p.clone()).collect();
        v.sort();
        v
    }
}

/// Wraps `async fn name(ctx: &mut Ctx) -> HandlerResult` into a registry entry:
/// `r.add("/Request/X.ashx", h!(x));`
#[macro_export]
macro_rules! h {
    ($f:path) => {{
        fn __wrap(mut ctx: $crate::ctx::Ctx) -> $crate::registry::BoxFut {
            Box::pin(async move {
                let r = $f(&mut ctx).await;
                (ctx, r)
            })
        }
        __wrap as $crate::registry::HandlerFn
    }};
}
