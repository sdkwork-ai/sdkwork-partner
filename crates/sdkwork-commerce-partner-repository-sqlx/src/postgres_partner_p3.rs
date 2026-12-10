//! P3 franchisee agreement and deposit ledger persistence.

use sdkwork_commerce_partner_service::backend_admin::{
    PartnerAdminSubject, PartnerAgreementItem, PartnerDepositBalanceItem, PartnerDepositEntryItem,
};
use sdkwork_commerce_partner_service::commands::{
    CreatePartnerAgreementCommand, CreatePartnerDepositEntryCommand, DeletePartnerAgreementCommand,
    UpdatePartnerAgreementCommand, UpdatePartnerDepositEntryCommand,
};
use sdkwork_commerce_partner_service::queries::{
    ListPartnerAgreementsQuery, ListPartnerDepositEntriesQuery, RetrievePartnerDepositBalanceQuery,
};
use sdkwork_contract_service::CommerceServiceError;
use serde_json::json;
use sqlx::{Executor, PgPool, Postgres, Row};

use crate::postgres_partner_admin::{error_from_sql, insert_audit, next_bigint_id, next_uuid};

fn map_agreement(row: &sqlx::postgres::PgRow) -> PartnerAgreementItem {
    PartnerAgreementItem {
        id: row.get("id"),
        uuid: row.get("uuid"),
        partner_id: row.get("partner_id"),
        agreement_no: row.get("agreement_no"),
        title: row.get("title"),
        start_date: row.get("start_date_text"),
        end_date: row.get("end_date_text"),
        signed_at: row.get("signed_at_text"),
        file_url: row.get("file_url"),
        status: row.get("status"),
        remark: row.get("remark"),
        created_at: row.get("created_at_text"),
        updated_at: row.get("updated_at_text"),
    }
}

fn map_deposit_entry(row: &sqlx::postgres::PgRow) -> PartnerDepositEntryItem {
    PartnerDepositEntryItem {
        id: row.get("id"),
        uuid: row.get("uuid"),
        partner_id: row.get("partner_id"),
        entry_type: row.get("entry_type"),
        direction: row.get("direction"),
        amount: row.get("amount_text"),
        status: row.get("status"),
        occurred_at: row.get("occurred_at_text"),
        reference: row.get("reference"),
        remark: row.get("remark"),
        created_at: row.get("created_at_text"),
        updated_at: row.get("updated_at_text"),
    }
}

const LIST_AGREEMENTS_SQL: &str = r#"
SELECT id, uuid, partner_id, agreement_no, title,
       CAST(start_date AS TEXT) AS start_date_text,
       CAST(end_date AS TEXT) AS end_date_text,
       CAST(signed_at AS TEXT) AS signed_at_text,
       file_url, status, remark,
       CAST(created_at AS TEXT) AS created_at_text,
       CAST(updated_at AS TEXT) AS updated_at_text
FROM partner_agreement
WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3
  AND deleted_at IS NULL
ORDER BY start_date DESC, id DESC
"#;

const CREATE_AGREEMENT_SQL: &str = r#"
INSERT INTO partner_agreement
    (id, uuid, tenant_id, organization_id, partner_id, agreement_no, title,
     start_date, end_date, signed_at, file_url, status, remark)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8::date, $9::date, $10::timestamptz, $11, $12, $13)
RETURNING id, uuid, partner_id, agreement_no, title,
          CAST(start_date AS TEXT) AS start_date_text,
          CAST(end_date AS TEXT) AS end_date_text,
          CAST(signed_at AS TEXT) AS signed_at_text,
          file_url, status, remark,
          CAST(created_at AS TEXT) AS created_at_text,
          CAST(updated_at AS TEXT) AS updated_at_text
"#;

const UPDATE_AGREEMENT_SQL: &str = r#"
UPDATE partner_agreement SET agreement_no = $4, title = $5, start_date = $6::date,
    end_date = $7::date, signed_at = $8::timestamptz, file_url = $9, status = $10,
    remark = $11, updated_at = CURRENT_TIMESTAMP
WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND deleted_at IS NULL
RETURNING id, uuid, partner_id, agreement_no, title,
          CAST(start_date AS TEXT) AS start_date_text,
          CAST(end_date AS TEXT) AS end_date_text,
          CAST(signed_at AS TEXT) AS signed_at_text,
          file_url, status, remark,
          CAST(created_at AS TEXT) AS created_at_text,
          CAST(updated_at AS TEXT) AS updated_at_text
"#;

const LIST_DEPOSITS_SQL: &str = r#"
SELECT id, uuid, partner_id, entry_type, direction, amount::text AS amount_text,
       status, CAST(occurred_at AS TEXT) AS occurred_at_text, reference, remark,
       CAST(created_at AS TEXT) AS created_at_text,
       CAST(updated_at AS TEXT) AS updated_at_text
FROM partner_deposit_ledger
WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3
ORDER BY occurred_at DESC, id DESC
"#;

const CREATE_DEPOSIT_SQL: &str = r#"
INSERT INTO partner_deposit_ledger
    (id, uuid, tenant_id, organization_id, partner_id, entry_type, direction,
     amount, status, occurred_at, reference, remark)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8::numeric, $9, $10::timestamptz, $11, $12)
RETURNING id, uuid, partner_id, entry_type, direction, amount::text AS amount_text,
          status, CAST(occurred_at AS TEXT) AS occurred_at_text, reference, remark,
          CAST(created_at AS TEXT) AS created_at_text,
          CAST(updated_at AS TEXT) AS updated_at_text
"#;

const UPDATE_DEPOSIT_SQL: &str = r#"
UPDATE partner_deposit_ledger SET entry_type = $5, direction = $6, amount = $7::numeric,
    status = $8, occurred_at = $9::timestamptz, reference = $10, remark = $11,
    updated_at = CURRENT_TIMESTAMP
WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND partner_id = $4
RETURNING id, uuid, partner_id, entry_type, direction, amount::text AS amount_text,
          status, CAST(occurred_at AS TEXT) AS occurred_at_text, reference, remark,
          CAST(created_at AS TEXT) AS created_at_text,
          CAST(updated_at AS TEXT) AS updated_at_text
"#;

async fn ensure_partner_exists(
    pool: &PgPool,
    subject: &PartnerAdminSubject,
    partner_id: i64,
) -> Result<(), CommerceServiceError> {
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM partner_partner \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(partner_id)
    .fetch_one(pool)
    .await
    .map_err(error_from_sql)?;
    if exists == 0 {
        return Err(CommerceServiceError::not_found("partner not found"));
    }
    Ok(())
}

async fn ensure_single_active_agreement(
    pool: &PgPool,
    subject: &PartnerAdminSubject,
    partner_id: i64,
    exclude_id: Option<i64>,
) -> Result<(), CommerceServiceError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM partner_agreement \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 \
           AND status = 'ACTIVE' AND deleted_at IS NULL \
           AND ($4::bigint IS NULL OR id <> $4)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(partner_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await
    .map_err(error_from_sql)?;
    if count > 0 {
        return Err(CommerceServiceError::conflict("agreement_active_exists"));
    }
    Ok(())
}

pub async fn list_partner_agreements(
    pool: &PgPool,
    subject: &PartnerAdminSubject,
    query: ListPartnerAgreementsQuery,
) -> Result<Vec<PartnerAgreementItem>, CommerceServiceError> {
    ensure_partner_exists(pool, subject, query.partner_id).await?;
    let rows = sqlx::query(LIST_AGREEMENTS_SQL)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(query.partner_id)
        .fetch_all(pool)
        .await
        .map_err(error_from_sql)?;
    Ok(rows.iter().map(map_agreement).collect())
}

pub async fn create_partner_agreement(
    pool: &PgPool,
    command: CreatePartnerAgreementCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerAgreementItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM partner_partner \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if exists == 0 {
        return Err(CommerceServiceError::not_found("partner not found"));
    }
    if command.status == "ACTIVE" {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM partner_agreement \
             WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 \
               AND status = 'ACTIVE' AND deleted_at IS NULL",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
        if count > 0 {
            return Err(CommerceServiceError::conflict("agreement_active_exists"));
        }
    }
    let id = next_bigint_id();
    let row = sqlx::query(CREATE_AGREEMENT_SQL)
        .bind(id)
        .bind(next_uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.partner_id)
        .bind(&command.agreement_no)
        .bind(&command.title)
        .bind(&command.start_date)
        .bind(command.end_date.as_deref())
        .bind(command.signed_at.as_deref())
        .bind(&command.file_url)
        .bind(&command.status)
        .bind(&command.remark)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "create_partner_agreement",
        "partner_agreement",
        Some(id),
        json!({"partner_id": command.partner_id, "status": command.status}),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_agreement(&row))
}

pub async fn update_partner_agreement(
    pool: &PgPool,
    command: UpdatePartnerAgreementCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerAgreementItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let existing = sqlx::query(
        "SELECT id FROM partner_agreement \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND partner_id = $4 \
           AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.agreement_id)
    .bind(command.partner_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if existing.is_none() {
        return Err(CommerceServiceError::not_found("agreement not found"));
    }
    if command.status == "ACTIVE" {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM partner_agreement \
             WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 \
               AND status = 'ACTIVE' AND deleted_at IS NULL AND id <> $4",
        )
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.partner_id)
        .bind(command.agreement_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
        if count > 0 {
            return Err(CommerceServiceError::conflict("agreement_active_exists"));
        }
    }
    let row = sqlx::query(UPDATE_AGREEMENT_SQL)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.agreement_id)
        .bind(&command.agreement_no)
        .bind(&command.title)
        .bind(&command.start_date)
        .bind(command.end_date.as_deref())
        .bind(command.signed_at.as_deref())
        .bind(&command.file_url)
        .bind(&command.status)
        .bind(&command.remark)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "update_partner_agreement",
        "partner_agreement",
        Some(command.agreement_id),
        json!({"partner_id": command.partner_id, "status": command.status}),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_agreement(&row))
}

pub async fn delete_partner_agreement(
    pool: &PgPool,
    command: DeletePartnerAgreementCommand,
    subject: &PartnerAdminSubject,
) -> Result<(), CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let updated = sqlx::query(
        "UPDATE partner_agreement SET deleted_at = CURRENT_TIMESTAMP, deleted_by = $4, \
         updated_at = CURRENT_TIMESTAMP \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND partner_id = $5 \
           AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.agreement_id)
    .bind(subject.user_id)
    .bind(command.partner_id)
    .execute(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if updated.rows_affected() == 0 {
        return Err(CommerceServiceError::not_found("agreement not found"));
    }
    insert_audit(
        &mut tx,
        subject,
        "delete_partner_agreement",
        "partner_agreement",
        Some(command.agreement_id),
        json!({"partner_id": command.partner_id}),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(())
}

async fn settled_balance<'e, E>(
    executor: E,
    subject: &PartnerAdminSubject,
    partner_id: i64,
) -> Result<i64, CommerceServiceError>
where
    E: Executor<'e, Database = Postgres>,
{
    let cents: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'CREDIT' THEN (amount * 100)::bigint \
                                  ELSE -(amount * 100)::bigint END), 0) \
         FROM partner_deposit_ledger \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 AND status = 'SETTLED'",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(partner_id)
    .fetch_one(executor)
    .await
    .map_err(error_from_sql)?;
    Ok(cents)
}

pub async fn list_partner_deposit_entries(
    pool: &PgPool,
    subject: &PartnerAdminSubject,
    query: ListPartnerDepositEntriesQuery,
) -> Result<Vec<PartnerDepositEntryItem>, CommerceServiceError> {
    ensure_partner_exists(pool, subject, query.partner_id).await?;
    let rows = sqlx::query(LIST_DEPOSITS_SQL)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(query.partner_id)
        .fetch_all(pool)
        .await
        .map_err(error_from_sql)?;
    Ok(rows.iter().map(map_deposit_entry).collect())
}

pub async fn retrieve_partner_deposit_balance(
    pool: &PgPool,
    subject: &PartnerAdminSubject,
    query: RetrievePartnerDepositBalanceQuery,
) -> Result<PartnerDepositBalanceItem, CommerceServiceError> {
    ensure_partner_exists(pool, subject, query.partner_id).await?;
    let row = sqlx::query(
        "SELECT \
         COALESCE(SUM(CASE WHEN status = 'SETTLED' AND direction = 'CREDIT' THEN amount \
                           WHEN status = 'SETTLED' AND direction = 'DEBIT' THEN -amount ELSE 0 END), 0)::text AS balance,
         COALESCE(SUM(CASE WHEN status = 'PENDING' AND direction = 'CREDIT' THEN amount \
                           WHEN status = 'PENDING' AND direction = 'DEBIT' THEN -amount ELSE 0 END), 0)::text AS pending_balance \
         FROM partner_deposit_ledger \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(query.partner_id)
    .fetch_one(pool)
    .await
    .map_err(error_from_sql)?;
    Ok(PartnerDepositBalanceItem {
        balance: row.get("balance"),
        pending_balance: row.get("pending_balance"),
    })
}

pub async fn create_partner_deposit_entry(
    pool: &PgPool,
    command: CreatePartnerDepositEntryCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerDepositEntryItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM partner_partner \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if exists == 0 {
        return Err(CommerceServiceError::not_found("partner not found"));
    }
    if command.entry_type == "REFUND" {
        let balance = settled_balance(&mut *tx, subject, command.partner_id).await?;
        if command.amount_cents > balance {
            return Err(CommerceServiceError::validation(
                "refund cannot exceed settled deposit balance",
            ));
        }
    }
    let id = next_bigint_id();
    let row = sqlx::query(CREATE_DEPOSIT_SQL)
        .bind(id)
        .bind(next_uuid())
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.partner_id)
        .bind(&command.entry_type)
        .bind(&command.direction)
        .bind(cents_to_decimal(command.amount_cents))
        .bind(&command.status)
        .bind(&command.occurred_at)
        .bind(&command.reference)
        .bind(&command.remark)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "create_partner_deposit_entry",
        "partner_deposit_ledger",
        Some(id),
        json!({"partner_id": command.partner_id, "entry_type": command.entry_type}),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_deposit_entry(&row))
}

pub async fn update_partner_deposit_entry(
    pool: &PgPool,
    command: UpdatePartnerDepositEntryCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerDepositEntryItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let existing = sqlx::query(
        "SELECT status FROM partner_deposit_ledger \
         WHERE tenant_id = $1 AND organization_id = $2 AND id = $3 AND partner_id = $4 \
           FOR UPDATE",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.entry_id)
    .bind(command.partner_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    let Some(existing) = existing else {
        return Err(CommerceServiceError::not_found("deposit entry not found"));
    };
    let current_status: String = existing.get("status");
    if current_status != "PENDING" {
        return Err(CommerceServiceError::invalid_state(
            "only PENDING deposit entries can be edited",
        ));
    }
    if command.entry_type == "REFUND" {
        let balance = settled_balance(&mut *tx, subject, command.partner_id).await?;
        if command.amount_cents > balance {
            return Err(CommerceServiceError::validation(
                "refund cannot exceed settled deposit balance",
            ));
        }
    }
    let row = sqlx::query(UPDATE_DEPOSIT_SQL)
        .bind(subject.tenant_id)
        .bind(subject.organization_id)
        .bind(command.entry_id)
        .bind(command.partner_id)
        .bind(&command.entry_type)
        .bind(&command.direction)
        .bind(cents_to_decimal(command.amount_cents))
        .bind(&command.status)
        .bind(&command.occurred_at)
        .bind(&command.reference)
        .bind(&command.remark)
        .fetch_one(&mut *tx)
        .await
        .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "update_partner_deposit_entry",
        "partner_deposit_ledger",
        Some(command.entry_id),
        json!({"partner_id": command.partner_id, "status": command.status}),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_deposit_entry(&row))
}

fn cents_to_decimal(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, (cents % 100).abs())
}
