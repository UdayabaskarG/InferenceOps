import type { MetricsSnapshot, UsageSummary, UserAccount, Alert } from "../types";

const API = import.meta.env.VITE_API_BASE ?? "";

async function getJson<T>(path: string): Promise<T> {
  const res = await fetch(`${API}${path}`);
  if (!res.ok) throw new Error(`${path} → ${res.status}`);
  return res.json() as Promise<T>;
}

export function fetchMetrics() {
  return getJson<MetricsSnapshot>("/api/metrics");
}

export function fetchUsageSummaries() {
  return getJson<UsageSummary[]>("/api/usage/summaries");
}

export async function updateQuota(userId: string, token_quota: number) {
  const res = await fetch(`${API}/api/users/${userId}/quota`, {
    method: "PATCH",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ token_quota }),
  });
  if (!res.ok) throw new Error(`quota update failed: ${res.status}`);
  return res.json() as Promise<UserAccount>;
}

export async function ackAlert(id: string) {
  const res = await fetch(`${API}/api/alerts/${id}/ack`, { method: "POST" });
  if (!res.ok) throw new Error(`ack failed: ${res.status}`);
  return res.json() as Promise<Alert>;
}

export function metricsWsUrl() {
  const proto = window.location.protocol === "https:" ? "wss" : "ws";
  const host = import.meta.env.VITE_WS_HOST ?? window.location.host;
  return `${proto}://${host}/ws/metrics`;
}
