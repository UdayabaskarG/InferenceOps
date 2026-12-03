import { useEffect, useRef, useState } from "react";
import { fetchMetrics, metricsWsUrl } from "../api/client";
import type { MetricsSnapshot } from "../types";

export function useMetrics() {
  const [data, setData] = useState<MetricsSnapshot | null>(null);
  const [connected, setConnected] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    let cancelled = false;
    let retryTimer: number | undefined;

    fetchMetrics()
      .then((snap) => {
        if (!cancelled) {
          setData(snap);
          setError(null);
        }
      })
      .catch((e: Error) => {
        if (!cancelled) setError(e.message);
      });

    const connect = () => {
      const ws = new WebSocket(metricsWsUrl());
      wsRef.current = ws;
      ws.onopen = () => {
        if (!cancelled) setConnected(true);
      };
      ws.onmessage = (ev) => {
        try {
          const snap = JSON.parse(ev.data as string) as MetricsSnapshot;
          if (!cancelled && snap.gpus) {
            setData(snap);
            setError(null);
          }
        } catch {
          /* ignore malformed */
        }
      };
      ws.onclose = () => {
        if (cancelled) return;
        setConnected(false);
        retryTimer = window.setTimeout(connect, 3000);
      };
      ws.onerror = () => {
        ws.close();
      };
    };

    connect();

    return () => {
      cancelled = true;
      if (retryTimer) window.clearTimeout(retryTimer);
      wsRef.current?.close();
    };
  }, []);

  return { data, connected, error };
}
