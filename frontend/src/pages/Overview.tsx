import { Link } from "react-router-dom";
import type { MetricsSnapshot } from "../types";
import { TotalsBar } from "../components/TotalsBar";
import { GpuCard } from "../components/GpuCard";
import { InferenceTable } from "../components/InferenceTable";
import { AlertList } from "../components/AlertList";

export function Overview({
  data,
  onAck,
}: {
  data: MetricsSnapshot;
  onAck?: (id: string) => void;
}) {
  const topGpus = data.gpus.slice(0, 4);
  const openAlerts = data.alerts.filter((a) => !a.acknowledged).slice(0, 4);

  return (
    <>
      <section className="hero">
        <p className="hero-brand">InferenceOps</p>
        <h1>See every GPU and inference hop across your fleet.</h1>
        <p>
          Live telemetry for self-hosted LLMs — NVIDIA GPUs, SGLang, vLLM, and
          Ollama — with per-user quotas and idle/overload alerts.
        </p>
        <div className="cta-row">
          <Link className="btn btn-primary" to="/gpus">
            Open GPU dashboard
          </Link>
          <Link className="btn btn-ghost" to="/alerts">
            Review alerts
          </Link>
        </div>
      </section>

      <TotalsBar totals={data.totals} />

      <section className="section">
        <div className="section-head">
          <div>
            <h2>Cluster servers</h2>
            <p>Multi-region GPU hosts feeding the inference layer.</p>
          </div>
        </div>
        <div className="servers-row">
          {data.servers.map((s) => (
            <div className="server-chip" key={s.id}>
              <div className="region">{s.region}</div>
              <h3>{s.name}</h3>
              <p>
                {s.host} · {s.gpu_count} GPUs · {s.online ? "online" : "offline"}
              </p>
            </div>
          ))}
        </div>
      </section>

      <section className="section">
        <div className="section-head">
          <div>
            <h2>GPU spotlight</h2>
            <p>Utilization, memory, and which app is consuming silicon.</p>
          </div>
          <Link to="/gpus">View all</Link>
        </div>
        <div className="grid-gpus">
          {topGpus.map((g) => (
            <GpuCard key={g.id} gpu={g} />
          ))}
        </div>
      </section>

      <section className="section">
        <div className="section-head">
          <div>
            <h2>Inference engines</h2>
            <p>Tokens/sec, TTFT, latency, and queue pressure.</p>
          </div>
          <Link to="/inference">Details</Link>
        </div>
        <InferenceTable servers={data.inference} />
      </section>

      <section className="section">
        <div className="section-head">
          <div>
            <h2>Active alerts</h2>
            <p>Idle GPUs, overloaded servers, and quota risk.</p>
          </div>
          <Link to="/alerts">All alerts</Link>
        </div>
        <AlertList alerts={openAlerts} onAck={onAck} />
      </section>
    </>
  );
}
