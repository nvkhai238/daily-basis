CREATE TABLE bank_connections (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    wallet_id UUID NOT NULL REFERENCES wallets(id) ON DELETE CASCADE,
    provider VARCHAR(24) NOT NULL CHECK (provider IN ('sepay', 'casso', 'forwarder', 'csv')),
    bank_code VARCHAR(24) NOT NULL CHECK (bank_code IN ('VCB', 'TCB', 'MB', 'ACB', 'TPB', 'VPB', 'BIDV', 'VIB', 'MOMO', 'OTHER')),
    account_mask VARCHAR(32),
    webhook_secret_enc TEXT NOT NULL,
    auto_approve BOOLEAN NOT NULL DEFAULT FALSE,
    last_synced_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (id, user_id)
);
CREATE INDEX idx_bank_connections_user ON bank_connections(user_id, created_at DESC);

ALTER TABLE transactions
    ADD COLUMN source VARCHAR(24) NOT NULL DEFAULT 'manual' CHECK (source IN ('manual', 'sepay', 'casso', 'notification', 'csv_import')),
    ADD COLUMN external_tx_id VARCHAR(160),
    ADD COLUMN bank_connection_id UUID REFERENCES bank_connections(id) ON DELETE SET NULL;
CREATE UNIQUE INDEX idx_tx_user_external ON transactions(user_id, external_tx_id) WHERE external_tx_id IS NOT NULL;

CREATE TABLE pending_bank_transactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    bank_connection_id UUID NOT NULL REFERENCES bank_connections(id) ON DELETE CASCADE,
    wallet_id UUID NOT NULL REFERENCES wallets(id) ON DELETE CASCADE,
    external_tx_id VARCHAR(160) NOT NULL,
    tx_type VARCHAR(16) NOT NULL CHECK (tx_type IN ('expense', 'income')),
    amount BIGINT NOT NULL CHECK (amount > 0),
    tx_date VARCHAR(10) NOT NULL,
    tx_time VARCHAR(5) NOT NULL DEFAULT '00:00',
    raw_description TEXT NOT NULL,
    suggested_description VARCHAR(240) NOT NULL,
    suggested_category VARCHAR(40) NOT NULL DEFAULT 'Khác',
    confidence REAL NOT NULL DEFAULT 0.5 CHECK (confidence BETWEEN 0 AND 1),
    balance_after BIGINT,
    status VARCHAR(16) NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'ignored')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, external_tx_id)
);
CREATE INDEX idx_pending_bank_user_status ON pending_bank_transactions(user_id, status, created_at DESC);

CREATE TABLE categorization_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    keyword VARCHAR(120) NOT NULL,
    match_type VARCHAR(16) NOT NULL DEFAULT 'contains' CHECK (match_type IN ('contains', 'regex')),
    target_category VARCHAR(40) NOT NULL,
    clean_description VARCHAR(120),
    priority INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_categorization_rules_user_priority ON categorization_rules(user_id, priority DESC);
