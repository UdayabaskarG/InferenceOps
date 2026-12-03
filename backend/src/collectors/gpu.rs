use crate::models::GpuDevice;
use chrono::Utc;
use rand::Rng;
use uuid::Uuid;

/// NVML / nvidia-smi style GPU collector.
/// In demo mode synthesizes realistic H100/A100/RTX telemetry.
/// When `INFERENCEOPS_REAL_GPU=1`, attempts `nvidia-smi` query (falls back to mock).
#[derive(Clone)]
pub struct GpuCollector {
    pub demo: bool,
    devices: Vec<GpuDevice>,
}

impl GpuCollector {
    pub fn new_demo(users: &[(Uuid, &str)]) -> Self {
        let now = Utc::now();
        let templates = [
            ("srv-us-east-1", 0u32, "NVIDIA H100 80GB HBM3", "GPU-H100-EAST-0", 81559u64),
            ("srv-us-east-1", 1, "NVIDIA H100 80GB HBM3", "GPU-H100-EAST-1", 81559),
            ("srv-us-east-1", 2, "NVIDIA H100 80GB HBM3", "GPU-H100-EAST-2", 81559),
            ("srv-us-east-1", 3, "NVIDIA H100 80GB HBM3", "GPU-H100-EAST-3", 81559),
            ("srv-us-west-2", 0, "NVIDIA A100-SXM4-80GB", "GPU-A100-WEST-0", 81920),
            ("srv-us-west-2", 1, "NVIDIA A100-SXM4-80GB", "GPU-A100-WEST-1", 81920),
            ("srv-eu-central-1", 0, "NVIDIA GeForce RTX 4090", "GPU-RTX4090-EU-0", 24564),
            ("srv-eu-central-1", 1, "NVIDIA GeForce RTX 4090", "GPU-RTX4090-EU-1", 24564),
        ];

        let mut devices = Vec::new();
        for (i, (server, idx, name, uuid, mem)) in templates.iter().enumerate() {
            let (user, app) = if i == 6 {
                (None, None) // intentionally idle
            } else if i < users.len() {
                (Some(users[i % users.len()].0), Some(users[i % users.len()].1.to_string()))
            } else {
                (Some(users[0].0), Some(users[0].1.to_string()))
            };

            let util = if user.is_none() {
                1.5
            } else {
                match i % 4 {
                    0 => 92.0,
                    1 => 78.0,
                    2 => 64.0,
                    _ => 45.0,
                }
            };

            devices.push(GpuDevice {
                id: format!("{server}-gpu-{idx}"),
                server_id: server.to_string(),
                index: *idx,
                name: name.to_string(),
                uuid: uuid.to_string(),
                memory_total_mb: *mem,
                memory_used_mb: ((*mem as f32) * (util / 100.0) * 0.85) as u64,
                utilization_pct: util,
                temperature_c: 35.0 + util * 0.45,
                power_watts: 80.0 + util * 5.5,
                power_limit_watts: if name.contains("H100") {
                    700.0
                } else if name.contains("A100") {
                    400.0
                } else {
                    450.0
                },
                sm_clock_mhz: if name.contains("H100") { 1785 } else { 1410 },
                consumer_user_id: user,
                consumer_app: app,
                updated_at: now,
            });
        }

        Self {
            demo: true,
            devices,
        }
    }

    pub fn from_nvidia_smi_or_demo(users: &[(Uuid, &str)]) -> Self {
        if std::env::var("INFERENCEOPS_REAL_GPU").ok().as_deref() == Some("1") {
            if let Some(devices) = try_nvidia_smi() {
                return Self {
                    demo: false,
                    devices,
                };
            }
        }
        Self::new_demo(users)
    }

    pub fn devices(&self) -> Vec<GpuDevice> {
        self.devices.clone()
    }

    pub fn tick(&mut self) {
        if !self.demo {
            if let Some(devices) = try_nvidia_smi() {
                self.devices = devices;
            }
            return;
        }

        let mut rng = rand::thread_rng();
        let now = Utc::now();
        for d in &mut self.devices {
            let idle = d.consumer_user_id.is_none();
            let drift: f32 = if idle {
                rng.gen_range(-0.4..0.5)
            } else {
                rng.gen_range(-3.5..3.5)
            };
            d.utilization_pct = (d.utilization_pct + drift).clamp(if idle { 0.2 } else { 12.0 }, 99.0);
            d.memory_used_mb =
                ((d.memory_total_mb as f32) * (d.utilization_pct / 100.0) * 0.85) as u64;
            d.temperature_c = (35.0 + d.utilization_pct * 0.45 + rng.gen_range(-1.0..1.0))
                .clamp(30.0, 92.0);
            d.power_watts = (80.0 + d.utilization_pct * 5.5 + rng.gen_range(-8.0..8.0))
                .clamp(40.0, d.power_limit_watts);
            d.updated_at = now;
        }
    }
}

fn try_nvidia_smi() -> Option<Vec<GpuDevice>> {
    let output = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=index,name,uuid,memory.total,memory.used,utilization.gpu,temperature.gpu,power.draw,power.limit,clocks.sm",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let now = Utc::now();
    let mut devices = Vec::new();
    for line in text.lines() {
        let parts: Vec<_> = line.split(',').map(|s| s.trim()).collect();
        if parts.len() < 10 {
            continue;
        }
        let index: u32 = parts[0].parse().unwrap_or(0);
        devices.push(GpuDevice {
            id: format!("local-gpu-{index}"),
            server_id: "local".into(),
            index,
            name: parts[1].to_string(),
            uuid: parts[2].to_string(),
            memory_total_mb: parts[3].parse().unwrap_or(0),
            memory_used_mb: parts[4].parse().unwrap_or(0),
            utilization_pct: parts[5].parse().unwrap_or(0.0),
            temperature_c: parts[6].parse().unwrap_or(0.0),
            power_watts: parts[7].parse().unwrap_or(0.0),
            power_limit_watts: parts[8].parse().unwrap_or(0.0),
            sm_clock_mhz: parts[9].parse().unwrap_or(0),
            consumer_user_id: None,
            consumer_app: None,
            updated_at: now,
        });
    }
    if devices.is_empty() {
        None
    } else {
        Some(devices)
    }
}
