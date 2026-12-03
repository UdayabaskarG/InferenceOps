import type { Alert } from "../types";
import { ackAlert } from "../api/client";

export function AlertList({
  alerts,
  onAck,
}: {
  alerts: Alert[];
  onAck?: (id: string) => void;
}) {
  if (!alerts.length) {
    return <div className="empty">No active alerts — cluster looks calm.</div>;
  }

  return (
    <div className="alerts">
      {alerts.map((a) => (
        <div className={`alert ${a.severity}`} key={a.id}>
          <span className={`badge ${a.severity === "critical" ? "overloaded" : a.severity === "warning" ? "degraded" : "healthy"}`}>
            {a.severity}
          </span>
          <div>
            <h3>{a.title}</h3>
            <p>{a.message}</p>
          </div>
          {!a.acknowledged ? (
            <button
              type="button"
              onClick={async () => {
                await ackAlert(a.id);
                onAck?.(a.id);
              }}
            >
              Ack
            </button>
          ) : (
            <span className="badge healthy">acked</span>
          )}
        </div>
      ))}
    </div>
  );
}
