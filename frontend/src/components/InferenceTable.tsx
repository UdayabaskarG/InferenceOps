import type { InferenceServer } from "../types";

export function InferenceTable({ servers }: { servers: InferenceServer[] }) {
  return (
    <table className="inf-table">
      <thead>
        <tr>
          <th>Server</th>
          <th>Engine</th>
          <th>Status</th>
          <th>Tok/s</th>
          <th>TTFT</th>
          <th>p50 / p99</th>
          <th>Req/s</th>
          <th>Queue</th>
        </tr>
      </thead>
      <tbody>
        {servers.map((s) => (
          <tr key={s.id}>
            <td>
              <strong>{s.name}</strong>
              <div style={{ fontSize: "0.78rem", color: "var(--ink-soft)" }}>
                {s.model}
              </div>
            </td>
            <td>{s.engine}</td>
            <td>
              <span className={`badge ${s.status}`}>{s.status}</span>
            </td>
            <td>{s.tokens_per_sec.toFixed(0)}</td>
            <td>{s.ttft_ms.toFixed(0)} ms</td>
            <td>
              {s.latency_p50_ms.toFixed(0)} / {s.latency_p99_ms.toFixed(0)} ms
            </td>
            <td>{s.throughput_req_per_sec.toFixed(1)}</td>
            <td>
              {s.active_requests}/{s.max_concurrency}
              {s.queue_depth > 0 ? ` · q${s.queue_depth}` : ""}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
