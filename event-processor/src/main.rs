use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    net::SocketAddr,
    sync::{Arc, Mutex},
};

#[derive(Clone, Serialize, Deserialize)]
struct DomainEvent {
    id: String,
    event_type: String,
    source: String,
    payload: Value,
}

#[derive(Default)]
struct ProcessorState {
    seen_ids: HashSet<String>,
    events: Vec<DomainEvent>,
    duplicates_dropped: u64,
}

fn app_mode() -> String {
    std::env::var("APP_MODE").unwrap_or_else(|_| "standalone".to_string())
}

async fn live() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "event-processor",
        "mode": app_mode()
    }))
}

async fn ready(state: axum::extract::State<Arc<Mutex<ProcessorState>>>) -> Json<Value> {
    let st = state.lock().unwrap();
    Json(json!({
        "status": "ready",
        "service": "event-processor",
        "mode": app_mode(),
        "processed": st.events.len(),
        "duplicates_dropped": st.duplicates_dropped,
        "rabbitmq": std::env::var("RABBITMQ_URL").unwrap_or_else(|_| "unconfigured (standalone)".into()),
        "clickhouse": std::env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "unconfigured (standalone)".into())
    }))
}

async fn ingest(
    state: axum::extract::State<Arc<Mutex<ProcessorState>>>,
    Json(evt): Json<DomainEvent>,
) -> Json<Value> {
    let mut st = state.lock().unwrap();
    if !st.seen_ids.insert(evt.id.clone()) {
        st.duplicates_dropped += 1;
        return Json(json!({ "status": "duplicate", "id": evt.id }));
    }
    let id = evt.id.clone();
    st.events.push(evt);
    if st.events.len() > 500 {
        st.events.remove(0);
    }
    Json(json!({
        "status": "processed",
        "id": id,
        "mode": app_mode(),
        "total": st.events.len()
    }))
}

async fn list_events(state: axum::extract::State<Arc<Mutex<ProcessorState>>>) -> Json<Value> {
    let st = state.lock().unwrap();
    Json(json!({
        "mode": app_mode(),
        "count": st.events.len(),
        "duplicates_dropped": st.duplicates_dropped,
        "data": st.events
    }))
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(ProcessorState::default()));
    let app = Router::new()
        .route("/health/live", get(live))
        .route("/health/ready", get(ready))
        .route("/api/v1/events", get(list_events).post(ingest))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8601);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("[event-processor] listening on {addr} (APP_MODE={})", app_mode());
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
