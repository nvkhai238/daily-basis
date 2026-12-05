# Daily Basis — Personal Life OS (v3.0 — Rust BE + Next.js FE)

**Daily Basis** is a full-featured, multi-user Vietnamese **Personal Life OS** built with a **Rust (Axum + SQLx)** backend, **Next.js 15+** frontend, **PostgreSQL 16**, and **Docker**.

## Architecture at a Glance
- **`backend/` (Rust · Port 8080):** Axum 0.8, Tokio, SQLx 0.8 (PostgreSQL 16 + auto migrations), Argon2 + JWT Auth, ACID Finance transactions, pure Rust Vietnamese Lunar & SM-2 engines, Gemini REST Tool-Calling Assistant + Vietnamese fallback.
- **`frontend/` (Next.js 15+ · Port 3000):** App Router (`standalone`), TypeScript (`strict`), Tailwind CSS ("Calm Teal & Cushion" Light/Dark), Zustand persistent Pomodoro & YouTube/Ambient Audio, Recharts analytics.
- **`db` (PostgreSQL 16 · Port 5432):** Dockerized with named volume `daily_basis_pgdata` and `pg_isready` healthcheck.

## Quick Start
```bash
cp .env.example .env
docker compose up -d db

# Run Rust Backend & Seed Demo Account (minh@dailybasis.vn / dailybasis123)
cd backend
cargo run --bin seed
cargo run

# Run Next.js Frontend
cd ../frontend
npm install && npm run dev
```

Or run the entire stack in Docker:
```bash
docker compose up --build -d
```

## Documentation Index
1. [Product Specification (PRD v2.0)](./docs/01-product-spec.md)
2. [System Architecture (Rust BE + Next.js FE + Docker)](./docs/02-architecture.md)
3. [PostgreSQL Schema & Rust REST API Contract](./docs/03-database-and-api.md)
4. [Design System Mapping](./docs/04-design-system-mapping.md)
5. [Phased Implementation Plan (Phase 0 → 6)](./docs/05-implementation-plan.md)
6. [Codex / Agent Instructions](./AGENTS.md)
