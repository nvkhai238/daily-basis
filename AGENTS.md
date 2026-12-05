# AGENTS.md — Instructions for Codex & AI Coding Agents

You are implementing **Daily Basis (v2.0 — Personal Life OS)**, a full-featured, multi-user Vietnamese personal life hub web application running on **Next.js 15+ + PostgreSQL 16 + Docker**.

## 1. Source of Truth (Read Before Coding)
Always consult these files before writing code:
- **Product Spec (v2.0):** `docs/01-product-spec.md`
- **Architecture & Docker/Postgres:** `docs/02-architecture.md`
- **PostgreSQL Schema & API Contract:** `docs/03-database-and-api.md`
- **Design System Mapping:** `docs/04-design-system-mapping.md`
- **Phased Implementation Plan:** `docs/05-implementation-plan.md`
- **Visual Reference (HTML & Tokens):** `stitch_tr_l_i_s_ng_s/` (DO NOT delete or modify files inside `stitch_tr_l_i_s_ng_s/`)

## 2. Execution Workflow
1. Work strictly in order through **`docs/05-implementation-plan.md`** (Phase 0 → Phase 6).
2. Complete one phase cleanly before starting the next.
3. After each phase, run all applicable verification checks:
   - `npx tsc --noEmit`
   - `npm run lint`
   - `npm test`
   - `npm run build` (at least after Phase 0 and Phase 6)
   - `docker compose up -d db` + `npm run db:push` + `npm run db:seed` (when DB schema changes)
4. Never silence errors with `@ts-ignore`, `eslint-disable`, or skipped tests.

## 3. Non-Negotiable Engineering Rules
- **Stack:** Next.js 15+ (App Router, `output: 'standalone'`), TypeScript (`strict: true`), Tailwind CSS, Drizzle ORM (`drizzle-orm/pg-core` + `pg`), PostgreSQL 16 (Docker), Auth.js v5 (`next-auth@beta`), Zod, Zustand, Recharts, Vitest.
- **Docker & PostgreSQL First:**
  - Provide a clean `docker-compose.yml` (`db: postgres:16-alpine` with `pg_isready` healthcheck + named volume, `app` standalone Next.js container, optional `adminer` profile) and multi-stage `Dockerfile`.
  - Use PostgreSQL ACID transactions (`db.transaction(...)`) whenever mutating `transactions` or `savings_goals` alongside `wallets.balance`.
  - Make `src/lib/db/seed.ts` idempotent (creates Demo user `minh@dailybasis.vn` / `dailybasis123`).
- **Multi-User Isolation & Security:**
  - Every protected API route MUST resolve `userId` via `requireUserId()` (Auth.js session) and scope all Drizzle queries by `eq(table.userId, userId)`.
  - Hash passwords with `bcryptjs` (cost 12). Keep `GEMINI_API_KEY`, `AUTH_SECRET`, and `DATABASE_URL` strictly server-side.
- **UI Language:** All user-facing copy, labels, placeholders, error messages, and seed data MUST be natural, calm **Vietnamese** (sentence case). Code identifiers, comments, and filenames MUST be in **English**.
- **Numbers & Currency:**
  - Store all VND amounts as **integer `bigint({ mode: 'number' })`** (never floats).
  - Format VND as `145.000₫` (`formatVND`).
  - Apply `font-mono tabular-nums` to all currency figures, timers (`25:00`), timestamps (`08:00`), and calendar day numbers.
- **Dates & Timezone:**
  - Default timezone is `Asia/Ho_Chi_Minh` (`UTC+7`).
  - Store date-scoped keys (`date` on tasks, transactions, notes, habits, wellness, pomodoro) as `YYYY-MM-DD`.
- **Design Fidelity:**
  - Follow **Calm Teal & Cushion** (`#005454` Deep Teal primary, `#8E4E00` Warm Ochre secondary, `#F7FAFA` canvas, `#FFFFFF` cushioned cards with `rounded-[20px]` and soft ambient shadow — avoid heavy gray borders).
  - Use pill `Tabs` for sub-views inside `/expenses`, `/calendar`, and `/study` so expanded features never crowd the UI.
  - Support both Light and Dark mode via semantic CSS variables in `src/app/globals.css`.
  - Load `Fraunces`, `Geologica`, and `Azeret Mono` via `next/font/google`.
- **Persistent Runtime:**
  - Pomodoro timer (`usePomodoroStore`) and YouTube/Ambient Audio Player (`useMusicStore` + `GlobalYouTubeMount`) MUST live in the persistent `AppShell` (`src/app/layout.tsx`) so switching routes never resets the timer or stops playback.
- **Pure Domain Engines:**
  - Implement Vietnamese Solar ↔ Lunar conversion, Hoàng Đạo, and 24 Tiết khí purely in TypeScript (`src/lib/lunar/`) with Vitest unit tests.
  - Implement SM-2 spaced repetition purely in TypeScript (`src/lib/study/sm2.ts`) with Vitest unit tests.
- **AI Assistant:**
  - Always implement the grounded local Vietnamese fallback (`src/lib/assistant/fallback.ts`) backed by live PostgreSQL data so `/assistant` and Weekly Review work seamlessly even when `GEMINI_API_KEY` is not set.
