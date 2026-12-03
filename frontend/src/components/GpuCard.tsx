import type { GpuDevice } from "../types";

function fmtMb(mb: number) {
  if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`;
  return `${mb} MB`;
}

export function GpuCard({ gpu }: { gpu: GpuDevice }) {
  const idle = gpu.utilization_pct < 5;
  return (
    <article className={`gpu-panel ${idle ? "idle" : ""}`}>
      <div className="name">{gpu.name}</div>
      <div className="meta">
        {gpu.server_id} · GPU {gpu.index} · {gpu.uuid}
      </div>
      <div className="meter" aria-label="utilization">
        <span style={{ width: `${Math.min(100, gpu.utilization_pct)}%` }} />
      </div>
      <div className="gpu-stats">
        <div>
          <strong>{gpu.utilization_pct.toFixed(1)}%</strong>
          util
        </div>
        <div>
          <strong>
            {fmtMb(gpu.memory_used_mb)} / {fmtMb(gpu.memory_total_mb)}
          </strong>
          memory
        </div>
        <div>
          <strong>{gpu.temperature_c.toFixed(0)}°C</strong>
          temp
        </div>
        <div>
          <strong>
            {gpu.power_watts.toFixed(0)} / {gpu.power_limit_watts.toFixed(0)} W
          </strong>
          power
        </div>
      </div>
      <div className="consumer">
        {gpu.consumer_app ? (
          <>
            Consumed by <b>{gpu.consumer_app}</b>
            {gpu.consumer_user_id ? (
              <>
                {" "}
                · user <code>{gpu.consumer_user_id.slice(0, 8)}</code>
              </>
            ) : null}
          </>
        ) : (
          <b>No active consumer — idle</b>
        )}
      </div>
    </article>
  );
}
