import type { MetricsSnapshot } from "../types";
import { InferenceTable } from "../components/InferenceTable";

export function Inference({ data }: { data: MetricsSnapshot }) {
  return (
    <section className="section">
      <div className="section-head">
        <div>
          <h2>Inference servers</h2>
          <p>
            SGLang, vLLM, and Ollama monitors — tokens/sec, TTFT, latency, and
            throughput with idle/overload detection.
          </p>
        </div>
      </div>
      <InferenceTable servers={data.inference} />
    </section>
  );
}
