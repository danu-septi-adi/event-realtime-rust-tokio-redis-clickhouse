# Compastian Group — Event Processing & Realtime Engine (Rust + Tokio + Axum)

**[English](./README.md) · [Bahasa Indonesia](./README.id.md)**

![Rust](https://img.shields.io/badge/Rust-Tokio%20%2B%20Axum-000000?logo=rust&logoColor=white)
![Redis](https://img.shields.io/badge/Redis-7-DC382D?logo=redis&logoColor=white)
![ClickHouse](https://img.shields.io/badge/ClickHouse-OLAP-FFCC01?logo=clickhouse&logoColor=black)
![Docker](https://img.shields.io/badge/Docker-Multi--Stage-2496ED?logo=docker&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green)

High-concurrency asynchronous event processor & realtime fan-out engine for **Compastian Group**, supporting **2 runtime modes**:
- **`APP_MODE=standalone`** — runs immediately with built-in in-memory deduplication & broadcast ring buffer (zero external broker required).
- **`APP_MODE=integrated`** — connects to **RabbitMQ**, **Redis**, and **ClickHouse** on the `compastian_mesh` Docker network.

---

## Services

| Service | Port | Endpoints |
|---|---|---|
| `event-processor/` | `8601` | `GET /health/{live,ready}`, `GET/POST /api/v1/events` (idempotent deduplication) |
| `realtime-engine/` | `8602` | `GET /health/{live,ready}`, `POST /api/v1/realtime/broadcast`, `GET /api/v1/realtime/recent` |

## Business Process Flow

```mermaid
flowchart LR
    Biz(["Order / CRM / HR Events"]) --> MQ[["RabbitMQ"]]
    MQ --> EP["Rust Event Processor (:8601)<br/>Deduplication & Backpressure"]
    EP --> CH[("ClickHouse OLAP")]
    EP --> RT["Rust Realtime Engine (:8602)"]
    RT --> Redis[("Redis Pub/Sub")]
    Redis --> UI["React Dashboard (:5173) /<br/>Next.js Marketfront (:3000)"]
```

### System Data Handling Workflow

```mermaid
sequenceDiagram
    participant Src as Producer / RabbitMQ
    participant EP as event-processor (:8601)
    participant Dedup as Seen-ID Set / Redis
    participant CH as ClickHouse (integrated)
    participant RT as realtime-engine (:8602)

    Src->>EP: POST /api/v1/events { id, event_type, source, payload }
    EP->>Dedup: Check idempotency ID
    alt Duplicate
        Dedup-->>EP: Already seen (drop & increment metric)
        EP-->>Src: 200 { status: "duplicate" }
    else New Event
        EP->>EP: Record event (bounded ring buffer: 500)
        opt APP_MODE=integrated
            EP-->>CH: Batch insert event record
            EP-->>RT: Forward channel broadcast
        end
        EP-->>Src: 200 { status: "processed" }
    end
```

---

## Setup Tutorial

### Option A — With Docker (Recommended on Windows/Linux)

> Building Rust inside **Docker Linux** avoids WinLibs/MinGW path-space linker issues on Windows.

```bash
git clone https://github.com/danu-septi-adi/event-realtime-rust-tokio-redis-clickhouse.git
cd event-realtime-rust-tokio-redis-clickhouse
docker network create compastian_mesh 2>/dev/null || true

# Integrated mode (connects to compastian_mesh)
docker compose up -d --build
```

### Option B — Without Docker (Local Cargo)

```bash
# Standalone mode (no RabbitMQ/Redis/ClickHouse required)
APP_MODE=standalone cargo run --manifest-path event-processor/Cargo.toml
APP_MODE=standalone cargo run --manifest-path realtime-engine/Cargo.toml
```

## License

Released under the **[MIT License](./LICENSE)** © 2026 **Danu Septi Adi (Compastian Group)**.
