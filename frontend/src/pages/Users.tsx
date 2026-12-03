import { useEffect, useState } from "react";
import { fetchUsageSummaries, updateQuota } from "../api/client";
import type { UsageSummary } from "../types";

function fmt(n: number) {
  return n.toLocaleString();
}

export function Users() {
  const [rows, setRows] = useState<UsageSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  const load = () =>
    fetchUsageSummaries()
      .then(setRows)
      .catch((e: Error) => setError(e.message));

  useEffect(() => {
    void load();
  }, []);

  return (
    <section className="section">
      <div className="section-head">
        <div>
          <h2>Users & token quotas</h2>
          <p>
            UUID-based identity with per-app consumption analytics and editable
            quotas.
          </p>
        </div>
      </div>
      {error ? <div className="error-banner">{error}</div> : null}
      <table className="user-table">
        <thead>
          <tr>
            <th>User</th>
            <th>App</th>
            <th>UUID</th>
            <th>Usage</th>
            <th>Quota</th>
            <th>24h events</th>
            <th>Avg latency</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {rows.map((u) => {
            const pct = u.utilization_pct;
            const hot = pct >= 100;
            const warn = pct >= 85 && !hot;
            return (
              <tr key={u.user_id}>
                <td>
                  <strong>{u.display_name}</strong>
                </td>
                <td>{u.app_name}</td>
                <td>
                  <code style={{ fontSize: "0.75rem" }}>{u.user_id}</code>
                </td>
                <td>
                  <div style={{ display: "grid", gap: 6 }}>
                    <span>
                      {fmt(u.tokens_used)} / {fmt(u.token_quota)}
                    </span>
                    <div className={`quota-bar ${hot ? "hot" : warn ? "warn" : ""}`}>
                      <span style={{ width: `${Math.min(100, pct)}%` }} />
                    </div>
                  </div>
                </td>
                <td>{pct.toFixed(0)}%</td>
                <td>{u.events_24h}</td>
                <td>{u.avg_latency_ms.toFixed(0)} ms</td>
                <td>
                  <button
                    type="button"
                    className="btn"
                    style={{
                      padding: "6px 12px",
                      border: "1px solid var(--line)",
                      borderRadius: 999,
                      background: "transparent",
                      fontSize: "0.78rem",
                      fontWeight: 600,
                    }}
                    disabled={busy === u.user_id}
                    onClick={async () => {
                      const raw = window.prompt(
                        "New token quota",
                        String(u.token_quota),
                      );
                      if (!raw) return;
                      const next = Number(raw.replace(/,/g, ""));
                      if (!Number.isFinite(next) || next <= 0) return;
                      setBusy(u.user_id);
                      try {
                        await updateQuota(u.user_id, Math.floor(next));
                        await load();
                      } finally {
                        setBusy(null);
                      }
                    }}
                  >
                    Edit quota
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </section>
  );
}
