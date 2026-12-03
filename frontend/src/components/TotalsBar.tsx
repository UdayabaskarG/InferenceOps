import type { ClusterTotals } from "../types";

export function TotalsBar({ totals }: { totals: ClusterTotals }) {
  const items = [
    { label: "GPUs", value: totals.gpu_count.toString() },
    { label: "Avg util", value: `${totals.gpu_util_avg.toFixed(0)}%` },
    { label: "Tok/s", value: Math.round(totals.tokens_per_sec).toLocaleString() },
    { label: "Active req", value: totals.active_requests.toString() },
    { label: "Idle GPUs", value: totals.idle_gpus.toString() },
    { label: "Overloaded", value: totals.overloaded_servers.toString() },
  ];
  return (
    <div className="totals">
      {items.map((it) => (
        <div className="stat" key={it.label}>
          <div className="label">{it.label}</div>
          <div className="value">{it.value}</div>
        </div>
      ))}
    </div>
  );
}
