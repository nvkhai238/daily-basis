# AGENTS.md — Instructions for Codex & AI Coding Agents

You are implementing **Daily Basis (v3.0 — Personal Life OS)**, a full-featured, multi-user Vietnamese personal life hub monorepo:
- **`backend/`**: **Rust (Axum 0.8 + Tokio + SQLx 0.8 + PostgreSQL 16 + Argon2 + JWT)**
- **`frontend/`**: **Next.js 15+ (App Router, `standalone`) + TypeScript (`strict`) + Tailwind CSS + Zustand + Recharts**
- **Infrastructure**: **Docker + Docker Compose + PostgreSQL 16**

## 1. Source of Truth (Read Before Coding)
Always consult these files before writing code:
- **Product Spec:** `docs/01-product-spec.md`
- **Architecture (Rust BE + Next.js FE + Docker):** `docs/02-architecture.md`
- **PostgreSQL Schema & Rust REST API Contract:** `docs/03-database-and-api.md`
- **Design System Mapping:** `docs/04-design-system-mapping.md`
- **Phased Implementation Plan:** `docs/05-implementation-plan.md`
- **Visual Reference (HTML & Tokens):** `stitch_tr_l_i_s_ng_s/` (DO NOT delete or modify files inside `stitch_tr_l_i_s_ng_s/`)

## 2. Execution Workflow
1. Work strictly in order through **`docs/05-implementation-plan.md`** (Phase 0 → Phase 6).
2. Complete one phase cleanly before starting the next.
3. Ensure `~/.cargo/bin` is on `PATH` when running Rust commands (`export PATH="$HOME/.cargo/bin:$PATH"`).
4. After each phase, run all applicable verification checks:
   - Backend: `cd backend && cargo test && cargo clippy -- -D warnings`
   - Frontend: `cd frontend && npx tsc --noEmit && npm run lint` (and `npm run build` at Phase 0 and Phase 6)
   - DB: `docker compose up -d db` + `cd backend && cargo run --bin seed` (when DB schema changes)
5. Never silence errors with `#[allow(warnings)]`, `@ts-ignore`, `eslint-disable`, or skipped tests.

## 3. Non-Negotiable Engineering Rules
- **Rust Backend (`backend/`):**
  - Use **Axum 0.8**, **Tokio**, **SQLx 0.8** (runtime `sqlx::query` / `sqlx::query_as` so offline builds & Docker builds never require a live DB at compile time), and `sqlx::migrate!("./migrations")` on startup.
  - Serialize all JSON payloads in `camelCase` (`#[serde(rename_all = "camelCase")]`).
  - Use PostgreSQL ACID transactions (`let mut tx = state.db.begin().await?; ... tx.commit().await?;`) whenever mutating `transactions` or `savings_goals` alongside `wallets.balance`.
  - Every protected route MUST extract `AuthUser` (verified JWT from `HttpOnly` cookie `daily_basis_token` or `Authorization: Bearer`) and scope every SQL query by `WHERE user_id = $1`.
  - Hash passwords with **Argon2id** (`argon2` crate). Keep `JWT_SECRET`, `GEMINI_API_KEY`, and `DATABASE_URL` strictly server-side.
  - Implement Vietnamese Lunar Calendar (`backend/src/domain/lunar.rs`) and SM-2 (`backend/src/domain/sm2.rs`) in pure Rust with unit tests.
  - Always implement the grounded local Vietnamese AI fallback (`backend/src/services/assistant.rs`) backed by live PostgreSQL data so `/assistant` and Weekly Review work even without `GEMINI_API_KEY`.
- **Next.js Frontend (`frontend/`):**
  - Proxy `/api/:path*` to the Rust backend in `next.config.ts` (`rewrites`) so same-origin `HttpOnly` cookies work cleanly without CORS issues.
  - All user-facing copy, labels, placeholders, error messages, and seed data MUST be natural, calm **Vietnamese** (sentence case). Code identifiers, comments, and filenames MUST be in **English**.
  - Store VND amounts as `BIGINT` (`i64` in Rust, `number` in TS), format as `145.000₫` (`formatVND`), and apply `font-mono tabular-nums` to all currency, timers, timestamps, and calendar day numbers.
  - Default timezone: `Asia/Ho_Chi_Minh` (`UTC+7`). Date-scoped keys stored as `YYYY-MM-DD`.
  - Follow **Calm Teal & Cushion** (`#005454` Deep Teal primary, `#8E4E00` Warm Ochre secondary, `#F7FAFA` canvas, `#FFFFFF` cushioned `rounded-[20px]` cards with soft shadow, Light & Dark CSS variables, `Fraunces` + `Geologica` + `Azeret Mono`).
  - Keep Pomodoro timer (`usePomodoroStore`) and YouTube/Ambient Audio Player (`useMusicStore` + `GlobalYouTubeMount`) mounted in the persistent `AppShell` (`frontend/src/app/layout.tsx`).
