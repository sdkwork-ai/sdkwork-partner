-- sdkwork:migration
-- id: 0009_partner_agreement_deposit
-- engine: postgres
-- module: sdkwork-partner
-- purpose: Drop the P3 agreement and deposit ledger tables.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS partner_deposit_ledger;
DROP TABLE IF EXISTS partner_agreement;

COMMIT;
