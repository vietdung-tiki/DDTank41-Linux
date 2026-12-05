//! WebSocket -> TCP bridge so the game socket works under Ruffle in a browser (Ruffle's
//! socketProxy: binary frames carry the raw TCP bytes). Only the configured game ports are
//! reachable, so this is not an open proxy.

use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::app::App;

pub async fn bridge(app: Arc<App>, ws: WebSocket, tcp: TcpStream, peer: String, port: u16) {
    let target = app.web.socket_target.clone();
    tracing::info!("Socket proxy: {peer} <-> {target}:{port} opened");
    let _ = tcp.set_nodelay(true);
    let (mut rd, mut wr) = tcp.into_split();
    let (mut tx, mut rx) = ws.split();
    let up = async {
        while let Some(Ok(msg)) = rx.next().await {
            match msg {
                Message::Binary(b) => {
                    if wr.write_all(&b).await.is_err() {
                        break;
                    }
                }
                Message::Text(t) => {
                    if wr.write_all(t.as_bytes()).await.is_err() {
                        break;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };
    let down = async {
        let mut buf = vec![0u8; 16 * 1024];
        loop {
            match rd.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if tx.send(Message::Binary(buf[..n].to_vec().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
        let _ = tx.send(Message::Close(None)).await;
    };
    tokio::select! {
        _ = up => {},
        _ = down => {},
    }
    tracing::info!("Socket proxy: {peer} <-> {target}:{port} closed");
}

/// The Ruffle config entry that routes the game socket through this proxy.
pub fn ruffle_config(app: &App) -> String {
    let ws_base = app.web.public_base_url.replace("https://", "wss://").replace("http://", "ws://");
    let items: Vec<String> = app
        .web
        .socket_ports
        .iter()
        .map(|p| format!("{{host:\"{}\",port:{p},proxyUrl:\"{ws_base}/socket/{p}\"}}", app.web.socket_host))
        .collect();
    format!("[{}]", items.join(","))
}
