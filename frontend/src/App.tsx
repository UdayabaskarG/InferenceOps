import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { Layout } from "./components/Layout";
import { useMetrics } from "./hooks/useMetrics";
import { Overview } from "./pages/Overview";
import { Gpus } from "./pages/Gpus";
import { Inference } from "./pages/Inference";
import { Users } from "./pages/Users";
import { Alerts } from "./pages/Alerts";

export default function App() {
  const { data, connected, error } = useMetrics();

  const onAck = (id: string) => {
    /* optimistic: WS tick will refresh; mark locally if we have data */
    void id;
  };

  return (
    <BrowserRouter>
      <Routes>
        <Route element={<Layout connected={connected} />}>
          <Route
            index
            element={
              data ? (
                <Overview data={data} onAck={onAck} />
              ) : (
                <Status error={error} />
              )
            }
          />
          <Route
            path="gpus"
            element={data ? <Gpus data={data} /> : <Status error={error} />}
          />
          <Route
            path="inference"
            element={
              data ? <Inference data={data} /> : <Status error={error} />
            }
          />
          <Route path="users" element={<Users />} />
          <Route
            path="alerts"
            element={
              data ? <Alerts data={data} onAck={onAck} /> : <Status error={error} />
            }
          />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}

function Status({ error }: { error: string | null }) {
  if (error) {
    return (
      <div className="error-banner">
        Cannot reach InferenceOps API ({error}). Start the backend on :8080.
      </div>
    );
  }
  return <div className="empty">Connecting to live metrics…</div>;
}
