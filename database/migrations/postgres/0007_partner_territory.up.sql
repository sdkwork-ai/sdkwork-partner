-- sdkwork:migration
-- id: 0007_partner_territory
-- engine: postgres
-- module: sdkwork-partner
-- purpose: Franchisee territory authorization. A partner may hold multiple
--   active authorizations (for example several cities); one active scope per
--   partner + level + province + city; exclusive scopes are
--   unique among active partners, while date ranges and status stay
--   auditable. Settlement, levels, application and join-fee logic are
--   untouched.
-- reversible: true
-- rollback: down-migration 0007_partner_territory.down.sql
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS partner_territory (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(64) NOT NULL UNIQUE,
    tenant_id BIGINT NOT NULL DEFAULT 0,
    organization_id BIGINT NOT NULL DEFAULT 0,
    partner_id BIGINT NOT NULL,
    level VARCHAR(16) NOT NULL,
    province_code VARCHAR(32) NOT NULL DEFAULT '',
    province_name VARCHAR(128) NOT NULL DEFAULT '',
    city_code VARCHAR(32) NOT NULL DEFAULT '',
    city_name VARCHAR(128) NOT NULL DEFAULT '',
    exclusive BOOLEAN NOT NULL DEFAULT FALSE,
    valid_from TIMESTAMPTZ NOT NULL,
    valid_to TIMESTAMPTZ,
    status VARCHAR(16) NOT NULL DEFAULT 'ACTIVE',
    remark VARCHAR(1024) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMPTZ,
    deleted_by BIGINT
);

-- A partner holds at most one ACTIVE authorization per concrete scope; a
-- regional partner can therefore hold several cities of the same level.
CREATE UNIQUE INDEX IF NOT EXISTS uk_partner_territory_partner_scope_active
    ON partner_territory (
        tenant_id, organization_id, partner_id, level, province_code, city_code
    )
    WHERE deleted_at IS NULL AND status = 'ACTIVE';

CREATE INDEX IF NOT EXISTS idx_partner_territory_partner
    ON partner_territory (tenant_id, organization_id, partner_id, level, status);
CREATE INDEX IF NOT EXISTS idx_partner_territory_scope
    ON partner_territory (tenant_id, organization_id, level, province_code, city_code, status);
CREATE INDEX IF NOT EXISTS idx_partner_territory_exclusive_scope
    ON partner_territory (tenant_id, organization_id, level, province_code, city_code)
    WHERE deleted_at IS NULL AND status = 'ACTIVE' AND exclusive = TRUE;

COMMIT;
