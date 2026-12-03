import type { MetricsSnapshot } from "../types";
import { GpuCard } from "../components/GpuCard";

export function Gpus({ data }: { data: MetricsSnapshot }) {
  const byServer = data.servers.map((s) => ({
    server: s,
    gpus: data.gpus.filter((g) => g.server_id === s.id),
  }));

  return (
    <>
      <section className="section">
        <div className="section-head">
          <div>
            <h2>Multi-server GPU dashboard</h2>
            <p>
              NVML-style telemetry across H100, A100, and RTX nodes — mockable
              when no GPU is present.
            </p>
          </div>
        </div>
      </section>
      {byServer.map(({ server, gpus }) => (
        <section className="section" key={server.id}>
          <div className="section-head">
            <div>
              <h2>{server.name}</h2>
              <p>
                {server.host} · {gpus.length} devices
              </p>
            </div>
          </div>
          <div className="grid-gpus">
            {gpus.map((g) => (
              <GpuCard key={g.id} gpu={g} />
            ))}
          </div>
        </section>
      ))}
    </>
  );
}
