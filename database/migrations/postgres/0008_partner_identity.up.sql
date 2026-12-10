-- sdkwork:migration
-- id: 0008_partner_identity
-- engine: postgres
-- module: sdkwork-partner
-- purpose: Persist the enterprise/individual partner identity and the
--   franchisee organization requirement.
--   - partner_partner gains subject_type and organization profile columns.
--   - partner_application gains the organization profile captured at apply time.
--   - partner_level gains requires_organization (L4-L7 default true).
--   Existing partners default to INDIVIDUAL; historical L4+ partner rows are
--   not rewritten, they are flagged for manual completion by the admin UI.
-- reversible: true
-- rollback: down-migration 0008_partner_identity.down.sql
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE partner_partner
    ADD COLUMN IF NOT EXISTS subject_type VARCHAR(16) NOT NULL DEFAULT 'INDIVIDUAL',
    ADD COLUMN IF NOT EXISTS organization_name VARCHAR(256) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS unified_social_credit_code VARCHAR(32) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS legal_representative VARCHAR(128) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS registered_address VARCHAR(512) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS business_license_url VARCHAR(1024) NOT NULL DEFAULT '';

ALTER TABLE partner_application
    ADD COLUMN IF NOT EXISTS organization_name VARCHAR(256) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS unified_social_credit_code VARCHAR(32) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS legal_representative VARCHAR(128) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS registered_address VARCHAR(512) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS business_license_url VARCHAR(1024) NOT NULL DEFAULT '';

ALTER TABLE partner_level
    ADD COLUMN IF NOT EXISTS requires_organization BOOLEAN NOT NULL DEFAULT FALSE;

-- Franchisee tiers require an organization. Only L4-L7 are franchisee tiers.
UPDATE partner_level
SET requires_organization = TRUE,
    updated_at = CURRENT_TIMESTAMP
WHERE level_no >= 4;

-- Backfill applications from the existing applicant_type / subject_name.
UPDATE partner_application
SET organization_name = subject_name
WHERE applicant_type = 'ORGANIZATION'
  AND organization_name = '';

-- Backfill operating partners from the application that created them.
UPDATE partner_partner p
SET subject_type = a.applicant_type,
    organization_name = CASE
        WHEN a.applicant_type = 'ORGANIZATION' THEN a.organization_name
        ELSE ''
    END,
    unified_social_credit_code = CASE
        WHEN a.applicant_type = 'ORGANIZATION' THEN a.unified_social_credit_code
        ELSE ''
    END,
    legal_representative = CASE
        WHEN a.applicant_type = 'ORGANIZATION' THEN a.legal_representative
        ELSE ''
    END,
    registered_address = CASE
        WHEN a.applicant_type = 'ORGANIZATION' THEN a.registered_address
        ELSE ''
    END,
    business_license_url = CASE
        WHEN a.applicant_type = 'ORGANIZATION' THEN a.business_license_url
        ELSE ''
    END
FROM partner_application a
WHERE a.approved_partner_id = p.id
  AND a.deleted_at IS NULL
  AND p.organization_name = '';

-- Remainder stays INDIVIDUAL; organization name is not guessed from the
-- display name, so the admin must complete legacy L4+ records explicitly.
CREATE UNIQUE INDEX IF NOT EXISTS uk_partner_partner_credit_code
    ON partner_partner (tenant_id, organization_id, unified_social_credit_code)
    WHERE unified_social_credit_code <> '' AND deleted_at IS NULL;

COMMIT;
