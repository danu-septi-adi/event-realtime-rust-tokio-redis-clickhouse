use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

#[derive(Clone, Serialize, Deserialize)]
struct BroadcastMessage {
    channel: String,
    event: String,
    data: Value,
}

#[derive(Default)]
struct RealtimeState {
    messages_sent: u64,
    recent: Vec<BroadcastMessage>,
}

fn app_mode() -> String {
    std::env::var("APP_MODE").unwrap_or_else(|_| "standalone".to_string())
}

async fn live() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "realtime-engine",
        "mode": app_mode()
    }))
}

async fn ready(state: axum::extract::State<Arc<Mutex<RealtimeState>>>) -> Json<Value> {
    let st = state.lock().unwrap();
    Json(json!({
        "status": "ready",
        "service": "realtime-engine",
        "mode": app_mode(),
        "messages_sent": st.messages_sent,
        "redis": std::env::var("REDIS_URL").unwrap_or_else(|_| "unconfigured (standalone)".into())
    }))
}

async fn broadcast(
    state: axum::extract::State<Arc<Mutex<RealtimeState>>>,
    Json(msg): Json<BroadcastMessage>,
) -> Json<Value> {
    let mut st = state.lock().unwrap();
    st.messages_sent += 1;
    let channel = msg.channel.clone();
    st.recent.push(msg);
    if st.recent.len() > 200 {
        st.recent.remove(0);
    }
    Json(json!({
        "status": "broadcasted",
        "channel": channel,
        "mode": app_mode(),
        "messages_sent": st.messages_sent
    }))
}

async fn recent(state: axum::extract::State<Arc<Mutex<RealtimeState>>>) -> Json<Value> {
    let st = state.lock().unwrap();
    Json(json!({
        "mode": app_mode(),
        "messages_sent": st.messages_sent,
        "data": st.recent
    }))
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(RealtimeState::default()));
    let app = Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route("/api/v1/realtime/broadcast", post(broadcast))
        .route("/api/v1/realtime/recent", get(recent))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8602);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("[realtime-engine] listening on {addr} (APP_MODE={})", app_mode());
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
