# Compastian Group — Event & Realtime Engine (Rust + Tokio + Axum)

**[English](./README.md) · [Bahasa Indonesia](./README.id.md)**

Dua layanan performa tinggi berbasis Rust, Tokio, dan Axum: `event-processor` (`:8601`) untuk memproses dan menyaring duplikasi event, serta `realtime-engine` (`:8602`) untuk broadcast pesan realtime. Keduanya mendukung `APP_MODE=standalone|integrated`.

## Daftar Service

- `event-processor` (`:8601`) — ring buffer deduplikasi event dan pipeline batch menuju ClickHouse.
- `realtime-engine` (`:8602`) — channel broadcast realtime untuk notifikasi dan metrik dashboard.

## Cara Menjalankan

### Opsi A — Dengan Docker
```bash
git clone https://github.com/danu-septi-adi/event-realtime-rust-tokio-redis-clickhouse.git
cd event-realtime-rust-tokio-redis-clickhouse
docker network create compastian_mesh
docker compose up -d --build
```

### Opsi B — Tanpa Docker (Rust / Cargo)
Masuk ke `event-processor/` atau `realtime-engine/`, lalu jalankan `cargo run --release`.

## Lisensi
MIT License © 2026 **Danu Septi Adi (Compastian Group)**.
