# Daily Basis — PostgreSQL Schema & Rust REST API Contract (v3.0)

> **Database:** PostgreSQL 16 (`postgres:16-alpine` via Docker)  
> **Migrations:** SQLx SQL files in `backend/migrations/0001_init.sql`  
> **Backend:** Rust Axum (`backend/src/routes/`)  
> **JSON Naming Convention:** `camelCase` (`#[serde(rename_all = "camelCase")]`) across all API requests & responses so Rust structs map cleanly to TypeScript interfaces.

---

## 1. PostgreSQL Schema (`backend/migrations/0001_init.sql`)

Use `CREATE EXTENSION IF NOT EXISTS "pgcrypto";` (for `gen_random_uuid()`). All user-owned tables include `user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE` and appropriate indexes.

### 1.1 Auth & User Preferences
- **`users`**:
  - `id UUID PRIMARY KEY DEFAULT gen_random_uuid()`
  - `email VARCHAR(255) NOT NULL UNIQUE`
  - `password_hash TEXT NOT NULL` (Argon2id)
  - `display_name VARCHAR(120) NOT NULL`
  - `avatar_initial VARCHAR(4) NOT NULL DEFAULT 'M'`
  - `daily_expense_limit BIGINT NOT NULL DEFAULT 300000`
  - `monthly_expense_limit BIGINT NOT NULL DEFAULT 10000000`
  - `daily_pomodoro_target INT NOT NULL DEFAULT 4`
  - `pomodoro_focus_minutes INT NOT NULL DEFAULT 25`
  - `pomodoro_short_break_minutes INT NOT NULL DEFAULT 5`
  - `pomodoro_long_break_minutes INT NOT NULL DEFAULT 15`
  - `theme_preference VARCHAR(16) NOT NULL DEFAULT 'system'`
  - `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - `updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`

### 1.2 Personal Finance Suite
- **`wallets`**: `id UUID PK`, `user_id UUID FK`, `name VARCHAR(80)`, `type VARCHAR(24)` (`cash|bank|ewallet`), `balance BIGINT NOT NULL DEFAULT 0`, `icon VARCHAR(40)`, `is_default BOOLEAN NOT NULL DEFAULT FALSE`, `created_at TIMESTAMPTZ`
- **`transactions`**: `id UUID PK`, `user_id UUID FK`, `wallet_id UUID REFERENCES wallets(id) ON DELETE SET NULL`, `type VARCHAR(16)` (`expense|income`), `date VARCHAR(10)` (`YYYY-MM-DD`), `time VARCHAR(5)` (`HH:mm`), `description VARCHAR(240)`, `amount BIGINT NOT NULL CHECK (amount > 0)`, `category VARCHAR(40)`, `note TEXT`, `created_at TIMESTAMPTZ`. Index: `(user_id, date)`.
- **`budgets`**: `id UUID PK`, `user_id UUID FK`, `month VARCHAR(7)` (`YYYY-MM`), `category VARCHAR(40)`, `limit_amount BIGINT NOT NULL CHECK (limit_amount >= 0)`. Unique: `(user_id, month, category)`.
- **`recurring_transactions`**: `id UUID PK`, `user_id UUID FK`, `wallet_id UUID FK`, `type VARCHAR(16)`, `description VARCHAR(240)`, `amount BIGINT`, `category VARCHAR(40)`, `frequency VARCHAR(16)` (`monthly|weekly`), `day_of_month INT`, `next_due_date VARCHAR(10)`, `is_active BOOLEAN DEFAULT TRUE`.
- **`savings_goals`**: `id UUID PK`, `user_id UUID FK`, `name VARCHAR(120)`, `target_amount BIGINT`, `current_amount BIGINT DEFAULT 0`, `target_date VARCHAR(10)`, `icon VARCHAR(40)`, `created_at TIMESTAMPTZ`.

- **`wallet_transfers`**: `id UUID PK`, `user_id UUID FK`, `from_wallet_id UUID FK`, `to_wallet_id UUID FK` (both `ON DELETE SET NULL`), `amount BIGINT`, `date VARCHAR(10)`, `note VARCHAR(240)`, `created_at TIMESTAMPTZ`. Kept outside `transactions` so transfers never count as income or spending.

### 1.3 Schedule, Lunar Events, Habits & Wellness
- **`schedule_tasks`**: `id UUID PK`, `user_id UUID FK`, `date VARCHAR(10)`, `start_time VARCHAR(5)`, `end_time VARCHAR(5)`, `title VARCHAR(240)`, `category VARCHAR(32) DEFAULT 'Học tập'`, `priority VARCHAR(16) DEFAULT 'medium'`, `status VARCHAR(16) DEFAULT 'todo'`, `recurrence VARCHAR(16) DEFAULT 'none'`, `sort_order INT DEFAULT 0`, `created_at TIMESTAMPTZ`. Index: `(user_id, date)`.
- **`task_series`**: template of a repeating task: `recurrence` (`daily|weekly|monthly`), `start_date`, times, title, category, priority, `generated_until VARCHAR(10)`. Occurrences are ordinary `schedule_tasks` rows (`series_id`), created on read up to the requested date (at most 366 days ahead). A deleted day is never recreated.
- **`calendar_feeds`**: `id UUID PK`, `user_id UUID FK`, `name VARCHAR(80)`, `url TEXT`, `last_synced_at TIMESTAMPTZ`, `last_error VARCHAR(240)`. Unique: `(user_id, url)`. Refreshed every 30 minutes.
- **`external_events`**: read-only occurrences expanded from a feed: `feed_id UUID FK`, `title`, `location`, `date`, `end_date`, `start_time`, `end_time` (times are null for all-day events).
- **`users.calendar_token_hash`**: SHA-256 of the secret in the published iCal link.
- **`lunar_events`**: `id UUID PK`, `user_id UUID FK`, `title VARCHAR(160)`, `lunar_day INT NOT NULL CHECK (lunar_day BETWEEN 1 AND 30)`, `lunar_month INT CHECK (lunar_month BETWEEN 1 AND 12)`, `is_recurring_yearly BOOLEAN DEFAULT TRUE`, `note TEXT`.
- **`habits`**: `id UUID PK`, `user_id UUID FK`, `name VARCHAR(120)`, `icon VARCHAR(40) DEFAULT 'check_circle'`, `target_days_per_week INT DEFAULT 7`, `is_archived BOOLEAN DEFAULT FALSE`, `created_at TIMESTAMPTZ`.
- **`habit_logs`**: `id UUID PK`, `habit_id UUID REFERENCES habits(id) ON DELETE CASCADE`, `user_id UUID FK`, `date VARCHAR(10)`, `completed BOOLEAN DEFAULT TRUE`. Unique: `(habit_id, date)`.
- **`daily_wellness`**: `id UUID PK`, `user_id UUID FK`, `date VARCHAR(10)`, `mood VARCHAR(20)`, `energy_level INT`, `water_glasses INT DEFAULT 0`, `sleep_hours REAL`, `reflection TEXT`. Unique: `(user_id, date)`.

### 1.4 Study & Knowledge OS
- **`study_subjects`**: `id UUID PK`, `user_id UUID FK`, `name VARCHAR(100)`, `color VARCHAR(24) DEFAULT 'primary'`, `target_hours INT DEFAULT 20`, `created_at TIMESTAMPTZ`.
- **`study_notes`**: `id UUID PK`, `user_id UUID FK`, `subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL`, `date VARCHAR(10)`, `title VARCHAR(240)`, `content TEXT`, `tags JSONB NOT NULL DEFAULT '[]'::jsonb`, `updated_at TIMESTAMPTZ`. Unique: `(user_id, date)`. GIN index on `to_tsvector('simple', coalesce(title,'') || ' ' || coalesce(content,''))`.
- **`flashcards`**: `id UUID PK`, `user_id UUID FK`, `subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL`, `front TEXT`, `back TEXT`, `tags JSONB NOT NULL DEFAULT '[]'::jsonb`, `ease_factor REAL NOT NULL DEFAULT 2.5`, `interval_days INT NOT NULL DEFAULT 0`, `repetitions INT NOT NULL DEFAULT 0`, `next_review_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`, `created_at TIMESTAMPTZ`.
- **`pomodoro_sessions`**: `id UUID PK`, `user_id UUID FK`, `task_id UUID REFERENCES schedule_tasks(id) ON DELETE SET NULL`, `subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL`, `date VARCHAR(10)`, `mode VARCHAR(16)`, `duration_minutes INT`, `tag VARCHAR(60)`, `completed_at TIMESTAMPTZ`.
- **`study_micro_goals`**: `id UUID PK`, `user_id UUID FK`, `date VARCHAR(10)`, `title VARCHAR(200)`, `is_done BOOLEAN DEFAULT FALSE`, `sort_order INT DEFAULT 0`.

### 1.5 AI Assistant, Weekly Review & Music
- **`music_playlists`**: `id UUID PK`, `user_id UUID FK`, `title VARCHAR(160)`, `channel VARCHAR(120)`, `youtube_id VARCHAR(32)`, `duration_label VARCHAR(32)`, `icon VARCHAR(40)`, `created_at TIMESTAMPTZ`.
- **`assistant_messages`**: `id UUID PK`, `user_id UUID FK`, `role VARCHAR(16)`, `content TEXT`, `actions JSONB`, `created_at TIMESTAMPTZ`.
- **`weekly_reviews`**: `id UUID PK`, `user_id UUID FK`, `week_start VARCHAR(10)`, `week_end VARCHAR(10)`, `summary_markdown TEXT`, `metrics JSONB`, `created_at TIMESTAMPTZ`.

---

## 2. REST API Contract (Rust Axum — `/api/*`)

All errors return JSON:
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Số tiền phải lớn hơn 0"
  }
}
```

### Auth & Health
- `GET /api/health` → `{ "status": "ok", "database": "connected" }`
- `POST /api/auth/register` (`{ email, password, displayName }`) → sets `HttpOnly` JWT cookie + `{ user, token }`
- `POST /api/auth/login` (`{ email, password }`) → sets `HttpOnly` JWT cookie + `{ user, token }`
- `POST /api/auth/logout` → clears cookie
- `GET /api/auth/me` → returns current `user` (or `401`)

### Protected Endpoints (Require `AuthUser` JWT)
| Domain | Endpoints |
|---|---|
| **Today Hub** | `GET /api/today?date=YYYY-MM-DD` |
| **Tasks** | `GET/POST /api/tasks`, `PATCH/DELETE /api/tasks/:id` (`?scope=future` ends a repeating task from that day on) |
| **Agenda** | `GET /api/agenda?date=YYYY-MM-DD` (open tasks, linked events, bills, savings deadlines, lunar events) |
| **Calendar links** | `GET/POST /api/calendar/feeds`, `DELETE /api/calendar/feeds/:id`, `POST /api/calendar/feeds/:id/sync`, `GET/POST/DELETE /api/calendar/share`. Public, no JWT: `GET /api/calendar/public/:token.ics` |
| **Wallet transfers (ACID TX)** | `GET/POST /api/transfers`, `DELETE /api/transfers/:id` (undo) |
| **Habits & Wellness** | `GET/POST /api/habits`, `PATCH/DELETE /api/habits/:id`, `POST /api/habits/:id/toggle`, `GET/PUT /api/wellness?date=YYYY-MM-DD` |
| **Finance (ACID TX)** | `GET/POST /api/wallets`, `PATCH/DELETE /api/wallets/:id`, `GET/POST /api/expenses`, `PATCH/DELETE /api/expenses/:id`, `GET/PUT /api/budgets`, `GET/POST/PATCH/DELETE /api/recurring`, `POST /api/recurring/:id/record`, `GET/POST/PATCH/DELETE /api/savings`, `POST /api/savings/:id/contribute` |
| **Lunar Calendar** | `GET /api/lunar?date=...` or `?year=YYYY&month=MM`, `GET/POST/DELETE /api/lunar/events` |
| **Study OS** | `GET/POST/PATCH/DELETE /api/subjects`, `GET /api/notes?q=&tag=&subjectId=`, `GET/PUT/DELETE /api/notes/:date`, `GET/POST/DELETE /api/flashcards`, `POST /api/flashcards/:id/review`, `GET/POST /api/pomodoro`, `GET/POST/PATCH/DELETE /api/pomodoro/goals` |
| **Assistant & Music** | `GET/DELETE /api/assistant/history`, `POST /api/assistant/chat`, `GET/POST /api/assistant/weekly-review`, `GET/POST/DELETE /api/music/playlists` |
| **Settings & Export** | `GET/PATCH /api/settings`, `GET /api/export?format=json\|csv&month=YYYY-MM` |

---

## 3. Idempotent Demo Seed (`backend/src/bin/seed.rs`)
Running `cargo run --bin seed` creates (if not already present):
- **Demo User:** `minh@dailybasis.vn` / `dailybasis123` (`displayName: "Minh"`)
- **3 Wallets:** `Tiền mặt (1.850.000₫)`, `Ngân hàng Vietcombank (18.400.000₫)`, `Ví MoMo (920.000₫)`
- **Transactions, Budgets, Recurring Bills, Savings Goals** matching Stitch sample data for today & yesterday.
- **4 Tasks today, 4 Habits with 7-day logs, Today's Wellness check-in, 2 Lunar Events.**
- **3 Study Subjects, 3 Daily Study Notes, 5 Flashcards due today, 2 Pomodoro sessions, 3 Micro-goals.**
- **3 Curated YouTube Playlists + 1 Welcome Assistant Exchange.**
