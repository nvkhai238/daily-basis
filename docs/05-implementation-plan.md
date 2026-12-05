# Daily Basis — Phased Implementation Plan (Docker + PostgreSQL Life OS)

> **Purpose:** Ordered, verifiable vertical-slice build plan for **Codex** to implement the full **Daily Basis Life OS** without monolithic diffs.  
> **Rule:** Complete and verify each phase (`npx tsc --noEmit`, `npm run lint`, `npm test`) before starting the next phase.

---

## Phase 0: Project Scaffolding, Docker + PostgreSQL & Design System
**Goal:** Bootable Next.js 15+ App Router app connected to Dockerized PostgreSQL 16, with the exact "Calm Teal & Cushion" design primitives and AppShell.

### Tasks
1. Initialize Next.js (App Router, TypeScript `strict: true`, Tailwind CSS, ESLint, `src/`) in repo root (preserve `docs/` and `stitch_tr_l_i_s_ng_s/`). Set `output: 'standalone'` in `next.config.ts`.
2. Create **`docker-compose.yml`**, **`Dockerfile`** (multi-stage standalone), **`.dockerignore`**, and **`.env.example`**:
   - `db`: `postgres:16-alpine` with named volume `daily_basis_pgdata`, port `5432:5432`, healthcheck `pg_isready`.
   - `app`: Next.js standalone container depending on healthy `db`, port `3000:3000`.
   - `adminer` (`profiles: ["tools"]`, port `8080:8080`).
3. Install dependencies:
   - Runtime: `drizzle-orm`, `pg`, `next-auth@beta`, `bcryptjs`, `zod`, `zustand`, `recharts`, `ai`, `@ai-sdk/google`
   - Dev: `drizzle-kit`, `@types/pg`, `@types/bcryptjs`, `tsx`, `vitest`, `@vitejs/plugin-react`
4. Configure `src/app/layout.tsx` (`Fraunces`, `Geologica`, `Azeret_Mono` via `next/font/google` + `Material Symbols Outlined`), `src/app/globals.css` (Light/Dark CSS vars), and `tailwind.config.ts`.
5. Create `src/lib/format.ts` (`formatVND`, `formatVietnameseDate`, `formatTimer`, `getTodayISODate` in `Asia/Ho_Chi_Minh`) and `src/types/domain.ts`.
6. Create reusable UI primitives in `src/components/ui/` (`Card`, `Button`, `Chip`, `Input`, `Select`, `ProgressBar`, `Tabs`, `Modal`, `Icon`) and `src/components/layout/AppShell.tsx` (Top Nav, ThemeToggle, Profile dropdown → `/settings`, Mobile BottomNav).
7. Create `GET /api/health` verifying PostgreSQL connection (`SELECT 1`).

### Verification
- `docker compose up -d db` starts PostgreSQL healthy.
- `npx tsc --noEmit && npm run lint && npm test && npm run build` pass.

---

## Phase 1: PostgreSQL Schema, Auth.js v5, Seed Data & Pure Engines
**Goal:** Full PostgreSQL schema pushed via Drizzle, working multi-user authentication, idempotent Demo seed, and unit-tested Lunar + SM-2 algorithms.

### Tasks
1. Implement `src/lib/db/schema.ts` (all PostgreSQL tables from [`docs/03-database-and-api.md`](./03-database-and-api.md)) and `src/lib/db/index.ts` (`pg.Pool` singleton).
2. Configure `drizzle.config.ts` (`dialect: 'postgresql'`) and npm scripts (`db:push`, `db:generate`, `db:migrate`, `db:seed`).
3. Implement Auth.js v5 (`src/auth.ts`, `src/app/api/auth/[...nextauth]/route.ts`, `src/app/api/auth/register/route.ts`, `src/lib/auth-helpers.ts`, `src/middleware.ts`).
4. Build clean Vietnamese auth pages (`/auth/login` with 1-click Demo credentials fill in dev, and `/auth/register`).
5. Implement idempotent `src/lib/db/seed.ts` creating Demo user `minh@dailybasis.vn` (`dailybasis123`) with realistic wallets, transactions, budgets, recurring bills, savings goals, tasks, habits, wellness, lunar events, subjects, notes, flashcards, pomodoro sessions, and playlists.
6. Implement pure TypeScript domain engines with Vitest unit tests:
   - `src/lib/lunar/` (Ho Ngoc Duc Solar ↔ Lunar UTC+7, Can Chi, Hoàng Đạo / Hắc Đạo, Giờ Hoàng Đạo, 24 Tiết khí, Nên làm / Nên tránh).
   - `src/lib/study/sm2.ts` (Spaced Repetition SM-2 calculation).
   - `src/lib/validators.ts` (shared Zod schemas).

### Verification
- `npm run db:push && npm run db:seed` succeeds and is idempotent on re-run.
- Vitest passes for Lunar calendar dates, SM-2 intervals, and VND formatters.

---

## Phase 2: Persistent Global Runtime & Module 1 — Hôm nay (`/`)
**Goal:** Complete Daily Hub with live PostgreSQL data, persistent Pomodoro + Audio runtime, Habits & Mood check-in strip, and Global Quick Expense modal.

### Tasks
1. Implement core APIs: `GET /api/today`, `tasks` CRUD, `habits` CRUD + toggle, `wellness` GET/PUT, `expenses` quick POST (with ACID wallet balance update), `notes/[date]` GET/PUT, `pomodoro` GET/POST, `lunar` GET.
2. Implement Zustand stores (`usePomodoroStore.ts`, `useMusicStore.ts`) + `GlobalRuntimeController`, `GlobalYouTubeMount`, `AmbientAudioEngine`, `MiniStatusBar`, and `QuickExpenseModal` inside `AppShell`.
3. Build `/` (`Hôm nay`) widgets matching Stitch layout:
   - Greeting Header + Lunar Overview Card (with Rằm / Mùng 1 / Lunar Event alert)
   - Today's Schedule (priority badges, checkboxes, inline add, "Gắn vào Pomodoro")
   - Today's Habits & Mood/Wellness Check-in strip
   - Daily Study Note quick editor (auto-save synced with `/study`)
   - Pomodoro Focus Widget + Focus Mode dimmer
   - Daily Expense Summary + Quick Add (with Wallet & Category pills)

### Verification
- Logging an expense updates both today's limit bar and the selected wallet balance atomically in PostgreSQL.
- Starting Pomodoro and navigating to another route keeps the timer alive in `MiniStatusBar`.

---

## Phase 3: Module 2 — Tài chính Suite (`/expenses`)
**Goal:** Full Personal Finance Suite (Multi-Wallet, Income & Expense, Recurring Bills, Savings Goals, Analytics Charts, CSV Export).

### Tasks
1. Implement remaining Finance APIs: `wallets` CRUD, `expenses` GET with monthly rollups & 6-month trend, `budgets` GET/PUT, `recurring` CRUD + `record`, `savings` CRUD + `contribute` (ACID transaction deducting wallet & adding to goal).
2. Build `/expenses` with calm Pill Tabs (`Tổng quan`, `Định kỳ & Tiết kiệm`, `Phân tích`):
   - **Tổng quan:** Month cycle switcher, 3 Summary Cards, Wallets strip, filterable Transaction History (by type/category/wallet/search), Add Income/Expense form, Category Budget Allocation + Edit Budgets modal.
   - **Định kỳ & Tiết kiệm:** Recurring bills list with 1-click "Ghi nhận kỳ này", Savings Goals cards with progress bars & "Nạp thêm" modal.
   - **Phân tích:** Recharts 6-month Cashflow bar chart + Category breakdown + CSV export button.

### Verification
- ACID wallet balance tests pass (create, edit amount, delete transaction, contribute to savings).

---

## Phase 4: Module 3 — Lịch, Âm lịch & Thói quen (`/calendar`)
**Goal:** Full Lunar–Solar Calendar with 24 Tiết khí, Lunar Recurring Events, Day Schedule Timeline, and Habit Tracker with 12-week Heatmap.

### Tasks
1. Implement `lunar/events` CRUD + month projection (maps recurring lunar dates to Solar dates in any requested month/year) and `habits` 12-week heatmap & streak API.
2. Build `/calendar` with Pill Tabs (`Lịch & Thời gian biểu`, `Thói quen`):
   - **Lịch & Thời gian biểu:** Monthly Lunar–Solar grid (`T2..CN`), Hoàng Đạo / Schedule / Lunar Event dots, Auspicious Day Inspector (Can Chi, Giờ Hoàng Đạo, Tiết khí, Nên làm / Tránh), Lunar Events manager modal, Day Schedule Timeline with inline add/toggle/delete.
   - **Thói quen:** Habit list with streaks, weekly progress, create/archive habit modal, and 12-week Teal contribution heatmap.

### Verification
- Adding a Lunar Event (e.g., `15/10 Âm lịch`) highlights the exact corresponding Solar date on the calendar grid.
- Toggling habits recalculates current & longest streaks accurately.

---

## Phase 5: Module 4 — Góc học tập OS (`/study`)
**Goal:** Deep Focus Pomodoro, Courses/Subjects, Full-Text Searchable Markdown Study Notebook, SM-2 Flashcards, and Study Analytics.

### Tasks
1. Implement `subjects` CRUD, `notes` PostgreSQL full-text search (`?q=&tag=&subjectId=`), `flashcards` CRUD + `POST /api/flashcards/[id]/review` (SM-2), and `pomodoro/goals` CRUD + weekly study stats.
2. Build `/study` with Pill Tabs (`Tập trung & Sổ tay`, `Thẻ ghi nhớ`, `Môn học & Thống kê`):
   - **Tập trung & Sổ tay:** Deep Pomodoro (subject selector, goal, shared global store), Session Micro-Goals, Markdown Study Notebook (Edit/Preview toggle, auto-save), Searchable Past Notes Archive.
   - **Thẻ ghi nhớ (Flashcards):** Due-today count badge, interactive flip-card review flow (`Quên` / `Khó` / `Nhớ` / `Rất dễ`), Add Card modal.
   - **Môn học & Thống kê:** Subject cards with target hours progress + Recharts weekly focus minutes chart.

### Verification
- Full-text search returns matching Vietnamese study notes.
- Reviewing a flashcard updates `intervalDays`, `easeFactor`, and `nextReviewAt` in PostgreSQL.

---

## Phase 6: Module 5 — Trợ lý AI, Nhạc & Module 6 — Cài đặt (`/assistant`, `/settings`)
**Goal:** Tool-calling AI Life Assistant, Weekly AI Life Review, Saved YouTube Playlists + Ambient Sound Mixer, Settings & Data Export, and full Docker verification.

### Tasks
1. Implement `src/lib/assistant/` (`context.ts` reading all live tables, `tools.ts` for `create_expense`, `create_task`, `check_habit`, `create_flashcard`, `play_music`, `weekly-review.ts`, and `fallback.ts`).
2. Implement `assistant/chat`, `assistant/history`, `assistant/weekly-review`, `music/playlists`, `settings`, and `export` (JSON/CSV) routes.
3. Build `/assistant`:
   - Tool-calling Chat Card with Quick Prompt chips, interactive action buttons, and **Weekly AI Life Review** drawer/card.
   - Persistent YouTube Focus Player + Saved Playlists CRUD + Web Audio Ambient Sound Mixer (Rain, Cafe/Brown Noise, Soft Hum).
4. Build `/settings`: Profile, Budget & Pomodoro targets, Theme switcher, JSON full backup & CSV export.
5. Final Docker & Production QA:
   - `npx tsc --noEmit && npm run lint && npm test && npm run build`
   - `docker compose up --build -d` → verify `/api/health` returns `200 OK` and all 6 routes work end-to-end.
