-- sdkwork:migration
-- id: 0009_partner_agreement_deposit
-- engine: postgres
-- module: sdkwork-partner
-- purpose: P3 franchisee agreements and deposit ledger. Agreements are
--   soft-deleted and a partner may have only one ACTIVE agreement at a time.
--   Deposit entries are append-only (refunds/adjustments instead of deletes)
--   and carry PENDING/SETTLED status plus a credit/debit direction.
-- reversible: true
-- rollback: down-migration 0008_partner_agreement_deposit.down.sql
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS partner_agreement (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(64) NOT NULL UNIQUE,
    tenant_id BIGINT NOT NULL DEFAULT 0,
    organization_id BIGINT NOT NULL DEFAULT 0,
    partner_id BIGINT NOT NULL,
    agreement_no VARCHAR(64) NOT NULL,
    title VARCHAR(256) NOT NULL DEFAULT '',
    start_date DATE NOT NULL,
    end_date DATE,
    signed_at TIMESTAMPTZ,
    file_url VARCHAR(1024) NOT NULL DEFAULT '',
    status VARCHAR(16) NOT NULL DEFAULT 'DRAFT',
    remark VARCHAR(1024) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMPTZ,
    deleted_by BIGINT
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_partner_agreement_no
    ON partner_agreement (tenant_id, organization_id, agreement_no)
    WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uk_partner_agreement_active
    ON partner_agreement (tenant_id, organization_id, partner_id)
    WHERE deleted_at IS NULL AND status = 'ACTIVE';
CREATE INDEX IF NOT EXISTS idx_partner_agreement_partner
    ON partner_agreement (tenant_id, organization_id, partner_id, status, start_date);

CREATE TABLE IF NOT EXISTS partner_deposit_ledger (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(64) NOT NULL UNIQUE,
    tenant_id BIGINT NOT NULL DEFAULT 0,
    organization_id BIGINT NOT NULL DEFAULT 0,
    partner_id BIGINT NOT NULL,
    entry_type VARCHAR(16) NOT NULL,
    direction VARCHAR(8) NOT NULL DEFAULT 'CREDIT',
    amount NUMERIC(18,2) NOT NULL,
    status VARCHAR(16) NOT NULL DEFAULT 'PENDING',
    occurred_at TIMESTAMPTZ NOT NULL,
    reference VARCHAR(128) NOT NULL DEFAULT '',
    remark VARCHAR(1024) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_partner_deposit_ledger_partner
    ON partner_deposit_ledger (tenant_id, organization_id, partner_id, status, occurred_at, id);

COMMIT;
