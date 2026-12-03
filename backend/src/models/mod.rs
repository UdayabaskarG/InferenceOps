use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuDevice {
    pub id: String,
    pub server_id: String,
    pub index: u32,
    pub name: String,
    pub uuid: String,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub utilization_pct: f32,
    pub temperature_c: f32,
    pub power_watts: f32,
    pub power_limit_watts: f32,
    pub sm_clock_mhz: u32,
    pub consumer_user_id: Option<Uuid>,
    pub consumer_app: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceServer {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub engine: InferenceEngine,
    pub status: ServerStatus,
    pub model: String,
    pub tokens_per_sec: f64,
    pub ttft_ms: f64,
    pub latency_p50_ms: f64,
    pub latency_p99_ms: f64,
    pub throughput_req_per_sec: f64,
    pub active_requests: u32,
    pub queue_depth: u32,
    pub max_concurrency: u32,
    pub gpu_ids: Vec<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InferenceEngine {
    Sglang,
    Vllm,
    Ollama,
}

impl InferenceEngine {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sglang => "sglang",
            Self::Vllm => "vllm",
            Self::Ollama => "ollama",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerStatus {
    Healthy,
    Degraded,
    Overloaded,
    Idle,
    Offline,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccount {
    pub id: Uuid,
    pub display_name: String,
    pub email: String,
    pub app_name: String,
    pub token_quota: i64,
    pub tokens_used: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEvent {
    pub id: Uuid,
    pub user_id: Uuid,
    pub server_id: String,
    pub model: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub latency_ms: f64,
    pub ttft_ms: f64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: Uuid,
    pub kind: AlertKind,
    pub severity: AlertSeverity,
    pub title: String,
    pub message: String,
    pub target_id: String,
    pub acknowledged: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    IdleGpu,
    OverloadedServer,
    QuotaNearLimit,
    QuotaExceeded,
    HighTemperature,
    HighMemory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterServer {
    pub id: String,
    pub name: String,
    pub region: String,
    pub host: String,
    pub gpu_count: u32,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub servers: Vec<ClusterServer>,
    pub gpus: Vec<GpuDevice>,
    pub inference: Vec<InferenceServer>,
    pub users: Vec<UserAccount>,
    pub alerts: Vec<Alert>,
    pub totals: ClusterTotals,
    pub collected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterTotals {
    pub gpu_count: u32,
    pub gpu_util_avg: f32,
    pub tokens_per_sec: f64,
    pub active_requests: u32,
    pub idle_gpus: u32,
    pub overloaded_servers: u32,
    pub users_near_quota: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaUpdate {
    pub token_quota: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    pub user_id: Uuid,
    pub display_name: String,
    pub app_name: String,
    pub token_quota: i64,
    pub tokens_used: i64,
    pub remaining: i64,
    pub utilization_pct: f64,
    pub events_24h: u32,
    pub avg_latency_ms: f64,
}
