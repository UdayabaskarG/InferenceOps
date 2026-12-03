use crate::models::{UsageEvent, UserAccount};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path).context("open sqlite")?;
        conn.execute_batch(
            "
            PRAGMA journal_mode=WAL;
            PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                display_name TEXT NOT NULL,
                email TEXT NOT NULL,
                app_name TEXT NOT NULL,
                token_quota INTEGER NOT NULL,
                tokens_used INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS usage_events (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL REFERENCES users(id),
                server_id TEXT NOT NULL,
                model TEXT NOT NULL,
                prompt_tokens INTEGER NOT NULL,
                completion_tokens INTEGER NOT NULL,
                latency_ms REAL NOT NULL,
                ttft_ms REAL NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_usage_user ON usage_events(user_id);
            CREATE INDEX IF NOT EXISTS idx_usage_created ON usage_events(created_at);
            ",
        )?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn seed_users_if_empty(&self, users: &[UserAccount]) -> Result<()> {
        let conn = self.conn.lock();
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
        if count > 0 {
            return Ok(());
        }
        for u in users {
            conn.execute(
                "INSERT INTO users (id, display_name, email, app_name, token_quota, tokens_used, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    u.id.to_string(),
                    u.display_name,
                    u.email,
                    u.app_name,
                    u.token_quota,
                    u.tokens_used,
                    u.created_at.to_rfc3339(),
                ],
            )?;
        }
        Ok(())
    }

    pub fn list_users(&self) -> Result<Vec<UserAccount>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, display_name, email, app_name, token_quota, tokens_used, created_at FROM users ORDER BY display_name",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(UserAccount {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                display_name: row.get(1)?,
                email: row.get(2)?,
                app_name: row.get(3)?,
                token_quota: row.get(4)?,
                tokens_used: row.get(5)?,
                created_at: parse_ts(&row.get::<_, String>(6)?),
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn get_user(&self, id: Uuid) -> Result<Option<UserAccount>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, display_name, email, app_name, token_quota, tokens_used, created_at FROM users WHERE id = ?1",
        )?;
        let mut rows = stmt.query(params![id.to_string()])?;
        if let Some(row) = rows.next()? {
            Ok(Some(UserAccount {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                display_name: row.get(1)?,
                email: row.get(2)?,
                app_name: row.get(3)?,
                token_quota: row.get(4)?,
                tokens_used: row.get(5)?,
                created_at: parse_ts(&row.get::<_, String>(6)?),
            }))
        } else {
            Ok(None)
        }
    }

    pub fn update_quota(&self, id: Uuid, quota: i64) -> Result<Option<UserAccount>> {
        let conn = self.conn.lock();
        let n = conn.execute(
            "UPDATE users SET token_quota = ?1 WHERE id = ?2",
            params![quota, id.to_string()],
        )?;
        drop(conn);
        if n == 0 {
            return Ok(None);
        }
        self.get_user(id)
    }

    pub fn record_usage(&self, event: &UsageEvent) -> Result<()> {
        let conn = self.conn.lock();
        let total = event.prompt_tokens + event.completion_tokens;
        conn.execute(
            "INSERT INTO usage_events (id, user_id, server_id, model, prompt_tokens, completion_tokens, latency_ms, ttft_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                event.id.to_string(),
                event.user_id.to_string(),
                event.server_id,
                event.model,
                event.prompt_tokens,
                event.completion_tokens,
                event.latency_ms,
                event.ttft_ms,
                event.created_at.to_rfc3339(),
            ],
        )?;
        conn.execute(
            "UPDATE users SET tokens_used = tokens_used + ?1 WHERE id = ?2",
            params![total, event.user_id.to_string()],
        )?;
        Ok(())
    }

    pub fn recent_events(&self, limit: i64) -> Result<Vec<UsageEvent>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, user_id, server_id, model, prompt_tokens, completion_tokens, latency_ms, ttft_ms, created_at
             FROM usage_events ORDER BY created_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(UsageEvent {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                user_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap_or_else(|_| Uuid::nil()),
                server_id: row.get(2)?,
                model: row.get(3)?,
                prompt_tokens: row.get(4)?,
                completion_tokens: row.get(5)?,
                latency_ms: row.get(6)?,
                ttft_ms: row.get(7)?,
                created_at: parse_ts(&row.get::<_, String>(8)?),
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn events_for_user(&self, user_id: Uuid, limit: i64) -> Result<Vec<UsageEvent>> {
        let conn = self.conn.lock();
        let mut stmt = conn.prepare(
            "SELECT id, user_id, server_id, model, prompt_tokens, completion_tokens, latency_ms, ttft_ms, created_at
             FROM usage_events WHERE user_id = ?1 ORDER BY created_at DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![user_id.to_string(), limit], |row| {
            Ok(UsageEvent {
                id: Uuid::parse_str(&row.get::<_, String>(0)?).unwrap_or_else(|_| Uuid::nil()),
                user_id: Uuid::parse_str(&row.get::<_, String>(1)?).unwrap_or_else(|_| Uuid::nil()),
                server_id: row.get(2)?,
                model: row.get(3)?,
                prompt_tokens: row.get(4)?,
                completion_tokens: row.get(5)?,
                latency_ms: row.get(6)?,
                ttft_ms: row.get(7)?,
                created_at: parse_ts(&row.get::<_, String>(8)?),
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn event_count_24h(&self, user_id: Uuid) -> Result<(u32, f64)> {
        let conn = self.conn.lock();
        let since = (Utc::now() - chrono::Duration::hours(24)).to_rfc3339();
        let (count, avg): (i64, Option<f64>) = conn.query_row(
            "SELECT COUNT(*), AVG(latency_ms) FROM usage_events WHERE user_id = ?1 AND created_at >= ?2",
            params![user_id.to_string(), since],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok((count as u32, avg.unwrap_or(0.0)))
    }

    pub fn set_tokens_used(&self, id: Uuid, used: i64) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE users SET tokens_used = ?1 WHERE id = ?2",
            params![used, id.to_string()],
        )?;
        Ok(())
    }

    pub fn insert_usage_event_only(&self, event: &UsageEvent) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO usage_events (id, user_id, server_id, model, prompt_tokens, completion_tokens, latency_ms, ttft_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                event.id.to_string(),
                event.user_id.to_string(),
                event.server_id,
                event.model,
                event.prompt_tokens,
                event.completion_tokens,
                event.latency_ms,
                event.ttft_ms,
                event.created_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }
}

fn parse_ts(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}
