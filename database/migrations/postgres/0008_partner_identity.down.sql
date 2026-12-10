-- sdkwork:migration
-- id: 0008_partner_identity
-- engine: postgres
-- module: sdkwork-partner
-- purpose: Remove the partner identity columns, application organization
--   fields, and the level organization requirement.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP INDEX IF EXISTS uk_partner_partner_credit_code;

ALTER TABLE partner_level DROP COLUMN IF EXISTS requires_organization;

ALTER TABLE partner_partner
    DROP COLUMN IF EXISTS subject_type,
    DROP COLUMN IF EXISTS organization_name,
    DROP COLUMN IF EXISTS unified_social_credit_code,
    DROP COLUMN IF EXISTS legal_representative,
    DROP COLUMN IF EXISTS registered_address,
    DROP COLUMN IF EXISTS business_license_url;

ALTER TABLE partner_application
    DROP COLUMN IF EXISTS organization_name,
    DROP COLUMN IF EXISTS unified_social_credit_code,
    DROP COLUMN IF EXISTS legal_representative,
    DROP COLUMN IF EXISTS registered_address,
    DROP COLUMN IF EXISTS business_license_url;

COMMIT;
