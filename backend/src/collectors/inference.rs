use crate::models::{InferenceEngine, InferenceServer, ServerStatus};
use chrono::Utc;
use rand::Rng;

/// Pluggable monitors for SGLang, vLLM, and Ollama.
/// Demo mode generates live-looking tokens/sec, TTFT, latency, throughput.
#[derive(Clone)]
pub struct InferenceCollector {
    pub demo: bool,
    servers: Vec<InferenceServer>,
}

impl InferenceCollector {
    pub fn new_demo() -> Self {
        let now = Utc::now();
        let servers = vec![
            InferenceServer {
                id: "inf-sglang-east".into(),
                name: "SGLang · Llama-70B".into(),
                host: "10.0.1.10".into(),
                port: 30000,
                engine: InferenceEngine::Sglang,
                status: ServerStatus::Healthy,
                model: "meta-llama/Llama-3.1-70B-Instruct".into(),
                tokens_per_sec: 1842.0,
                ttft_ms: 48.0,
                latency_p50_ms: 210.0,
                latency_p99_ms: 890.0,
                throughput_req_per_sec: 42.5,
                active_requests: 28,
                queue_depth: 3,
                max_concurrency: 64,
                gpu_ids: vec![
                    "srv-us-east-1-gpu-0".into(),
                    "srv-us-east-1-gpu-1".into(),
                ],
                updated_at: now,
            },
            InferenceServer {
                id: "inf-vllm-west".into(),
                name: "vLLM · Mixtral-8x7B".into(),
                host: "10.0.2.20".into(),
                port: 8000,
                engine: InferenceEngine::Vllm,
                status: ServerStatus::Overloaded,
                model: "mistralai/Mixtral-8x7B-Instruct-v0.1".into(),
                tokens_per_sec: 960.0,
                ttft_ms: 180.0,
                latency_p50_ms: 720.0,
                latency_p99_ms: 2400.0,
                throughput_req_per_sec: 18.2,
                active_requests: 48,
                queue_depth: 37,
                max_concurrency: 48,
                gpu_ids: vec![
                    "srv-us-west-2-gpu-0".into(),
                    "srv-us-west-2-gpu-1".into(),
                ],
                updated_at: now,
            },
            InferenceServer {
                id: "inf-ollama-eu".into(),
                name: "Ollama · Qwen2.5-32B".into(),
                host: "10.0.3.30".into(),
                port: 11434,
                engine: InferenceEngine::Ollama,
                status: ServerStatus::Idle,
                model: "qwen2.5:32b".into(),
                tokens_per_sec: 12.0,
                ttft_ms: 22.0,
                latency_p50_ms: 95.0,
                latency_p99_ms: 180.0,
                throughput_req_per_sec: 0.4,
                active_requests: 0,
                queue_depth: 0,
                max_concurrency: 8,
                gpu_ids: vec!["srv-eu-central-1-gpu-0".into()],
                updated_at: now,
            },
            InferenceServer {
                id: "inf-sglang-east-2".into(),
                name: "SGLang · DeepSeek-V3".into(),
                host: "10.0.1.11".into(),
                port: 30001,
                engine: InferenceEngine::Sglang,
                status: ServerStatus::Healthy,
                model: "deepseek-ai/DeepSeek-V3".into(),
                tokens_per_sec: 2210.0,
                ttft_ms: 62.0,
                latency_p50_ms: 260.0,
                latency_p99_ms: 980.0,
                throughput_req_per_sec: 31.0,
                active_requests: 19,
                queue_depth: 1,
                max_concurrency: 32,
                gpu_ids: vec![
                    "srv-us-east-1-gpu-2".into(),
                    "srv-us-east-1-gpu-3".into(),
                ],
                updated_at: now,
            },
        ];
        Self {
            demo: true,
            servers,
        }
    }

    pub fn servers(&self) -> Vec<InferenceServer> {
        self.servers.clone()
    }

    pub fn tick(&mut self) {
        let mut rng = rand::thread_rng();
        let now = Utc::now();
        for s in &mut self.servers {
            match s.engine {
                InferenceEngine::Sglang => {
                    s.tokens_per_sec =
                        (s.tokens_per_sec + rng.gen_range(-80.0..90.0)).clamp(400.0, 2800.0);
                    s.ttft_ms = (s.ttft_ms + rng.gen_range(-6.0..6.0)).clamp(28.0, 120.0);
                }
                InferenceEngine::Vllm => {
                    s.tokens_per_sec =
                        (s.tokens_per_sec + rng.gen_range(-40.0..50.0)).clamp(200.0, 1400.0);
                    s.ttft_ms = (s.ttft_ms + rng.gen_range(-12.0..18.0)).clamp(80.0, 320.0);
                }
                InferenceEngine::Ollama => {
                    if s.active_requests == 0 {
                        s.tokens_per_sec =
                            (s.tokens_per_sec + rng.gen_range(-2.0..3.0)).clamp(0.0, 40.0);
                    } else {
                        s.tokens_per_sec =
                            (s.tokens_per_sec + rng.gen_range(-15.0..20.0)).clamp(40.0, 180.0);
                    }
                    s.ttft_ms = (s.ttft_ms + rng.gen_range(-4.0..4.0)).clamp(15.0, 80.0);
                }
            }

            // Occasionally flip load on the overloaded / idle nodes for realism
            if s.id == "inf-vllm-west" {
                s.active_requests = rng.gen_range(40..s.max_concurrency + 4);
                s.queue_depth = rng.gen_range(20..55);
                s.latency_p50_ms =
                    (s.latency_p50_ms + rng.gen_range(-40.0..60.0)).clamp(500.0, 1200.0);
                s.latency_p99_ms =
                    (s.latency_p99_ms + rng.gen_range(-80.0..120.0)).clamp(1600.0, 3500.0);
                s.throughput_req_per_sec =
                    (s.throughput_req_per_sec + rng.gen_range(-1.5..1.5)).clamp(10.0, 25.0);
            } else if s.id == "inf-ollama-eu" {
                // mostly idle; rare request
                if rng.gen_bool(0.08) {
                    s.active_requests = 1;
                    s.queue_depth = 0;
                } else {
                    s.active_requests = 0;
                    s.queue_depth = 0;
                }
                s.latency_p50_ms =
                    (s.latency_p50_ms + rng.gen_range(-8.0..8.0)).clamp(60.0, 150.0);
                s.latency_p99_ms =
                    (s.latency_p99_ms + rng.gen_range(-15.0..15.0)).clamp(100.0, 280.0);
                s.throughput_req_per_sec = if s.active_requests > 0 { 1.2 } else { 0.2 };
            } else {
                s.active_requests = rng.gen_range(8..s.max_concurrency.saturating_sub(8).max(12));
                s.queue_depth = rng.gen_range(0..6);
                s.latency_p50_ms =
                    (s.latency_p50_ms + rng.gen_range(-20.0..25.0)).clamp(120.0, 400.0);
                s.latency_p99_ms =
                    (s.latency_p99_ms + rng.gen_range(-40.0..50.0)).clamp(400.0, 1400.0);
                s.throughput_req_per_sec =
                    (s.throughput_req_per_sec + rng.gen_range(-2.0..2.5)).clamp(15.0, 55.0);
            }

            s.status = derive_status(s);
            s.updated_at = now;
        }
    }
}

fn derive_status(s: &InferenceServer) -> ServerStatus {
    let load = s.active_requests as f64 / s.max_concurrency.max(1) as f64;
    if s.active_requests == 0 && s.queue_depth == 0 && s.tokens_per_sec < 30.0 {
        ServerStatus::Idle
    } else if s.queue_depth > 20 || load >= 0.95 || s.latency_p99_ms > 2000.0 {
        ServerStatus::Overloaded
    } else if load > 0.8 || s.latency_p99_ms > 1200.0 {
        ServerStatus::Degraded
    } else {
        ServerStatus::Healthy
    }
}
