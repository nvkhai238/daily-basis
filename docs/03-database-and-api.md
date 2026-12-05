# Daily Basis — PostgreSQL Database Schema & REST API Contract (v2.0)

> **Database:** PostgreSQL 16 (`postgres:16-alpine` via Docker)  
> **ORM:** Drizzle ORM (`drizzle-orm/pg-core` + `pg`)  
> **Validation:** Zod (`src/lib/validators.ts`)  
> **Primary Keys:** `uuid().defaultRandom().primaryKey()`

---

## 1. Entity Relationship Diagram (PostgreSQL)

```mermaid
erDiagram
  users ||--o{ wallets : owns
  users ||--o{ transactions : owns
  users ||--o{ budgets : owns
  users ||--o{ recurring_transactions : owns
  users ||--o{ savings_goals : owns
  users ||--o{ schedule_tasks : owns
  users ||--o{ habits : owns
  habits ||--o{ habit_logs : tracks
  users ||--o{ daily_wellness : logs
  users ||--o{ lunar_events : saves
  users ||--o{ study_subjects : studies
  users ||--o{ study_notes : writes
  users ||--o{ flashcards : reviews
  users ||--o{ pomodoro_sessions : focuses
  users ||--o{ study_micro_goals : plans
  users ||--o{ music_playlists : saves
  users ||--o{ assistant_messages : chats
  users ||--o{ weekly_reviews : generates

  wallets ||--o{ transactions : holds
  study_subjects ||--o{ study_notes : categorizes
  study_subjects ||--o{ flashcards : groups
  study_subjects ||--o{ pomodoro_sessions : tracks
  schedule_tasks ||--o{ pomodoro_sessions : linked_to
```

---

## 2. PostgreSQL Table Definitions (`src/lib/db/schema.ts`)

All tables use `pgTable` from `drizzle-orm/pg-core`. Every user-owned table has `userId: uuid('user_id').notNull().references(() => users.id, { onDelete: 'cascade' })` and a composite index on `(userId, date)` or `(userId, createdAt)` where applicable.

### 2.1 Auth & User Preferences
- **`users`**:
  - `id` (`uuid`, PK)
  - `email` (`varchar(255)`, unique, not null)
  - `passwordHash` (`text`, nullable for OAuth)
  - `displayName` (`varchar(120)`, not null)
  - `avatarInitial` (`varchar(4)`, default `'M'`)
  - `dailyExpenseLimit` (`bigint({ mode: 'number' })`, default `300000`)
  - `monthlyExpenseLimit` (`bigint({ mode: 'number' })`, default `10000000`)
  - `dailyPomodoroTarget` (`integer`, default `4`)
  - `pomodoroFocusMinutes` (`integer`, default `25`)
  - `pomodoroShortBreakMinutes` (`integer`, default `5`)
  - `pomodoroLongBreakMinutes` (`integer`, default `15`)
  - `themePreference` (`varchar(16)`, default `'system'`) — `'light' | 'dark' | 'system'`
  - `createdAt`, `updatedAt` (`timestamp({ withTimezone: true }).defaultNow()`)

### 2.2 Personal Finance Suite
- **`wallets`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `name` (`varchar(80)`) — e.g., `'Tiền mặt'`, `'Ngân hàng'`, `'Ví MoMo'`
  - `type` (`varchar(24)`) — `'cash' | 'bank' | 'ewallet'`
  - `balance` (`bigint({ mode: 'number' })`, default `0`) — VND integer
  - `icon` (`varchar(40)`), `isDefault` (`boolean`, default `false`)
  - `createdAt` (`timestamptz`)
- **`transactions`** *(replaces simple expenses; supports both income & expense)*:
  - `id` (`uuid`, PK), `userId` (FK), `walletId` (FK → `wallets.id`, nullable on delete set null)
  - `type` (`varchar(16)`, not null, default `'expense'`) — `'expense' | 'income'`
  - `date` (`varchar(10)`, not null) — `YYYY-MM-DD`
  - `time` (`varchar(5)`, not null) — `HH:mm`
  - `description` (`varchar(240)`, not null)
  - `amount` (`bigint({ mode: 'number' })`, not null) — positive VND integer
  - `category` (`varchar(40)`, not null) — Expense: `'Ăn uống' | 'Di chuyển' | 'Học tập' | 'Đời sống' | 'Sức khỏe' | 'Khác'`; Income: `'Lương' | 'Thưởng' | 'Freelance' | 'Khác'`
  - `note` (`text`, nullable)
  - `createdAt` (`timestamptz`)
  - Index: `(userId, date)`
- **`budgets`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `month` (`varchar(7)`, not null) — `YYYY-MM`
  - `category` (`varchar(40)`, not null)
  - `limitAmount` (`bigint({ mode: 'number' })`, not null)
  - Unique constraint: `(userId, month, category)`
- **`recurring_transactions`**:
  - `id` (`uuid`, PK), `userId` (FK), `walletId` (FK)
  - `type` (`'expense' | 'income'`), `description`, `amount` (`bigint`), `category`
  - `frequency` (`varchar(16)`) — `'monthly' | 'weekly'`
  - `dayOfMonth` (`integer`, 1..31, nullable), `nextDueDate` (`varchar(10)` — `YYYY-MM-DD`)
  - `isActive` (`boolean`, default `true`)
- **`savings_goals`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `name` (`varchar(120)`), `targetAmount` (`bigint`), `currentAmount` (`bigint`, default `0`)
  - `targetDate` (`varchar(10)`, nullable), `icon` (`varchar(40)`), `createdAt` (`timestamptz`)

### 2.3 Schedule, Lunar Events, Habits & Wellness
- **`schedule_tasks`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `date` (`varchar(10)`, not null) — `YYYY-MM-DD`
  - `startTime` (`varchar(5)`, not null) — `HH:mm`
  - `endTime` (`varchar(5)`, nullable)
  - `title` (`varchar(240)`, not null)
  - `category` (`varchar(32)`, default `'Học tập'`)
  - `priority` (`varchar(16)`, default `'medium'`) — `'high' | 'medium' | 'low'`
  - `status` (`varchar(16)`, default `'todo'`) — `'todo' | 'in_progress' | 'done'`
  - `recurrence` (`varchar(16)`, default `'none'`) — `'none' | 'daily' | 'weekly'`
  - `sortOrder` (`integer`, default `0`), `createdAt` (`timestamptz`)
- **`lunar_events`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `title` (`varchar(160)`, not null) — e.g., `'Giỗ ông nội'`, `'Cúng Rằm hằng tháng'`
  - `lunarDay` (`integer`, 1..30), `lunarMonth` (`integer`, 1..12, nullable if every month like Rằm/Mùng 1)
  - `isRecurringYearly` (`boolean`, default `true`)
  - `note` (`text`, nullable)
- **`habits`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `name` (`varchar(120)`, not null) — e.g., `'Đọc sách 30 phút'`, `'Uống 2L nước'`
  - `icon` (`varchar(40)`, default `'check_circle'`)
  - `targetDaysPerWeek` (`integer`, default `7`)
  - `isArchived` (`boolean`, default `false`)
  - `createdAt` (`timestamptz`)
- **`habit_logs`**:
  - `id` (`uuid`, PK), `habitId` (FK → `habits.id` cascade), `userId` (FK)
  - `date` (`varchar(10)`, not null) — `YYYY-MM-DD`
  - `completed` (`boolean`, default `true`)
  - Unique constraint: `(habitId, date)`
- **`daily_wellness`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `date` (`varchar(10)`, not null) — `YYYY-MM-DD`
  - `mood` (`varchar(20)`) — `'great' | 'good' | 'neutral' | 'tired' | 'stressed'`
  - `energyLevel` (`integer`, 1..5, nullable)
  - `waterGlasses` (`integer`, default `0`)
  - `sleepHours` (`integer`, nullable — stored as tenths e.g. `75` = 7.5h, or `real`)
  - `reflection` (`text`, nullable)
  - Unique constraint: `(userId, date)`

### 2.4 Study & Knowledge OS
- **`study_subjects`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `name` (`varchar(100)`, not null) — e.g., `'IELTS 7.5'`, `'System Design'`
  - `color` (`varchar(24)`, default `'primary'`)
  - `targetHours` (`integer`, default `20`)
  - `createdAt` (`timestamptz`)
- **`study_notes`**:
  - `id` (`uuid`, PK), `userId` (FK), `subjectId` (FK → `study_subjects.id`, nullable)
  - `date` (`varchar(10)`, not null) — `YYYY-MM-DD`
  - `title` (`varchar(240)`, not null)
  - `content` (`text`, not null) — Markdown supported
  - `tags` (`jsonb().$type<string[]>()`, default `[]`)
  - `updatedAt` (`timestamptz`)
  - Unique constraint: `(userId, date)`
- **`flashcards`**:
  - `id` (`uuid`, PK), `userId` (FK), `subjectId` (FK → `study_subjects.id`, nullable)
  - `front` (`text`, not null), `back` (`text`, not null)
  - `tags` (`jsonb().$type<string[]>()`, default `[]`)
  - `easeFactor` (`real`, default `2.5`) — SM-2 algorithm
  - `intervalDays` (`integer`, default `0`)
  - `repetitions` (`integer`, default `0`)
  - `nextReviewAt` (`timestamptz`, defaultNow)
  - `createdAt` (`timestamptz`)
- **`pomodoro_sessions`**:
  - `id` (`uuid`, PK), `userId` (FK), `taskId` (FK, nullable), `subjectId` (FK, nullable)
  - `date` (`varchar(10)`, not null)
  - `mode` (`varchar(16)`, not null) — `'focus' | 'short_break' | 'long_break'`
  - `durationMinutes` (`integer`, not null)
  - `tag` (`varchar(60)`, nullable)
  - `completedAt` (`timestamptz`)
- **`study_micro_goals`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `date` (`varchar(10)`, not null), `title` (`varchar(200)`), `isDone` (`boolean`, default `false`), `sortOrder` (`integer`, default `0`)

### 2.5 AI Assistant, Weekly Review & Focus Music
- **`music_playlists`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `title` (`varchar(160)`), `channel` (`varchar(120)`), `youtubeId` (`varchar(32)`), `durationLabel` (`varchar(32)`), `icon` (`varchar(40)`), `createdAt` (`timestamptz`)
- **`assistant_messages`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `role` (`varchar(16)`) — `'user' | 'assistant'`
  - `content` (`text`, not null)
  - `actions` (`jsonb().$type<AssistantAction[]>()`, nullable)
  - `createdAt` (`timestamptz`)
- **`weekly_reviews`**:
  - `id` (`uuid`, PK), `userId` (FK)
  - `weekStart` (`varchar(10)`, not null) — Monday `YYYY-MM-DD`
  - `weekEnd` (`varchar(10)`, not null) — Sunday `YYYY-MM-DD`
  - `summaryMarkdown` (`text`, not null)
  - `metrics` (`jsonb()`, not null) — `{ totalSpent, totalIncome, tasksCompleted, habitRate, focusMinutes }`
  - `createdAt` (`timestamptz`)

---

## 3. REST API Contract Summary

All protected routes require an authenticated session (`401 Unauthorized` if missing) and validate bodies with Zod (`400 Validation Error`).

| Domain | Endpoints |
|---|---|
| **Health & Auth** | `GET /api/health`, `POST /api/auth/register`, `GET/POST /api/auth/[...nextauth]` |
| **Today Hub** | `GET /api/today?date=YYYY-MM-DD` (user, lunar + lunar events, tasks, habits + today logs, wellness, today's note, wallets, today expenses, pomodoro stats) |
| **Tasks** | `GET/POST /api/tasks`, `PATCH/DELETE /api/tasks/[id]` |
| **Habits & Wellness** | `GET/POST /api/habits`, `PATCH/DELETE /api/habits/[id]`, `POST /api/habits/[id]/toggle` (`{ date }`), `GET/PUT /api/wellness?date=YYYY-MM-DD` |
| **Finance** | `GET/POST /api/wallets`, `PATCH/DELETE /api/wallets/[id]`, `GET/POST /api/expenses` (income & expense + analytics), `PATCH/DELETE /api/expenses/[id]`, `GET/PUT /api/budgets`, `GET/POST/PATCH/DELETE /api/recurring`, `POST /api/recurring/[id]/record`, `GET/POST/PATCH/DELETE /api/savings`, `POST /api/savings/[id]/contribute` |
| **Lunar Calendar** | `GET /api/lunar?date=...` or `?year=YYYY&month=MM`, `GET/POST/DELETE /api/lunar/events` |
| **Study OS** | `GET/POST/PATCH/DELETE /api/subjects`, `GET /api/notes?q=...&tag=...&subjectId=...`, `GET/PUT/DELETE /api/notes/[date]`, `GET/POST/DELETE /api/flashcards`, `POST /api/flashcards/[id]/review` (`{ quality: 0|1|2|3 }`), `GET/POST /api/pomodoro`, `GET/POST/PATCH/DELETE /api/pomodoro/goals` |
| **Assistant & Music** | `GET/DELETE /api/assistant/history`, `POST /api/assistant/chat`, `GET/POST /api/assistant/weekly-review`, `GET/POST/DELETE /api/music/playlists` |
| **Settings & Export** | `GET/PATCH /api/settings`, `GET /api/export?format=json\|csv&month=YYYY-MM` |

---

## 4. Seed Data Specification (`src/lib/db/seed.ts`)

Idempotent seed (`npm run db:seed`) creates a ready-to-use demo account:
- **Email:** `minh@dailybasis.vn` / **Password:** `dailybasis123` (`displayName: "Minh"`)
- **3 Wallets:** `Tiền mặt (1.850.000₫)`, `Ngân hàng Vietcombank (18.400.000₫)`, `Ví MoMo (920.000₫)`
- **Transactions:** Matching Stitch sample items for today & yesterday + sample monthly salary & recurring bills (Tiền nhà, Internet) + 2 Savings Goals (`Quỹ dự phòng`, `Mua sách & khóa học`).
- **Schedule, Habits & Wellness:** 4 tasks today, 4 daily habits with realistic 7-day history, today's mood check-in, 2 sample Lunar Events (`Cúng Rằm hằng tháng`, `Tết Nguyên Đán`).
- **Study OS:** 3 subjects (`IELTS 7.5`, `UI Systems`, `Đọc sách`), 3 daily study notes, 5 sample IELTS/Design flashcards due today, 2 completed Pomodoro sessions + 3 micro-goals.
- **Music & Assistant:** 3 default YouTube focus playlists + 1 welcome conversation.
