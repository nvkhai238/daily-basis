CREATE TABLE task_series (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    recurrence VARCHAR(16) NOT NULL CHECK (recurrence IN ('daily', 'weekly', 'monthly')),
    start_date VARCHAR(10) NOT NULL,
    start_time VARCHAR(5) NOT NULL,
    end_time VARCHAR(5),
    title VARCHAR(240) NOT NULL,
    category VARCHAR(32) NOT NULL,
    priority VARCHAR(16) NOT NULL,
    -- Occurrences up to this date already exist, so a deleted day is never recreated.
    generated_until VARCHAR(10) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_task_series_user ON task_series(user_id, generated_until);
ALTER TABLE schedule_tasks ADD COLUMN series_id UUID REFERENCES task_series(id) ON DELETE SET NULL;
CREATE UNIQUE INDEX idx_schedule_tasks_series_date ON schedule_tasks(series_id, date);

CREATE TABLE wallet_transfers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    from_wallet_id UUID REFERENCES wallets(id) ON DELETE SET NULL,
    to_wallet_id UUID REFERENCES wallets(id) ON DELETE SET NULL,
    amount BIGINT NOT NULL CHECK (amount > 0),
    date VARCHAR(10) NOT NULL,
    note VARCHAR(240),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_wallet_transfers_user ON wallet_transfers(user_id, created_at DESC);

CREATE TABLE calendar_feeds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR(80) NOT NULL,
    url TEXT NOT NULL,
    last_synced_at TIMESTAMPTZ,
    last_error VARCHAR(240),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, url)
);
CREATE TABLE external_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    feed_id UUID NOT NULL REFERENCES calendar_feeds(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    location TEXT,
    date VARCHAR(10) NOT NULL,
    end_date VARCHAR(10) NOT NULL,
    start_time VARCHAR(5),
    end_time VARCHAR(5)
);
CREATE INDEX idx_external_events_user_date ON external_events(user_id, date);
CREATE INDEX idx_external_events_feed ON external_events(feed_id);

ALTER TABLE users ADD COLUMN calendar_token_hash VARCHAR(64) UNIQUE;
