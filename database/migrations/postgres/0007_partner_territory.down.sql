-- sdkwork:migration
-- id: 0007_partner_territory
-- engine: postgres
-- module: sdkwork-partner
-- purpose: Drop the franchisee territory authorization table.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS partner_territory;

COMMIT;
