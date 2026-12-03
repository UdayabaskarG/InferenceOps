# InferenceOps

Lightweight monitoring and management for **self-hosted LLM inference**.

Track NVIDIA GPUs (H100 / A100 / RTX), watch SGLang · vLLM · Ollama servers, attribute GPU consumers by UUID, enforce per-user token quotas, and surface idle / overload alerts — with a React dashboard that works out of the box in **demo mode** (no GPU required).

## Quick start (local)

### Backend (Rust)

```bash
cd backend
cargo run --release
# listens on http://0.0.0.0:8080
# SQLite at ./data/inferenceops.db
# demo collectors enabled by default
```

Optional env:

| Variable | Default | Meaning |
|---|---|---|
| `INFERENCEOPS_BIND` | `0.0.0.0:8080` | Listen address |
| `INFERENCEOPS_DB` | `data/inferenceops.db` | SQLite path |
| `INFERENCEOPS_DEMO` | `true` | Mock GPU/inference collectors |
| `INFERENCEOPS_REAL_GPU` | unset | Set `1` to prefer `nvidia-smi` |

### Frontend (React + Vite)

```bash
cd frontend
npm install
npm run dev
# http://127.0.0.1:5173  (proxies /api and /ws → :8080)
```

### Docker Compose (optional)

```bash
docker compose up --build
# UI :5173 → nginx → backend :8080
```

## Features

- **GPU monitoring** — NVML / `nvidia-smi`-style fields (util, memory, temp, power, clocks); demo fleet of H100 / A100 / RTX 4090 when no GPU is present
- **Inference monitors** — SGLang, vLLM, Ollama with tokens/sec, TTFT, p50/p99 latency, throughput, queue depth
- **User attribution** — UUID identities; which user/app consumes each GPU
- **Quotas & analytics** — per-user token quotas, usage events, 24h summaries (SQLite)
- **Alerts** — idle GPUs, overloaded inference servers, high temp/memory, quota near/exceeded
- **Live dashboard** — REST + WebSocket metrics stream, multi-server GPU view

## API sketch

| Method | Path | Description |
|---|---|---|
| GET | `/api/health` | Liveness |
| GET | `/api/metrics` | Full snapshot |
| GET | `/api/gpus` | GPU devices |
| GET | `/api/inference` | Inference servers |
| GET | `/api/users` | Users |
| PATCH | `/api/users/:id/quota` | Update quota `{ "token_quota": N }` |
| GET | `/api/usage/summaries` | Per-user analytics |
| GET | `/api/alerts` | Active alerts |
| POST | `/api/alerts/:id/ack` | Acknowledge |
| WS | `/ws/metrics` | Live snapshot every ~2s |

## Repo layout

```
InferenceOps/
  backend/          # Rust (axum) API + collectors + SQLite
  frontend/         # React + Vite + TypeScript dashboard
  docker-compose.yml
```

## License

MIT
