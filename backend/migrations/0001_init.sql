CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE users (
 id UUID PRIMARY KEY DEFAULT gen_random_uuid(), email VARCHAR(255) NOT NULL UNIQUE,
 password_hash TEXT NOT NULL, display_name VARCHAR(120) NOT NULL, avatar_initial VARCHAR(4) NOT NULL DEFAULT 'M',
 daily_expense_limit BIGINT NOT NULL DEFAULT 300000, monthly_expense_limit BIGINT NOT NULL DEFAULT 10000000,
 daily_pomodoro_target INT NOT NULL DEFAULT 4, pomodoro_focus_minutes INT NOT NULL DEFAULT 25,
 pomodoro_short_break_minutes INT NOT NULL DEFAULT 5, pomodoro_long_break_minutes INT NOT NULL DEFAULT 15,
 theme_preference VARCHAR(16) NOT NULL DEFAULT 'system', created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE wallets (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, name VARCHAR(80) NOT NULL, type VARCHAR(24) NOT NULL CHECK (type IN ('cash','bank','ewallet')), balance BIGINT NOT NULL DEFAULT 0, icon VARCHAR(40), is_default BOOLEAN NOT NULL DEFAULT FALSE, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE transactions (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, wallet_id UUID REFERENCES wallets(id) ON DELETE SET NULL, type VARCHAR(16) NOT NULL CHECK (type IN ('expense','income')), date VARCHAR(10) NOT NULL, time VARCHAR(5) NOT NULL, description VARCHAR(240) NOT NULL, amount BIGINT NOT NULL CHECK (amount > 0), category VARCHAR(40) NOT NULL, note TEXT, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE INDEX idx_transactions_user_date ON transactions(user_id, date);
CREATE TABLE budgets (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, month VARCHAR(7) NOT NULL, category VARCHAR(40) NOT NULL, limit_amount BIGINT NOT NULL CHECK (limit_amount >= 0), UNIQUE(user_id, month, category));
CREATE TABLE recurring_transactions (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, wallet_id UUID REFERENCES wallets(id) ON DELETE SET NULL, type VARCHAR(16) NOT NULL, description VARCHAR(240) NOT NULL, amount BIGINT NOT NULL CHECK (amount > 0), category VARCHAR(40) NOT NULL, frequency VARCHAR(16) NOT NULL CHECK (frequency IN ('monthly','weekly')), day_of_month INT, next_due_date VARCHAR(10) NOT NULL, is_active BOOLEAN NOT NULL DEFAULT TRUE);
CREATE TABLE savings_goals (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, name VARCHAR(120) NOT NULL, target_amount BIGINT NOT NULL CHECK (target_amount > 0), current_amount BIGINT NOT NULL DEFAULT 0 CHECK (current_amount >= 0), target_date VARCHAR(10), icon VARCHAR(40), created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE schedule_tasks (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, date VARCHAR(10) NOT NULL, start_time VARCHAR(5) NOT NULL, end_time VARCHAR(5), title VARCHAR(240) NOT NULL, category VARCHAR(32) NOT NULL DEFAULT 'Học tập', priority VARCHAR(16) NOT NULL DEFAULT 'medium', status VARCHAR(16) NOT NULL DEFAULT 'todo', recurrence VARCHAR(16) NOT NULL DEFAULT 'none', sort_order INT NOT NULL DEFAULT 0, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE INDEX idx_schedule_tasks_user_date ON schedule_tasks(user_id, date);
CREATE TABLE lunar_events (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, title VARCHAR(160) NOT NULL, lunar_day INT NOT NULL CHECK (lunar_day BETWEEN 1 AND 30), lunar_month INT CHECK (lunar_month BETWEEN 1 AND 12), is_recurring_yearly BOOLEAN NOT NULL DEFAULT TRUE, note TEXT);
CREATE TABLE habits (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, name VARCHAR(120) NOT NULL, icon VARCHAR(40) NOT NULL DEFAULT 'check_circle', target_days_per_week INT NOT NULL DEFAULT 7 CHECK(target_days_per_week BETWEEN 1 AND 7), is_archived BOOLEAN NOT NULL DEFAULT FALSE, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE habit_logs (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), habit_id UUID NOT NULL REFERENCES habits(id) ON DELETE CASCADE, user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, date VARCHAR(10) NOT NULL, completed BOOLEAN NOT NULL DEFAULT TRUE, UNIQUE(habit_id, date));
CREATE TABLE daily_wellness (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, date VARCHAR(10) NOT NULL, mood VARCHAR(20) NOT NULL, energy_level INT, water_glasses INT NOT NULL DEFAULT 0, sleep_hours REAL, reflection TEXT, UNIQUE(user_id, date));
CREATE TABLE study_subjects (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, name VARCHAR(100) NOT NULL, color VARCHAR(24) NOT NULL DEFAULT 'primary', target_hours INT NOT NULL DEFAULT 20, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE study_notes (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL, date VARCHAR(10) NOT NULL, title VARCHAR(240) NOT NULL, content TEXT NOT NULL DEFAULT '', tags JSONB NOT NULL DEFAULT '[]'::jsonb, updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), UNIQUE(user_id, date));
CREATE INDEX idx_study_notes_search ON study_notes USING GIN(to_tsvector('simple', coalesce(title,'') || ' ' || coalesce(content,'')));
CREATE TABLE flashcards (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL, front TEXT NOT NULL, back TEXT NOT NULL, tags JSONB NOT NULL DEFAULT '[]'::jsonb, ease_factor REAL NOT NULL DEFAULT 2.5, interval_days INT NOT NULL DEFAULT 0, repetitions INT NOT NULL DEFAULT 0, next_review_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE pomodoro_sessions (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, task_id UUID REFERENCES schedule_tasks(id) ON DELETE SET NULL, subject_id UUID REFERENCES study_subjects(id) ON DELETE SET NULL, date VARCHAR(10) NOT NULL, mode VARCHAR(16) NOT NULL, duration_minutes INT NOT NULL, tag VARCHAR(60), completed_at TIMESTAMPTZ);
CREATE TABLE study_micro_goals (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, date VARCHAR(10) NOT NULL, title VARCHAR(200) NOT NULL, is_done BOOLEAN NOT NULL DEFAULT FALSE, sort_order INT NOT NULL DEFAULT 0);
CREATE TABLE music_playlists (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, title VARCHAR(160) NOT NULL, channel VARCHAR(120) NOT NULL, youtube_id VARCHAR(32) NOT NULL, duration_label VARCHAR(32) NOT NULL DEFAULT '', icon VARCHAR(40) NOT NULL DEFAULT 'music_note', created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE assistant_messages (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, role VARCHAR(16) NOT NULL, content TEXT NOT NULL, actions JSONB NOT NULL DEFAULT '[]'::jsonb, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());
CREATE TABLE weekly_reviews (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE, week_start VARCHAR(10) NOT NULL, week_end VARCHAR(10) NOT NULL, summary_markdown TEXT NOT NULL, metrics JSONB NOT NULL DEFAULT '{}'::jsonb, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW());

CREATE INDEX idx_wallets_user ON wallets(user_id);
CREATE INDEX idx_budgets_user_month ON budgets(user_id, month);
CREATE INDEX idx_recurring_user ON recurring_transactions(user_id);
CREATE INDEX idx_savings_user ON savings_goals(user_id);
CREATE INDEX idx_lunar_events_user ON lunar_events(user_id);
CREATE INDEX idx_habits_user ON habits(user_id);
CREATE INDEX idx_habit_logs_user_date ON habit_logs(user_id, date);
CREATE INDEX idx_wellness_user_date ON daily_wellness(user_id, date);
CREATE INDEX idx_subjects_user ON study_subjects(user_id);
CREATE INDEX idx_flashcards_due ON flashcards(user_id, next_review_at);
CREATE INDEX idx_pomodoro_user_date ON pomodoro_sessions(user_id, date);
CREATE INDEX idx_micro_goals_user_date ON study_micro_goals(user_id, date);
CREATE INDEX idx_playlists_user ON music_playlists(user_id);
CREATE INDEX idx_assistant_messages_user_date ON assistant_messages(user_id, created_at);
CREATE INDEX idx_weekly_reviews_user_week ON weekly_reviews(user_id, week_start);
