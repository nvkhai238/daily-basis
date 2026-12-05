# Daily Basis — System Architecture & Infrastructure (ADR v3.0 — Rust BE + Next.js FE)

> **Status:** Approved for Full-Featured Personal Life OS  
> **Backend:** Rust (Axum 0.8 + Tokio + SQLx 0.8 + PostgreSQL 16)  
> **Frontend:** Next.js 15+ (App Router) + TypeScript + Tailwind CSS + Zustand  
> **Infrastructure:** Docker + Docker Compose

---

## 1. Tech Stack & Architecture Decision Record (ADR-001)

| Layer | Technology | Rationale |
|---|---|---|
| **Backend Framework** | **Rust + Axum 0.8 + Tokio** | Blazing-fast, memory-safe, strongly typed async REST API. Ergonomic extractors (`State`, `Json`, `Query`, custom `AuthUser`), `tower-http` middleware (CORS, tracing, compression), and tiny Docker runtime footprint. |
| **Database & Driver** | **PostgreSQL 16 + SQLx 0.8 (`postgres`, `migrate`)** | Production-grade relational DB with ACID transactions (`pool.begin().await?` for wallet/savings consistency), `UUID`, `BIGINT` (VND), `JSONB`, and native Full-Text Search. Uses runtime `sqlx::query_as` so offline builds & Docker builds work cleanly without a live DB at compile time. |
| **Authentication** | **Argon2 (`argon2`) + JWT (`jsonwebtoken`)** | Password hashing with Argon2id; signed JWT stored in `HttpOnly; SameSite=Lax` cookie (`daily_basis_token`) AND accepted via `Authorization: Bearer <token>`. |
| **Domain Engines (Rust)** | **`backend/src/domain/lunar.rs` & `sm2.rs`** | Pure Rust Vietnamese Lunar Calendar (Ho Ngoc Duc UTC+7, Can Chi, Hoàng Đạo, 24 Tiết khí) and SM-2 Spaced Repetition — zero external API dependency, microsecond latency, unit-tested via `cargo test`. |
| **AI Assistant (Rust)** | **`reqwest` → Gemini REST API + Local Fallback** | Rust service gathers live PostgreSQL context, calls Gemini Flash (`gemini-2.5-flash`) with structured tool execution (`create_expense`, `create_task`, `check_habit`, `create_flashcard`, `play_music`), and falls back seamlessly to a grounded local Vietnamese responder when `GEMINI_API_KEY` is unset. |
| **Frontend Framework** | **Next.js 15+ (App Router, `standalone`) + TypeScript (`strict`)** | Pure UI layer with persistent `AppShell` (keeps Pomodoro & YouTube/Ambient audio alive across routes), `next/font/google` (`Fraunces`, `Geologica`, `Azeret Mono`), and `rewrites()` proxying `/api/*` → Rust backend (`http://backend:8080/api/*`). |
| **Styling & Charts** | **Tailwind CSS + Recharts** | 1:1 Stitch **Calm Teal & Cushion** token mapping (Light & Dark CSS variables) + clean financial/study analytics charts. |
| **Client Runtime State** | **Zustand** | Drift-free Pomodoro countdown (`targetEndTime`), Focus Mode, YouTube IFrame Player & Web Audio Ambient Mixer. |
| **Containerization** | **Docker + Docker Compose** | Reproducible 3-service stack (`db` PostgreSQL 16 + `backend` Rust Axum + `frontend` Next.js standalone) + optional `adminer` profile. |

---

## 2. System Architecture Diagram

```mermaid
flowchart TB
  subgraph Browser["Client Browser"]
    Shell["Next.js Persistent AppShell (TopNav, Mobile BottomNav, MiniStatusBar, QuickExpenseModal)"]
    Players["GlobalRuntimeController (Pomodoro + YouTube IFrame + Web Audio Ambient)"]
    Zustand["Zustand Stores (usePomodoroStore, useMusicStore)"]
    Pages["Pages: / | /expenses | /calendar | /study | /assistant | /settings | /auth/*"]
  end

  subgraph Docker["Docker Compose Network (daily-basis-net)"]
    subgraph FE["Container: frontend (Next.js 15 Standalone · Port 3000)"]
      Proxy["Next.js App Router + /api/* Rewrite Proxy"]
    end

    subgraph BE["Container: backend (Rust Axum · Port 8080)"]
      Router["Axum Router (/api/health, /api/auth/*, /api/*)"]
      AuthExt["AuthUser JWT Extractor + Argon2"]
      Handlers["Route Handlers & Services"]
      Domain["Pure Rust Engines: Lunar Almanac + SM-2 + Finance ACID TX + AI Agent"]
      Pool["SQLx PgPool + Auto Migrations"]
    end

    subgraph DB["Container: db (PostgreSQL 16 Alpine · Port 5432)"]
      PG[("PostgreSQL 16 + pgdata volume")]
    end
  end

  subgraph External["External Services (Optional)"]
    Gemini["Google Gemini REST API (GEMINI_API_KEY)"]
    YT["YouTube IFrame Player API"]
  end

  Pages <--> Zustand
  Shell <--> Zustand
  Players <--> Zustand
  Players <--> YT
  Browser <--> Proxy
  Proxy <--> Router
  Router --> AuthExt --> Handlers --> Domain --> Pool <--> PG
  Domain -.-> Gemini
```

---

## 3. Monorepo Directory Structure

```text
daily-basis/
├── AGENTS.md
├── README.md
├── docker-compose.yml               # db (Postgres 16) + backend (Rust) + frontend (Next.js) + adminer
├── .env.example
├── docs/
├── stitch_tr_l_i_s_ng_s/            # Visual references (read-only)
├── backend/                         # Rust (Axum + Tokio + SQLx)
│   ├── Cargo.toml
│   ├── Dockerfile                   # Multi-stage rust:1.85-slim -> debian:bookworm-slim
│   ├── .dockerignore
│   ├── migrations/                  # SQLx ordered SQL migrations (0001_init.sql, ...)
│   └── src/
│       ├── main.rs                  # Server bootstrap, PgPool, auto-migrate, Axum router
│       ├── lib.rs                   # Exported modules for integration/unit tests
│       ├── bin/
│       │   └── seed.rs              # Idempotent Demo seed (minh@dailybasis.vn / dailybasis123)
│       ├── config.rs                # Env config (DATABASE_URL, JWT_SECRET, PORT, GEMINI_API_KEY)
│       ├── error.rs                 # AppError -> structured JSON HTTP responses
│       ├── state.rs                 # AppState { db: PgPool, config: AppConfig, http: reqwest::Client }
│       ├── auth/
│       │   ├── mod.rs               # Password hashing (Argon2), JWT sign/verify
│       │   └── extractor.rs         # AuthUser Axum FromRequestParts extractor
│       ├── domain/
│       │   ├── mod.rs
│       │   ├── lunar.rs             # Vietnamese Solar<->Lunar, Can Chi, Hoàng Đạo, 24 Tiết khí
│       │   └── sm2.rs               # Spaced Repetition SM-2 algorithm
│       ├── models/                  # Serde + SQLx FromRow structs per domain
│       ├── routes/                  # Axum route modules:
│       │   ├── mod.rs
│       │   ├── health.rs
│       │   ├── auth.rs              # register, login, logout, me
│       │   ├── today.rs             # Aggregated /api/today
│       │   ├── tasks.rs
│       │   ├── habits.rs
│       │   ├── wellness.rs
│       │   ├── finance.rs           # wallets, transactions (ACID), budgets, recurring, savings
│       │   ├── lunar.rs             # lunar info + lunar_events CRUD
│       │   ├── study.rs             # subjects, notes (FTS), flashcards (SM-2), pomodoro, micro-goals
│       │   ├── assistant.rs         # chat, history, weekly-review
│       │   ├── music.rs             # saved playlists CRUD
│       │   └── settings.rs          # user settings + JSON/CSV export
│       └── services/
│           └── assistant.rs         # Context snapshot, Gemini REST tool-calling, Vietnamese fallback
└── frontend/                        # Next.js 15+ (App Router + TypeScript + Tailwind)
    ├── package.json
    ├── Dockerfile                   # Multi-stage node:22-alpine standalone
    ├── .dockerignore
    ├── next.config.ts               # output: 'standalone' + rewrites /api/* -> Rust backend
    ├── tailwind.config.ts
    ├── tsconfig.json
    └── src/
        ├── app/
        │   ├── layout.tsx           # Fonts, Theme, AuthProvider, Persistent AppShell
        │   ├── globals.css          # Calm Teal & Cushion Light/Dark CSS variables
        │   ├── page.tsx             # / (Hôm nay)
        │   ├── auth/login/page.tsx
        │   ├── auth/register/page.tsx
        │   ├── expenses/page.tsx    # /expenses (Tài chính Suite)
        │   ├── calendar/page.tsx    # /calendar (Lịch, Âm lịch & Thói quen)
        │   ├── study/page.tsx       # /study (Góc học tập OS)
        │   ├── assistant/page.tsx   # /assistant (Trợ lý AI & Nhạc)
        │   └── settings/page.tsx    # /settings (Cài đặt & Export)
        ├── components/
        │   ├── layout/              # AppShell, QuickExpenseModal, MiniStatusBar, ThemeToggle
        │   ├── ui/                  # Card, Button, Chip, Input, Select, ProgressBar, Tabs, Modal, Icon
        │   ├── hub/
        │   ├── expenses/
        │   ├── calendar/
        │   ├── study/
        │   ├── assistant/
        │   └── settings/
        ├── stores/
        │   ├── usePomodoroStore.ts
        │   └── useMusicStore.ts
        ├── lib/
        │   ├── api.ts               # Typed fetch wrapper for /api/* (handles 401 redirect + JSON errors)
        │   └── format.ts            # formatVND, formatVietnameseDate, formatTimer, getTodayISODate
        └── types/domain.ts          # TypeScript interfaces matching Rust Serde JSON payloads
```

---

## 4. Developer & Deployment Workflows

### Fast Local Dev
```bash
# 1. Start PostgreSQL 16 in Docker
docker compose up -d db

# 2. Run Rust Backend (auto-runs SQLx migrations) + Seed
cd backend
cargo run --bin seed
cargo run

# 3. Run Next.js Frontend (proxies /api/* -> http://localhost:8080/api/*)
cd frontend
npm install && npm run dev
```

### Full Containerized Production Run
```bash
docker compose up --build -d
# Frontend: http://localhost:3000
# Rust Backend: http://localhost:8080/api/health
# Optional Adminer: docker compose --profile tools up -d (http://localhost:8081)
```
