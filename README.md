# Daily Basis — Personal Life OS (v2.0)

**Daily Basis** is a full-featured, multi-user Vietnamese **Personal Life OS** built with **Next.js 15+**, **PostgreSQL 16**, and **Docker**:

- **Hôm nay (`/`):** Unified daily dashboard — Solar & Lunar Hoàng Đạo, Schedule, Daily Habits & Mood Check-in, Pomodoro Focus, Quick Expense, Quick Study Note.
- **Tài chính (`/expenses`):** Multi-wallet (Tiền mặt, Ngân hàng, Ví điện tử), Income & Expense, Monthly & Category Budgets, Recurring Bills, Savings Goals, 6-Month Cashflow Charts, CSV export.
- **Lịch & Thói quen (`/calendar`):** Integrated Vietnamese Solar–Lunar Calendar, Hoàng Đạo & 24 Tiết khí Inspector, Lunar Recurring Events (Giỗ, Rằm, Mùng 1), Day Schedule Timeline, Habit Tracker with 12-week Heatmap & Streaks.
- **Góc học tập (`/study`):** Deep Focus Pomodoro, Courses/Subjects, Full-Text Searchable Markdown Study Notebook, SM-2 Spaced-Repetition Flashcards, Weekly Study Analytics.
- **Trợ lý & Nhạc (`/assistant`):** Tool-calling AI Life Assistant (log expenses/tasks/habits via Vietnamese chat), Weekly AI Life Review, Persistent YouTube Player + Saved Playlists + Ambient Sound Mixer.
- **Cài đặt (`/settings`) & Auth (`/auth/*`):** Multi-user Auth.js v5, customizable budgets & Pomodoro presets, Light/Dark theme, JSON/CSV Data Export.

## Tech Stack
- **Framework:** Next.js 15+ (App Router, `standalone`) + TypeScript (`strict: true`)
- **Database:** PostgreSQL 16 (`postgres:16-alpine` via Docker) + Drizzle ORM (`drizzle-orm/pg-core`)
- **Auth:** Auth.js v5 (`next-auth@beta`) with Credentials + optional Google OAuth
- **Styling & Charts:** Tailwind CSS ("Calm Teal & Cushion" Light/Dark) + Recharts
- **Global Runtime:** Zustand (persistent cross-route Pomodoro & YouTube/Ambient Audio)
- **AI Assistant:** Vercel AI SDK (`@ai-sdk/google` Gemini Flash) + grounded PostgreSQL Vietnamese fallback
- **Testing:** Vitest

## Quick Start (Docker + PostgreSQL)

### 1. Local Development (Hot Reload + Dockerized PostgreSQL)
```bash
cp .env.example .env.local
docker compose up -d db
npm install
npm run db:push
npm run db:seed
npm run dev
```
Demo account seeded automatically: **`minh@dailybasis.vn`** / **`dailybasis123`**

### 2. Full Containerized Run (App + PostgreSQL)
```bash
docker compose up --build -d
# Optional DB Web UI (Adminer on http://localhost:8080):
docker compose --profile tools up -d
```

## Documentation Index
1. [Product Specification (PRD v2.0)](./docs/01-product-spec.md)
2. [System Architecture & Docker/Postgres ADR](./docs/02-architecture.md)
3. [PostgreSQL Schema & REST API Contract](./docs/03-database-and-api.md)
4. [Design System Mapping](./docs/04-design-system-mapping.md)
5. [Phased Implementation Plan (Phase 0 → 6)](./docs/05-implementation-plan.md)
6. [Codex / Agent Instructions](./AGENTS.md)
7. [Stitch Visual References](./stitch_tr_l_i_s_ng_s/)

## Handing Off to Codex
Codex automatically reads `AGENTS.md` at the repo root. Run Codex phase-by-phase:
> "Hãy đọc kỹ `AGENTS.md` và toàn bộ thư mục `docs/`. Thực hiện tuần tự theo `docs/05-implementation-plan.md`, bắt đầu từ Phase 0 (Next.js + Docker + PostgreSQL + UI primitives) và Phase 1 (Drizzle PG schema + Auth.js + Seed + Lunar/SM-2 engines). Chạy đầy đủ `docker compose up -d db`, `npm run db:push`, `npm run db:seed`, `npx tsc --noEmit`, `npm run lint`, `npm test` rồi báo cáo trước khi sang Phase 2."
