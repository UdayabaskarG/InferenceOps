use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::models::{Alert, GpuDevice, InferenceServer, MetricsSnapshot, QuotaUpdate, UsageEvent, UsageSummary, UserAccount, ClusterServer};
use crate::state::AppState;

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "inferenceops",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub async fn metrics(
    State(state): State<Arc<AppState>>,
) -> Result<Json<MetricsSnapshot>, StatusCode> {
    state
        .snapshot()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn gpus(State(state): State<Arc<AppState>>) -> Result<Json<Vec<GpuDevice>>, StatusCode> {
    let snap = state.snapshot().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(snap.gpus))
}

pub async fn servers(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<ClusterServer>>, StatusCode> {
    let snap = state.snapshot().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(snap.servers))
}

pub async fn inference(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<InferenceServer>>, StatusCode> {
    let snap = state.snapshot().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(snap.inference))
}

pub async fn users(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<UserAccount>>, StatusCode> {
    state
        .db
        .list_users()
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn user_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserAccount>, StatusCode> {
    match state.db.get_user(id) {
        Ok(Some(u)) => Ok(Json(u)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn update_quota(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<QuotaUpdate>,
) -> Result<Json<UserAccount>, StatusCode> {
    match state.db.update_quota(id, body.token_quota) {
        Ok(Some(u)) => Ok(Json(u)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn user_usage(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<UsageEvent>>, StatusCode> {
    state
        .db
        .events_for_user(id, 100)
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn usage_recent(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<UsageEvent>>, StatusCode> {
    state
        .db
        .recent_events(50)
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

pub async fn usage_summaries(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<UsageSummary>>, StatusCode> {
    let users = state
        .db
        .list_users()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut out = Vec::new();
    for u in users {
        let (events_24h, avg_latency_ms) = state
            .db
            .event_count_24h(u.id)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let remaining = (u.token_quota - u.tokens_used).max(0);
        let utilization_pct = if u.token_quota > 0 {
            (u.tokens_used as f64 / u.token_quota as f64) * 100.0
        } else {
            0.0
        };
        out.push(UsageSummary {
            user_id: u.id,
            display_name: u.display_name,
            app_name: u.app_name,
            token_quota: u.token_quota,
            tokens_used: u.tokens_used,
            remaining,
            utilization_pct,
            events_24h,
            avg_latency_ms,
        });
    }
    Ok(Json(out))
}

pub async fn alerts(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Alert>>, StatusCode> {
    let snap = state.snapshot().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(snap.alerts))
}

pub async fn ack_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Alert>, StatusCode> {
    state
        .acknowledge_alert(id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
