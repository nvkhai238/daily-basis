# Daily Basis — Phased Implementation Plan (Rust Axum BE + Next.js FE + Docker/PG)

> **Purpose:** Ordered, verifiable vertical-slice build plan for **Codex** to build the full **Daily Basis Life OS** monorepo (`backend/` in Rust + `frontend/` in Next.js + Docker/PostgreSQL 16).  
> **Rule:** Finish and verify each phase (`cargo test`, `cargo clippy`, `npx tsc --noEmit`, `npm run lint`) before starting the next phase.

---

## Phase 0: Monorepo Scaffold, Docker + PostgreSQL 16, Rust Axum Skeleton & Next.js Design Foundation
**Goal:** Bootable 3-service Docker setup (`db`, `backend`, `frontend`), working `GET /api/health` from Rust → Postgres, and Next.js AppShell with Stitch **Calm Teal & Cushion** UI primitives.

### Tasks
1. Create root `docker-compose.yml` (`db: postgres:16-alpine` with `pg_isready` healthcheck + named volume, `backend` Rust port `8080`, `frontend` Next.js port `3000`, optional `adminer` profile port `8081`), `.env.example`, and root `.gitignore`.
2. Scaffold **`backend/`** (Rust Cargo crate):
   - `Cargo.toml` (`axum 0.8`, `tokio`, `sqlx 0.8` with `runtime-tokio`, `postgres`, `uuid`, `chrono`, `json`, `migrate`, `serde`, `serde_json`, `tower-http`, `tracing`, `tracing-subscriber`, `argon2`, `jsonwebtoken`, `reqwest`, `dotenvy`, `thiserror`, `uuid`, `chrono`).
   - `src/config.rs`, `src/error.rs`, `src/state.rs`, `src/main.rs`, `src/lib.rs`, `src/routes/health.rs`.
   - `backend/Dockerfile` (multi-stage) & `backend/.dockerignore`.
3. Scaffold **`frontend/`** (Next.js 15+ App Router, TypeScript `strict: true`, Tailwind CSS, ESLint, `src/`):
   - `next.config.ts` with `output: 'standalone'` and `rewrites()` forwarding `/api/:path*` → `${BACKEND_INTERNAL_URL || 'http://127.0.0.1:8080'}/api/:path*`.
   - `frontend/Dockerfile` (multi-stage standalone) & `frontend/.dockerignore`.
   - Install `zustand`, `recharts`, `vitest`.
   - Configure `Fraunces`, `Geologica`, `Azeret_Mono` (`next/font/google`), `Material Symbols Outlined`, Light & Dark CSS variables (`globals.css`), `src/lib/format.ts`, `src/lib/api.ts`, `src/types/domain.ts`.
   - Build reusable UI primitives (`Card`, `Button`, `Chip`, `Input`, `Select`, `ProgressBar`, `Tabs`, `Modal`, `Icon`) and `AppShell` (TopNav 5 pills, "Ghi chi tiêu" CTA, ThemeToggle, Profile menu, Mobile BottomNav).

### Verification
- `docker compose up -d db` starts PostgreSQL healthy.
- `cd backend && cargo check && cargo clippy -- -D warnings && cargo test` passes.
- `cd frontend && npx tsc --noEmit && npm run lint && npm run build` passes.

---

## Phase 1: PostgreSQL Migrations, Rust Auth (Argon2 + JWT), Idempotent Seed & Pure Rust Engines
**Goal:** All 18 PostgreSQL tables migrated automatically by SQLx, complete Rust Auth + Frontend Login/Register pages, idempotent `seed` binary, and unit-tested Vietnamese Lunar & SM-2 engines in Rust.

### Tasks
1. Write `backend/migrations/0001_init.sql` creating all 18 tables, constraints, and indexes from [`docs/03-database-and-api.md`](./03-database-and-api.md). Auto-run `sqlx::migrate!("./migrations")` in `main.rs` and `seed.rs`.
2. Implement Rust Auth (`backend/src/auth/mod.rs`, `extractor.rs`, `routes/auth.rs`):
   - Argon2id password hashing + JWT sign/verify + `HttpOnly; SameSite=Lax` cookie (`daily_basis_token`) + Bearer fallback.
   - `POST /api/auth/register`, `POST /api/auth/login`, `POST /api/auth/logout`, `GET /api/auth/me`.
3. Implement `backend/src/bin/seed.rs` (idempotent Demo user `minh@dailybasis.vn` / `dailybasis123` with rich Vietnamese Life OS seed data).
4. Implement Pure Rust Domain Engines with unit tests (`cargo test`):
   - `backend/src/domain/lunar.rs` (Ho Ngoc Duc Solar ↔ Lunar UTC+7, Can Chi, Hoàng Đạo / Hắc Đạo, Giờ Hoàng Đạo, 24 Tiết khí, Nên làm / Nên tránh).
   - `backend/src/domain/sm2.rs` (SM-2 Spaced Repetition).
5. Build Frontend Auth pages (`/auth/login` with 1-click Demo fill, `/auth/register`) and `AuthProvider` checking `/api/auth/me`.

### Verification
- `cd backend && cargo run --bin seed` runs cleanly twice (idempotent).
- `cd backend && cargo test && cargo clippy -- -D warnings` passes.
- `cd frontend && npx tsc --noEmit && npm run lint` passes.

---

## Phase 2: Persistent Global Runtime & Module 1 — Hôm nay (`/`)
**Goal:** Complete Daily Hub powered by Rust APIs, with persistent Pomodoro & Audio stores and Global Quick Expense modal.

### Tasks
1. Implement Rust routes: `GET /api/today`, `tasks` CRUD, `habits` CRUD + toggle, `wellness` GET/PUT, `expenses` quick POST (ACID TX updating `wallets.balance`), `notes/:date` GET/PUT, `pomodoro` GET/POST, `lunar` GET.
2. Implement Frontend Zustand stores (`usePomodoroStore.ts`, `useMusicStore.ts`) + `GlobalRuntimeController`, `GlobalYouTubeMount`, `AmbientAudioEngine`, `MiniStatusBar`, and `QuickExpenseModal` inside `AppShell`.
3. Build `/` (`Hôm nay`) widgets faithfully matching Stitch: Greeting Header, Lunar Overview Card, Today's Schedule, Daily Habits & Mood Check-in strip, Daily Study Note quick card, Pomodoro Focus Widget (+ Focus Mode dim), Daily Expense Summary & Quick Add.

### Verification
- `cargo test && cargo clippy -- -D warnings` + `npx tsc --noEmit && npm run lint`.
- End-to-end check: login as Demo user → `/` renders live Postgres data, adding an expense updates wallet balance atomically.

---

## Phase 3: Module 2 — Tài chính Suite (`/expenses`)
**Goal:** Full Personal Finance Suite (Multi-Wallet, Income & Expense, Monthly & Category Budgets, Recurring Bills, Savings Goals, 6-Month Analytics, CSV Export).

### Tasks
1. Complete Rust `routes/finance.rs`: `wallets` CRUD, `expenses` GET with monthly rollups & 6-month trend, PATCH/DELETE with ACID balance reversal, `budgets` GET/PUT, `recurring` CRUD + `record`, `savings` CRUD + `contribute` (ACID TX).
2. Build `/expenses` with calm Pill Tabs (`Tổng quan`, `Định kỳ & Tiết kiệm`, `Phân tích` with Recharts + CSV export).

### Verification
- Unit/integration tests for ACID balance math; `cargo clippy` + `tsc` + `lint` pass.

---

## Phase 4: Module 3 — Lịch, Âm lịch & Thói quen (`/calendar`)
**Goal:** Full Lunar–Solar Calendar with 24 Tiết khí, Lunar Recurring Events, Day Schedule Timeline, and Habit Tracker with 12-week Heatmap.

### Tasks
1. Complete Rust `routes/lunar.rs` (month grid + projecting `lunar_events` onto Solar dates) and `routes/habits.rs` (12-week heatmap & streak computation).
2. Build `/calendar` with Pill Tabs (`Lịch & Thời gian biểu` + `Thói quen`).

### Verification
- `cargo test` verifies Lunar Event Solar projection & streak calculation; `tsc` + `lint` pass.

---

## Phase 5: Module 4 — Góc học tập OS (`/study`)
**Goal:** Deep Focus Pomodoro, Courses/Subjects, PostgreSQL Full-Text Searchable Markdown Study Notebook, SM-2 Flashcards, and Study Analytics.

### Tasks
1. Complete Rust `routes/study.rs`: `subjects` CRUD, `notes` PostgreSQL full-text search, `flashcards` CRUD + SM-2 `review`, `pomodoro/goals` CRUD + weekly analytics.
2. Build `/study` with Pill Tabs (`Tập trung & Sổ tay`, `Thẻ ghi nhớ`, `Môn học & Thống kê`).

### Verification
- `cargo test` + `tsc` + `lint` pass.

---

## Phase 6: Module 5 & 6 — Trợ lý AI, Nhạc, Cài đặt (`/assistant`, `/settings`) & Full Docker QA
**Goal:** Rust AI Assistant (Gemini REST + Tool Calling + Vietnamese Fallback), Weekly AI Life Review, Saved YouTube Playlists + Ambient Mixer, Settings & JSON/CSV Export, and full Docker Compose verification.

### Tasks
1. Implement `backend/src/services/assistant.rs` + `routes/assistant.rs`, `routes/music.rs`, `routes/settings.rs` (including `/api/export`).
2. Build `/assistant` (Chat + Quick Prompts + Action Buttons + Weekly Review + YouTube Player + Saved Playlists + Ambient Mixer) and `/settings`.
3. Full QA & Docker verification:
   - `cd backend && cargo test && cargo clippy -- -D warnings`
   - `cd frontend && npx tsc --noEmit && npm run lint && npm run build`
   - `docker compose up --build -d` → verify `http://localhost:8080/api/health` and `http://localhost:3000` respond cleanly.
