use crate::models::{
    Alert, AlertKind, AlertSeverity, GpuDevice, InferenceServer, ServerStatus, UserAccount,
};
use chrono::Utc;
use uuid::Uuid;

pub fn evaluate(
    gpus: &[GpuDevice],
    inference: &[InferenceServer],
    users: &[UserAccount],
    previous: &[Alert],
) -> Vec<Alert> {
    let mut next = Vec::new();
    let now = Utc::now();

    for g in gpus {
        if g.utilization_pct < 5.0 {
            next.push(Alert {
                id: stable_id("idle_gpu", &g.id),
                kind: AlertKind::IdleGpu,
                severity: AlertSeverity::Info,
                title: "Idle GPU".into(),
                message: format!(
                    "{} on {} is at {:.1}% util — consider reclaiming for other workloads.",
                    g.name, g.server_id, g.utilization_pct
                ),
                target_id: g.id.clone(),
                acknowledged: was_acked(previous, AlertKind::IdleGpu, &g.id),
                created_at: keep_created(previous, AlertKind::IdleGpu, &g.id, now),
            });
        }
        if g.temperature_c >= 85.0 {
            next.push(Alert {
                id: stable_id("hot_gpu", &g.id),
                kind: AlertKind::HighTemperature,
                severity: AlertSeverity::Warning,
                title: "High GPU temperature".into(),
                message: format!("{} is {:.0}°C", g.name, g.temperature_c),
                target_id: g.id.clone(),
                acknowledged: was_acked(previous, AlertKind::HighTemperature, &g.id),
                created_at: keep_created(previous, AlertKind::HighTemperature, &g.id, now),
            });
        }
        let mem_pct = if g.memory_total_mb == 0 {
            0.0
        } else {
            g.memory_used_mb as f32 / g.memory_total_mb as f32
        };
        if mem_pct >= 0.92 {
            next.push(Alert {
                id: stable_id("mem_gpu", &g.id),
                kind: AlertKind::HighMemory,
                severity: AlertSeverity::Warning,
                title: "GPU memory pressure".into(),
                message: format!(
                    "{} memory at {:.0}% ({}/{} MB)",
                    g.name, mem_pct * 100.0, g.memory_used_mb, g.memory_total_mb
                ),
                target_id: g.id.clone(),
                acknowledged: was_acked(previous, AlertKind::HighMemory, &g.id),
                created_at: keep_created(previous, AlertKind::HighMemory, &g.id, now),
            });
        }
    }

    for s in inference {
        if matches!(s.status, ServerStatus::Overloaded) {
            next.push(Alert {
                id: stable_id("overload", &s.id),
                kind: AlertKind::OverloadedServer,
                severity: AlertSeverity::Critical,
                title: "Overloaded inference server".into(),
                message: format!(
                    "{} ({}) — queue {}, p99 {:.0}ms, {:.0} tok/s",
                    s.name,
                    s.engine.as_str(),
                    s.queue_depth,
                    s.latency_p99_ms,
                    s.tokens_per_sec
                ),
                target_id: s.id.clone(),
                acknowledged: was_acked(previous, AlertKind::OverloadedServer, &s.id),
                created_at: keep_created(previous, AlertKind::OverloadedServer, &s.id, now),
            });
        }
    }

    for u in users {
        if u.token_quota <= 0 {
            continue;
        }
        let pct = u.tokens_used as f64 / u.token_quota as f64;
        if pct >= 1.0 {
            next.push(Alert {
                id: stable_id("quota_ex", &u.id.to_string()),
                kind: AlertKind::QuotaExceeded,
                severity: AlertSeverity::Critical,
                title: "Token quota exceeded".into(),
                message: format!(
                    "{} ({}) used {} / {} tokens",
                    u.display_name, u.app_name, u.tokens_used, u.token_quota
                ),
                target_id: u.id.to_string(),
                acknowledged: was_acked(previous, AlertKind::QuotaExceeded, &u.id.to_string()),
                created_at: keep_created(previous, AlertKind::QuotaExceeded, &u.id.to_string(), now),
            });
        } else if pct >= 0.85 {
            next.push(Alert {
                id: stable_id("quota_near", &u.id.to_string()),
                kind: AlertKind::QuotaNearLimit,
                severity: AlertSeverity::Warning,
                title: "Token quota nearly exhausted".into(),
                message: format!(
                    "{} ({}) at {:.0}% of quota",
                    u.display_name,
                    u.app_name,
                    pct * 100.0
                ),
                target_id: u.id.to_string(),
                acknowledged: was_acked(previous, AlertKind::QuotaNearLimit, &u.id.to_string()),
                created_at: keep_created(previous, AlertKind::QuotaNearLimit, &u.id.to_string(), now),
            });
        }
    }

    next
}

fn stable_id(kind: &str, target: &str) -> Uuid {
    // Deterministic-ish UUID from kind+target for stable alert identity across ticks
    let bytes = md5_like(kind, target);
    Uuid::from_bytes(bytes)
}

fn md5_like(kind: &str, target: &str) -> [u8; 16] {
    // Simple FNV-inspired mix — good enough for demo alert IDs
    let mut h: u128 = 0xcbf29ce484222325;
    for b in kind.bytes().chain([b'|']).chain(target.bytes()) {
        h ^= b as u128;
        h = h.wrapping_mul(0x100000001b3);
    }
    h.to_be_bytes()
}

fn was_acked(previous: &[Alert], kind: AlertKind, target: &str) -> bool {
    previous
        .iter()
        .find(|a| a.kind == kind && a.target_id == target)
        .map(|a| a.acknowledged)
        .unwrap_or(false)
}

fn keep_created(
    previous: &[Alert],
    kind: AlertKind,
    target: &str,
    now: chrono::DateTime<Utc>,
) -> chrono::DateTime<Utc> {
    previous
        .iter()
        .find(|a| a.kind == kind && a.target_id == target)
        .map(|a| a.created_at)
        .unwrap_or(now)
}
