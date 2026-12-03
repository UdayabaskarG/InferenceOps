pub mod routes;
pub mod ws;

use axum::{
    routing::{get, patch, post},
    Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

pub fn router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/metrics", get(routes::metrics))
        .route("/api/gpus", get(routes::gpus))
        .route("/api/servers", get(routes::servers))
        .route("/api/inference", get(routes::inference))
        .route("/api/users", get(routes::users))
        .route("/api/users/:id", get(routes::user_by_id))
        .route("/api/users/:id/quota", patch(routes::update_quota))
        .route("/api/users/:id/usage", get(routes::user_usage))
        .route("/api/usage", get(routes::usage_recent))
        .route("/api/usage/summaries", get(routes::usage_summaries))
        .route("/api/alerts", get(routes::alerts))
        .route("/api/alerts/:id/ack", post(routes::ack_alert))
        .route("/ws/metrics", get(ws::metrics_ws))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
