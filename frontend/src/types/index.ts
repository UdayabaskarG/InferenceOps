export type InferenceEngine = "sglang" | "vllm" | "ollama";
export type ServerStatus = "healthy" | "degraded" | "overloaded" | "idle" | "offline";
export type AlertKind =
  | "idle_gpu"
  | "overloaded_server"
  | "quota_near_limit"
  | "quota_exceeded"
  | "high_temperature"
  | "high_memory";
export type AlertSeverity = "info" | "warning" | "critical";

export interface GpuDevice {
  id: string;
  server_id: string;
  index: number;
  name: string;
  uuid: string;
  memory_total_mb: number;
  memory_used_mb: number;
  utilization_pct: number;
  temperature_c: number;
  power_watts: number;
  power_limit_watts: number;
  sm_clock_mhz: number;
  consumer_user_id: string | null;
  consumer_app: string | null;
  updated_at: string;
}

export interface InferenceServer {
  id: string;
  name: string;
  host: string;
  port: number;
  engine: InferenceEngine;
  status: ServerStatus;
  model: string;
  tokens_per_sec: number;
  ttft_ms: number;
  latency_p50_ms: number;
  latency_p99_ms: number;
  throughput_req_per_sec: number;
  active_requests: number;
  queue_depth: number;
  max_concurrency: number;
  gpu_ids: string[];
  updated_at: string;
}

export interface UserAccount {
  id: string;
  display_name: string;
  email: string;
  app_name: string;
  token_quota: number;
  tokens_used: number;
  created_at: string;
}

export interface Alert {
  id: string;
  kind: AlertKind;
  severity: AlertSeverity;
  title: string;
  message: string;
  target_id: string;
  acknowledged: boolean;
  created_at: string;
}

export interface ClusterServer {
  id: string;
  name: string;
  region: string;
  host: string;
  gpu_count: number;
  online: boolean;
}

export interface ClusterTotals {
  gpu_count: number;
  gpu_util_avg: number;
  tokens_per_sec: number;
  active_requests: number;
  idle_gpus: number;
  overloaded_servers: number;
  users_near_quota: number;
}

export interface MetricsSnapshot {
  servers: ClusterServer[];
  gpus: GpuDevice[];
  inference: InferenceServer[];
  users: UserAccount[];
  alerts: Alert[];
  totals: ClusterTotals;
  collected_at: string;
}

export interface UsageSummary {
  user_id: string;
  display_name: string;
  app_name: string;
  token_quota: number;
  tokens_used: number;
  remaining: number;
  utilization_pct: number;
  events_24h: number;
  avg_latency_ms: number;
}
