use crate::alerts;
use crate::collectors::gpu::GpuCollector;
use crate::collectors::inference::InferenceCollector;
use crate::collectors::seed::{demo_cluster_servers, demo_users, seed_usage_events, user_pairs};
use crate::collectors::{build_snapshot, Collector};
use crate::db::Database;
use crate::models::{Alert, ClusterServer, MetricsSnapshot};
use parking_lot::RwLock;
use std::sync::Arc;
use uuid::Uuid;

pub struct AppState {
    pub db: Database,
    pub inner: RwLock<LiveState>,
}

pub struct LiveState {
    pub gpu: GpuCollector,
    pub inference: InferenceCollector,
    pub servers: Vec<ClusterServer>,
    pub alerts: Vec<Alert>,
    pub demo: bool,
}

impl Collector for LiveState {
    fn name(&self) -> &str {
        if self.demo {
            "demo"
        } else {
            "live"
        }
    }

    fn collect_gpus(&self) -> Vec<crate::models::GpuDevice> {
        self.gpu.devices()
    }

    fn collect_inference(&self) -> Vec<crate::models::InferenceServer> {
        self.inference.servers()
    }

    fn collect_servers(&self) -> Vec<ClusterServer> {
        self.servers.clone()
    }

    fn tick(&mut self) {
        self.gpu.tick();
        self.inference.tick();
    }
}

impl AppState {
    pub fn bootstrap(db: Database, demo: bool) -> anyhow::Result<Arc<Self>> {
        let users = demo_users();
        db.seed_users_if_empty(&users)?;

        let existing = db.recent_events(1)?;
        if existing.is_empty() {
            for e in seed_usage_events(&users) {
                db.insert_usage_event_only(&e)?;
            }
        }

        let pairs_owned = user_pairs(&users);
        let pairs: Vec<(Uuid, &str)> = pairs_owned
            .iter()
            .map(|(id, app)| (*id, app.as_str()))
            .collect();

        let gpu = if demo {
            GpuCollector::new_demo(&pairs)
        } else {
            GpuCollector::from_nvidia_smi_or_demo(&pairs)
        };
        let inference = InferenceCollector::new_demo();
        let servers = demo_cluster_servers();

        let mut live = LiveState {
            gpu,
            inference,
            servers,
            alerts: vec![],
            demo,
        };
        let gpus = live.gpu.devices();
        let inf = live.inference.servers();
        let db_users = db.list_users()?;
        live.alerts = alerts::evaluate(&gpus, &inf, &db_users, &[]);

        Ok(Arc::new(Self {
            db,
            inner: RwLock::new(live),
        }))
    }

    pub fn tick(&self) -> anyhow::Result<MetricsSnapshot> {
        {
            let mut live = self.inner.write();
            live.tick();
        }
        let users = self.db.list_users()?;
        let mut live = self.inner.write();
        let gpus = live.gpu.devices();
        let inf = live.inference.servers();
        live.alerts = alerts::evaluate(&gpus, &inf, &users, &live.alerts);
        let alerts = live.alerts.clone();
        Ok(build_snapshot(&*live, users, alerts))
    }

    pub fn snapshot(&self) -> anyhow::Result<MetricsSnapshot> {
        let users = self.db.list_users()?;
        let live = self.inner.read();
        let alerts = live.alerts.clone();
        Ok(build_snapshot(&*live, users, alerts))
    }

    pub fn acknowledge_alert(&self, id: Uuid) -> Option<Alert> {
        let mut live = self.inner.write();
        if let Some(a) = live.alerts.iter_mut().find(|a| a.id == id) {
            a.acknowledged = true;
            return Some(a.clone());
        }
        None
    }
}
