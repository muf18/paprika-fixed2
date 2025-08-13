use axum::extract::WebSocketUpgrade;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::Message;
use time::OffsetDateTime;

use proto::paprika::stream::{PriceUpdate, Subscribe, Ack};
use stream_core::adapter::{self, ExchangeAdapter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let app = Router::new().route("/ws", get(ws_handler));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: axum::extract::ws::WebSocket) {
    // On connect, send an Ack
    let ack = Ack{ status: "ok".into(), message: "connected".into() };
    let mut buf = Vec::new();
    prost::Message::encode(&ack, &mut buf).ok();
    let _ = socket.send(axum::extract::ws::Message::Binary(buf)).await;

    // Spawn a task to send synthetic PriceUpdates every 200ms
    let (mut tx, mut rx) = socket.split();

    let mut interval = tokio::time::interval(std::time::Duration::from_millis(200));
    tokio::spawn(async move {
        loop {
            interval.tick().await;
            let now = OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap();
            let pu = PriceUpdate {
                symbol: "BTC/USD".into(),
                venue: "Synthetic".into(),
                sequence_number: 1,
                price: "65000.00".into(),
                size: "0.001".into(),
                side: "buy".into(),
                best_bid: "64995.00".into(),
                best_ask: "65005.00".into(),
                vwap: "64999.99".into(),
                cum_volume: "1.2345".into(),
                timeframe: "1m".into(),
                server_time: now,
            };
            let mut buf = Vec::new();
            if prost::Message::encode(&pu, &mut buf).is_ok() {
                if tx.send(axum::extract::ws::Message::Binary(buf)).await.is_err() { break; }
            }
        }
    });

    while let Some(msg) = rx.next().await {
        match msg {
            Ok(axum::extract::ws::Message::Binary(_data)) => {
                // Client can send Subscribe but we ignore details for CI
            }
            Ok(axum::extract::ws::Message::Close(_)) | Err(_) => break,
            _ => {}
        }
    }
}