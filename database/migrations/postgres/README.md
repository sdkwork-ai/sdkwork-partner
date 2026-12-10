# migrations/postgres

Pre-launch the partner schema is consolidated on the single greenfield
baseline: `database/ddl/baseline/postgres/0001_partner_baseline.sql`.
The baseline already folds the wallet-unification migration
(0002_partner_wallet_account: `account_ledger_id` rename, `hold_id` column,
retired `partner_wallet`/`partner_ledger_entry` tables). The franchisee
territory table is folded into the baseline and also shipped as
`0007_partner_territory` so existing pre-launch databases can apply the
additive table without resetting. Shared development schemas converge by
resetting the module state to the baseline.

Partner identity (`subject_type` + organization profile) and the
`partner_level.requires_organization` flag are folded into the baseline and
shipped as `0008_partner_identity` for existing pre-launch databases. Legacy
partners default to `INDIVIDUAL`; L4+ rows are flagged for manual organization
completion in the admin console rather than rewritten automatically.

The P3 franchise agreement (`partner_agreement`) and deposit ledger
(`partner_deposit_ledger`) tables are folded into the baseline and shipped as
`0009_partner_agreement_deposit` for existing pre-launch databases.
