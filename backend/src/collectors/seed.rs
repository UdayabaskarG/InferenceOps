use crate::models::{ClusterServer, UsageEvent, UserAccount};
use chrono::{Duration, Utc};
use rand::Rng;
use uuid::Uuid;

pub fn demo_users() -> Vec<UserAccount> {
    let now = Utc::now();
    vec![
        UserAccount {
            id: Uuid::parse_str("a1b2c3d4-e5f6-7890-abcd-ef1234567890").unwrap(),
            display_name: "Maya Chen".into(),
            email: "maya@acme.ai".into(),
            app_name: "Acme Chat".into(),
            token_quota: 5_000_000,
            tokens_used: 4_320_000,
            created_at: now - Duration::days(40),
        },
        UserAccount {
            id: Uuid::parse_str("b2c3d4e5-f6a7-8901-bcde-f12345678901").unwrap(),
            display_name: "Jordan Hale".into(),
            email: "jordan@nova.dev".into(),
            app_name: "Nova RAG".into(),
            token_quota: 10_000_000,
            tokens_used: 2_450_000,
            created_at: now - Duration::days(28),
        },
        UserAccount {
            id: Uuid::parse_str("c3d4e5f6-a7b8-9012-cdef-123456789012").unwrap(),
            display_name: "Priya Nair".into(),
            email: "priya@helix.io".into(),
            app_name: "Helix Agents".into(),
            token_quota: 8_000_000,
            tokens_used: 7_610_000,
            created_at: now - Duration::days(55),
        },
        UserAccount {
            id: Uuid::parse_str("d4e5f6a7-b8c9-0123-defa-234567890123").unwrap(),
            display_name: "Alex Rivera".into(),
            email: "alex@orbit.ml".into(),
            app_name: "Orbit Docs".into(),
            token_quota: 3_000_000,
            tokens_used: 890_000,
            created_at: now - Duration::days(12),
        },
        UserAccount {
            id: Uuid::parse_str("e5f6a7b8-c9d0-1234-efab-345678901234").unwrap(),
            display_name: "Sam Okonkwo".into(),
            email: "sam@lumen.app".into(),
            app_name: "Lumen Support".into(),
            token_quota: 6_000_000,
            tokens_used: 3_200_000,
            created_at: now - Duration::days(33),
        },
    ]
}

pub fn demo_cluster_servers() -> Vec<ClusterServer> {
    vec![
        ClusterServer {
            id: "srv-us-east-1".into(),
            name: "us-east-1 · H100 cluster".into(),
            region: "us-east-1".into(),
            host: "gpu-east.inferenceops.local".into(),
            gpu_count: 4,
            online: true,
        },
        ClusterServer {
            id: "srv-us-west-2".into(),
            name: "us-west-2 · A100 cluster".into(),
            region: "us-west-2".into(),
            host: "gpu-west.inferenceops.local".into(),
            gpu_count: 2,
            online: true,
        },
        ClusterServer {
            id: "srv-eu-central-1".into(),
            name: "eu-central-1 · RTX lab".into(),
            region: "eu-central-1".into(),
            host: "gpu-eu.inferenceops.local".into(),
            gpu_count: 2,
            online: true,
        },
    ]
}

pub fn user_pairs(users: &[UserAccount]) -> Vec<(Uuid, String)> {
    users
        .iter()
        .map(|u| (u.id, u.app_name.clone()))
        .collect()
}

pub fn seed_usage_events(users: &[UserAccount]) -> Vec<UsageEvent> {
    let mut rng = rand::thread_rng();
    let servers = [
        ("inf-sglang-east", "meta-llama/Llama-3.1-70B-Instruct"),
        ("inf-vllm-west", "mistralai/Mixtral-8x7B-Instruct-v0.1"),
        ("inf-sglang-east-2", "deepseek-ai/DeepSeek-V3"),
        ("inf-ollama-eu", "qwen2.5:32b"),
    ];
    let mut events = Vec::new();
    let now = Utc::now();
    for u in users {
        for i in 0..24 {
            let (sid, model) = servers[i % servers.len()];
            let prompt = rng.gen_range(120..2400i64);
            let completion = rng.gen_range(80..1800i64);
            events.push(UsageEvent {
                id: Uuid::new_v4(),
                user_id: u.id,
                server_id: sid.into(),
                model: model.into(),
                prompt_tokens: prompt,
                completion_tokens: completion,
                latency_ms: rng.gen_range(90.0..1800.0),
                ttft_ms: rng.gen_range(20.0..220.0),
                created_at: now - Duration::hours((i as i64) + 1),
            });
        }
    }
    events
}
