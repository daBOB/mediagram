//! One screen's socket: its frames go to the room and back, and it ends when either side goes quiet.

use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;

use super::AppState;
use crate::room_loop::Event;

const MAX_FRAME_BYTES: usize = 16 * 1024;
/// The host pings every socket this often. A browser answers by itself, even from a page in the background.
const PING_EVERY: Duration = Duration::from_secs(2);
/// A socket silent this long is gone. A phone that walks off the Wi-Fi never closes its socket, and the
/// network stack would keep its player seated for a quarter of an hour, so the game could never pause.
pub(crate) const SILENT_AFTER: Duration = Duration::from_secs(6);

pub(super) async fn ws_handler(
    ws: WebSocketUpgrade,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
) -> Response {
    let local = peer.ip().is_loopback();
    ws.max_message_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| client(socket, state, local))
}

async fn client(socket: WebSocket, state: AppState, local: bool) {
    let id = state.next_conn.fetch_add(1, Ordering::Relaxed);
    let (tx, mut outbound) = mpsc::unbounded_channel::<String>();
    if state.events.send(Event::Connect(id, local, tx)).is_err() {
        return;
    }
    let (mut sink, mut stream) = socket.split();

    let mut writer = tokio::spawn(async move {
        let mut ping = tokio::time::interval(PING_EVERY);
        loop {
            let msg = tokio::select! {
                text = outbound.recv() => match text {
                    Some(text) => Message::Text(text.into()),
                    None => break,
                },
                _ = ping.tick() => Message::Ping(Default::default()),
            };
            if sink.send(msg).await.is_err() {
                break;
            }
        }
    });

    let events = state.events.clone();
    let reader = async move {
        // any frame counts as a sign of life, the pong to the host's ping included
        while let Ok(Some(Ok(msg))) = tokio::time::timeout(SILENT_AFTER, stream.next()).await {
            match msg {
                Message::Text(text) => {
                    if events.send(Event::Text(id, text.as_str().to_owned())).is_err() {
                        break;
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    };
    // The writer ends when the room task does, which closes the socket.
    tokio::select! {
        _ = reader => {}
        _ = &mut writer => {}
    }

    let _ = state.events.send(Event::Disconnect(id));
    writer.abort();
    tracing::debug!(conn = id, "disconnected");
}
