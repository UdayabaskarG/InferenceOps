import type { MetricsSnapshot } from "../types";
import { AlertList } from "../components/AlertList";

export function Alerts({
  data,
  onAck,
}: {
  data: MetricsSnapshot;
  onAck?: (id: string) => void;
}) {
  return (
    <section className="section">
      <div className="section-head">
        <div>
          <h2>Alerts</h2>
          <p>Idle GPUs, overloaded inference servers, temperature, and quotas.</p>
        </div>
      </div>
      <AlertList alerts={data.alerts} onAck={onAck} />
    </section>
  );
}
