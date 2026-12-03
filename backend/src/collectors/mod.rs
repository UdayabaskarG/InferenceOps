pub mod gpu;
pub mod inference;
pub mod seed;

use crate::models::{
    Alert, ClusterServer, ClusterTotals, GpuDevice, InferenceServer, MetricsSnapshot, UserAccount,
};
use chrono::Utc;

pub trait Collector: Send + Sync {
    fn name(&self) -> &str;
    fn collect_gpus(&self) -> Vec<GpuDevice>;
    fn collect_inference(&self) -> Vec<InferenceServer>;
    fn collect_servers(&self) -> Vec<ClusterServer>;
    fn tick(&mut self);
}

pub fn build_snapshot(
    collector: &dyn Collector,
    users: Vec<UserAccount>,
    alerts: Vec<Alert>,
) -> MetricsSnapshot {
    let gpus = collector.collect_gpus();
    let inference = collector.collect_inference();
    let servers = collector.collect_servers();

    let gpu_count = gpus.len() as u32;
    let gpu_util_avg = if gpus.is_empty() {
        0.0
    } else {
        gpus.iter().map(|g| g.utilization_pct).sum::<f32>() / gpu_count as f32
    };
    let tokens_per_sec = inference.iter().map(|i| i.tokens_per_sec).sum();
    let active_requests = inference.iter().map(|i| i.active_requests).sum();
    let idle_gpus = gpus
        .iter()
        .filter(|g| g.utilization_pct < 5.0)
        .count() as u32;
    let overloaded_servers = inference
        .iter()
        .filter(|i| matches!(i.status, crate::models::ServerStatus::Overloaded))
        .count() as u32;
    let users_near_quota = users
        .iter()
        .filter(|u| u.token_quota > 0 && (u.tokens_used as f64 / u.token_quota as f64) >= 0.85)
        .count() as u32;

    MetricsSnapshot {
        servers,
        gpus,
        inference,
        users,
        alerts,
        totals: ClusterTotals {
            gpu_count,
            gpu_util_avg,
            tokens_per_sec,
            active_requests,
            idle_gpus,
            overloaded_servers,
            users_near_quota,
        },
        collected_at: Utc::now(),
    }
}
