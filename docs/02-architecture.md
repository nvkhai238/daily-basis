# Daily Basis — System Architecture & Infrastructure (ADR v2.0)

> **Status:** Approved for Full-Featured Personal Life OS  
> **Infrastructure:** Docker + Docker Compose + PostgreSQL 16  
> **Target Implementer:** Codex / Engineering Team

---

## 1. Tech Stack & Architecture Decision Record (ADR-001)

| Layer | Technology | Rationale |
|---|---|---|
| **Full-Stack Framework** | **Next.js 15+ (App Router, `output: 'standalone'`)** | Single cohesive TypeScript codebase for SSR, REST API Route Handlers, Server Actions, and persistent client layout (`AppShell`). `standalone` output produces a tiny, fast Docker image. |
| **Language** | **TypeScript (`strict: true`)** | End-to-end type safety across Drizzle PostgreSQL schema, Zod validators, API contracts, and React UI. |
| **Database** | **PostgreSQL 16 (`postgres:16-alpine` via Docker)** | Production-grade relational DB supporting `UUID`, `JSONB`, `ENUM`, composite indexes, ACID transactions (essential for wallet balance updates!), and native **Full-Text Search (`tsvector` + `GIN`)** for Study Notes. |
| **ORM & Migrations** | **Drizzle ORM (`drizzle-orm/node-postgres` + `pg`)** | Type-safe SQL-first ORM with clean PostgreSQL support, fast migrations (`drizzle-kit`), and transaction support (`db.transaction(...)`). |
| **Containerization** | **Docker + Docker Compose** | Reproducible one-command local dev and self-hosted production deployment (`docker compose up -d`). Zero "works on my machine" issues. |
| **Authentication** | **Auth.js v5 (`next-auth@beta`)** | Industry-standard Next.js session management (JWT/Database sessions), Credentials (email + bcrypt/bcryptjs) + optional Google OAuth. |
| **Styling & Charts** | **Tailwind CSS + Recharts** | 1:1 token mapping from Stitch (`Calm Teal & Cushion`), Light/Dark CSS variables, and clean accessible charts for Finance & Study analytics. |
| **Global Client State** | **Zustand** | Drift-free Pomodoro timer, Focus Mode, YouTube IFrame Player & Ambient Audio Mixer persisting across all route transitions. |
| **Validation** | **Zod** | Shared validation schemas for all API inputs and forms. |
| **AI Assistant** | **Vercel AI SDK (`ai` + `@ai-sdk/google`)** | Gemini Flash (`gemini-2.5-flash`) with structured tool calling + deterministic Vietnamese fallback backed by live PostgreSQL data. |
| **Testing** | **Vitest** | Unit & integration tests for Lunar Calendar math, SM-2 flashcard scheduling, finance calculations, Zod validators, and API logic. |

---

## 2. System Architecture Diagram

```mermaid
flowchart TB
  subgraph Docker["Docker Compose Network (daily-basis-net)"]
    subgraph AppContainer["Container: app (Next.js 15 Standalone · Port 3000)"]
      subgraph Client["Client Runtime (Browser)"]
        Shell["Persistent AppShell (TopNav, Mobile BottomNav, MiniStatusBar, QuickExpenseModal)"]
        Players["GlobalRuntimeController (Pomodoro + YouTube IFrame + Web Audio Ambient)"]
        Zustand["Zustand Stores (usePomodoroStore, useMusicStore)"]
        Routes["App Routes: / | /expenses | /calendar | /study | /assistant | /settings"]
      end

      subgraph Server["Next.js Server (Route Handlers & Services)"]
        Auth["Auth.js v5 Middleware & Session Guard"]
        API["REST API Layer (/api/*)"]
        Services["Domain Services: Finance(TX), LunarEngine, SM2Flashcards, HabitStreaks, AIAgent"]
        ORM["Drizzle ORM (node-postgres pool)"]
      end
    end

    subgraph DBContainer["Container: db (PostgreSQL 16 Alpine · Port 5432)"]
      PG[("PostgreSQL 16 + pgdata volume\n(ACID TX, JSONB, GIN Full-Text Search)")]
    end
  end

  subgraph External["External Services (Optional)"]
    Gemini["Google Gemini API (GEMINI_API_KEY)"]
    YT["YouTube IFrame Player API"]
  end

  Routes <--> Zustand
  Shell <--> Zustand
  Players <--> Zustand
  Players <--> YT
  Routes <--> Auth
  Auth --> API
  API --> Services
  Services --> ORM
  ORM <--> PG
  Services -.-> Gemini
```

---

## 3. Docker & Deployment Architecture

### 3.1 `docker-compose.yml` Services
1. **`db` (`postgres:16-alpine`)**
   - Environment: `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` (defaults: `dailybasis` / `dailybasis` / `dailybasis`).
   - Named volume: `daily_basis_pgdata:/var/lib/postgresql/data` so data survives container rebuilds.
   - Healthcheck: `pg_isready -U ${POSTGRES_USER:-dailybasis} -d ${POSTGRES_DB:-dailybasis}` every 5s.
   - Exposes `5432:5432` for local dev (`npm run dev` on host can connect directly to Dockerized PostgreSQL).
2. **`app` (Multi-stage `Dockerfile`)**
   - Builds Next.js with `output: 'standalone'`.
   - `depends_on: db: { condition: service_healthy }`.
   - Runs Drizzle migrations (`drizzle-kit push` or `migrate`) safely on startup or via dedicated entrypoint script, then starts `node server.js` on port `3000`.
3. **`adminer` (optional, `profiles: ["tools"]`)**
   - Lightweight DB web viewer on port `8080` (`docker compose --profile tools up -d`).

### 3.2 Two Developer Workflows
- **Fast Local Dev (Recommended while coding):**
  1. `docker compose up -d db` (starts PostgreSQL 16 in seconds)
  2. `npm run db:push && npm run db:seed`
  3. `npm run dev` (hot-reload Next.js connected to Docker Postgres)
- **Full Containerized Run (Staging / Self-Host):**
  1. `docker compose up --build -d` (runs both PostgreSQL + production Next.js app)

---

## 4. Directory & Module Structure

```text
daily-basis/
├── AGENTS.md
├── README.md
├── Dockerfile                       # Multi-stage Next.js standalone production image
├── docker-compose.yml               # PostgreSQL 16 + Next.js app + optional Adminer
├── .dockerignore
├── .env.example
├── drizzle.config.ts                # PostgreSQL dialect config
├── next.config.ts                   # output: 'standalone'
├── tailwind.config.ts
├── docs/
├── stitch_tr_l_i_s_ng_s/            # Visual references (read-only)
└── src/
    ├── auth.ts                      # Auth.js v5 config (Credentials + optional Google)
    ├── middleware.ts                # Protect app routes, redirect unauthenticated to /auth/login
    ├── app/
    │   ├── layout.tsx               # Fonts, Theme, SessionProvider, Persistent AppShell
    │   ├── globals.css
    │   ├── page.tsx                 # / (Hôm nay)
    │   ├── auth/
    │   │   ├── login/page.tsx
    │   │   └── register/page.tsx
    │   ├── expenses/page.tsx        # /expenses (Tài chính: Giao dịch, Ví, Định kỳ, Tiết kiệm, Phân tích)
    │   ├── calendar/page.tsx        # /calendar (Lịch Âm-Dương, Sự kiện Âm lịch, Lịch trình, Thói quen)
    │   ├── study/page.tsx           # /study (Pomodoro, Sổ tay FTS, Flashcards SM-2, Môn học)
    │   ├── assistant/page.tsx       # /assistant (Trợ lý AI, Weekly Review, YouTube & Ambient Mixer)
    │   ├── settings/page.tsx        # /settings (Hồ sơ, Ngân sách, Pomodoro, Export/Import)
    │   └── api/
    │       ├── auth/[...nextauth]/route.ts
    │       ├── auth/register/route.ts
    │       ├── health/route.ts      # DB connectivity healthcheck for Docker
    │       ├── today/route.ts
    │       ├── tasks/               # CRUD + recurring
    │       ├── habits/              # CRUD + daily check-in logs + streak stats
    │       ├── wellness/            # Daily mood, energy, water, sleep check-in
    │       ├── wallets/             # CRUD wallets + transfers
    │       ├── expenses/            # Transactions (income/expense) + monthly analytics
    │       ├── budgets/             # Monthly & category budgets
    │       ├── recurring/           # Recurring bills/income + "record this period"
    │       ├── savings/             # Savings goals + contribute
    │       ├── lunar/               # Solar<->Lunar, Auspicious, 24 Tiết khí + Lunar Events CRUD
    │       ├── subjects/            # Study subjects/courses CRUD
    │       ├── notes/               # Daily notes CRUD + PostgreSQL full-text search
    │       ├── flashcards/          # Decks, cards CRUD + SM-2 review endpoint
    │       ├── pomodoro/            # Session logging, stats + micro-goals
    │       ├── music/               # Saved personal YouTube playlists CRUD
    │       ├── assistant/           # Chat (tool-calling + fallback), history, weekly review
    │       └── export/route.ts      # JSON full backup / CSV monthly expenses
    ├── components/
    │   ├── layout/                  # AppShell, QuickExpenseModal, MiniStatusBar, ThemeToggle
    │   ├── ui/                      # Card, Button, Chip, Input, ProgressBar, Tabs, Modal, Icon
    │   ├── hub/                     # Hôm nay widgets
    │   ├── expenses/                # Finance sub-views & Recharts analytics
    │   ├── calendar/                # LunarSolarGrid, AuspiciousInspector, LunarEvents, HabitTracker
    │   ├── study/                   # DeepPomodoro, StudyNotebook, FlashcardReviewer, StudyAnalytics
    │   ├── assistant/               # AssistantChat, WeeklyReviewCard, YouTubePlayer, AmbientMixer
    │   └── settings/                # Profile, Preferences, DataExport
    ├── stores/
    │   ├── usePomodoroStore.ts
    │   └── useMusicStore.ts         # YouTube + Web Audio ambient layers
    ├── lib/
    │   ├── db/
    │   │   ├── index.ts             # pg.Pool + Drizzle singleton
    │   │   ├── schema.ts            # Full PostgreSQL schema (pg-core)
    │   │   └── seed.ts              # Idempotent seed for Demo user "Minh"
    │   ├── auth-helpers.ts          # requireUserId() for API routes
    │   ├── lunar/                   # Pure TS Vietnamese Lunar + Auspicious + Tiết khí engine
    │   ├── study/sm2.ts             # Spaced-repetition SM-2 scheduling algorithm
    │   ├── finance/analytics.ts     # Balance calculations, monthly rollups, CSV builder
    │   ├── assistant/               # Context builder, AI tools, Weekly review, Fallback
    │   ├── format.ts                # formatVND, dates (Asia/Ho_Chi_Minh), timer formatting
    │   └── validators.ts            # Zod schemas
    └── types/domain.ts
```

---

## 5. Key Engineering Mechanics

### 5.1 ACID Transactions for Finance
Whenever a user adds, edits, or deletes a transaction (`income` / `expense`) or contributes to a **Savings Goal**, the API handler MUST execute inside `await db.transaction(async (tx) => { ... })` so the transaction row and the corresponding `wallets.balance` update atomically.

### 5.2 PostgreSQL Full-Text Search for Study Notes
- `study_notes` uses PostgreSQL `ILIKE` / `to_tsvector('simple', title || ' ' || content)` with a GIN index so searching across hundreds of Vietnamese study notes and `#tags` stays sub-10ms.

### 5.3 Persistent Global Runtime (Pomodoro + Audio)
- `usePomodoroStore` tracks `targetEndTime` (epoch ms) to avoid browser background-tab timer throttling drift.
- `GlobalYouTubeMount` + `AmbientAudioEngine` live inside `AppShell` (`src/app/layout.tsx`) so music and ambient sounds play seamlessly across all routes.

### 5.4 Security & Multi-User Isolation
- Every single query in `/api/*` MUST filter by `eq(table.userId, userId)` where `userId` comes strictly from the verified Auth.js session (`requireUserId()`).
- Passwords hashed with `bcryptjs` (cost factor 12).
- Never trust `userId` from request body or query params.
- `GEMINI_API_KEY`, `AUTH_SECRET`, and `DATABASE_URL` remain strictly server-side.
