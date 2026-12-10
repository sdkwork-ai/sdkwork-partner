//! Franchisee territory authorization persistence.
//!
//! One partner may hold at most one ACTIVE authorization per concrete scope
//! (so a regional partner can hold several cities of the same level).
//! Exclusive city/province/region/national authorizations are rejected when
//! another active partner already covers the same scope or an overlapping
//! higher-level scope.

use sdkwork_commerce_partner_service::backend_admin::{PartnerAdminSubject, PartnerTerritoryItem};
use sdkwork_commerce_partner_service::commands::{
    CreatePartnerTerritoryCommand, DeletePartnerTerritoryCommand, UpdatePartnerTerritoryCommand,
};
use sdkwork_commerce_partner_service::queries::ListPartnerTerritoriesQuery;
use sdkwork_contract_service::CommerceServiceError;
use serde_json::json;
use sqlx::{PgPool, Postgres, Row, Transaction};

use crate::postgres_partner_admin::{error_from_sql, insert_audit, next_bigint_id, next_uuid};

fn map_territory(row: &sqlx::postgres::PgRow) -> PartnerTerritoryItem {
    PartnerTerritoryItem {
        id: row.get::<i64, _>("id"),
        uuid: row.get::<String, _>("uuid"),
        partner_id: row.get::<i64, _>("partner_id"),
        level: row.get::<String, _>("level"),
        province_code: row.get::<String, _>("province_code"),
        province_name: row.get::<String, _>("province_name"),
        city_code: row.get::<String, _>("city_code"),
        city_name: row.get::<String, _>("city_name"),
        exclusive: row.get::<bool, _>("exclusive"),
        valid_from: row.get::<String, _>("valid_from_text"),
        valid_to: row.get::<Option<String>, _>("valid_to_text"),
        status: row.get::<String, _>("status"),
        remark: row.get::<String, _>("remark"),
        created_at: row.get::<String, _>("created_at_text"),
        updated_at: row.get::<String, _>("updated_at_text"),
    }
}

async fn ensure_partner_exists(
    tx: &mut Transaction<'_, Postgres>,
    subject: &PartnerAdminSubject,
    partner_id: i64,
) -> Result<(), CommerceServiceError> {
    let row = sqlx::query(
        "SELECT p.status, p.subject_type, p.level_no \
         FROM partner_partner p \
         WHERE p.tenant_id = $1 AND p.organization_id = $2 AND p.id = $3 AND p.deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(partner_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(error_from_sql)?;
    let Some(row) = row else {
        return Err(CommerceServiceError::not_found("partner not found"));
    };
    let status: String = row.get("status");
    if status == "CLOSED" {
        return Err(CommerceServiceError::invalid_state(
            "closed partner cannot receive territory authorization",
        ));
    }
    let subject_type: String = row.get("subject_type");
    let level_no: i32 = row.get("level_no");
    if subject_type != "ORGANIZATION" || level_no < 4 {
        return Err(CommerceServiceError::validation(
            "territory authorization requires an organization partner at franchisee level (L4+)",
        ));
    }
    Ok(())
}

/// Serializes concurrent grants for the same scope so the exclusive-conflict
/// check cannot be raced by two transactions that both see an empty scope.
async fn lock_territory_scope(
    tx: &mut Transaction<'_, Postgres>,
    subject: &PartnerAdminSubject,
    level: &str,
    province_code: &str,
    city_code: &str,
) -> Result<(), CommerceServiceError> {
    let key = format!(
        "partner-territory:{}:{}:{}:{}:{}",
        subject.tenant_id, subject.organization_id, level, province_code, city_code
    );
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(&mut **tx)
        .await
        .map_err(error_from_sql)?;
    Ok(())
}

async fn ensure_no_exclusive_conflict(
    tx: &mut Transaction<'_, Postgres>,
    subject: &PartnerAdminSubject,
    partner_id: i64,
    level: &str,
    province_code: &str,
    city_code: &str,
    valid_from: &str,
    valid_to: Option<&str>,
    exclude_id: Option<i64>,
) -> Result<(), CommerceServiceError> {
    let conflict: i64 = sqlx::query(
        r#"
        SELECT COUNT(*) AS count
        FROM partner_territory
        WHERE tenant_id = $1
          AND organization_id = $2
          AND partner_id <> $3
          AND deleted_at IS NULL
          AND status = 'ACTIVE'
          AND exclusive = TRUE
          AND (valid_to IS NULL OR valid_to > CAST($4 AS TIMESTAMPTZ))
          AND (CAST($5 AS TIMESTAMPTZ) IS NULL OR valid_from < CAST($5 AS TIMESTAMPTZ))
          AND ($6::BIGINT IS NULL OR id <> $6)
          AND (
                level = 'NATIONAL'
             OR $7 = 'NATIONAL'
             OR ($7 = 'PROVINCE' AND province_code = $8)
             OR ($7 = 'CITY' AND (
                    (level = 'CITY' AND province_code = $8 AND city_code = $9)
                 OR (level IN ('PROVINCE', 'REGION') AND province_code = $8)
                ))
             OR ($7 = 'REGION' AND (
                    (level = 'REGION' AND province_code = $8)
                 OR (level IN ('PROVINCE', 'CITY') AND province_code = $8)
                ))
          )
        "#,
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(partner_id)
    .bind(valid_from)
    .bind(valid_to)
    .bind(exclude_id)
    .bind(level)
    .bind(province_code)
    .bind(city_code)
    .fetch_one(&mut **tx)
    .await
    .map_err(error_from_sql)?
    .get::<i64, _>("count");
    if conflict > 0 {
        return Err(CommerceServiceError::conflict(
            "territory_exclusive_conflict: another active partner already holds this exclusive scope",
        ));
    }
    Ok(())
}

pub(crate) async fn list_partner_territories(
    pool: &PgPool,
    query: ListPartnerTerritoriesQuery,
    subject: &PartnerAdminSubject,
) -> Result<Vec<PartnerTerritoryItem>, CommerceServiceError> {
    let rows = sqlx::query(
        "SELECT id, uuid, partner_id, level, province_code, province_name, \
                city_code, city_name, exclusive, \
                CAST(valid_from AS TEXT) AS valid_from_text, \
                CAST(valid_to AS TEXT) AS valid_to_text, status, remark, \
                CAST(created_at AS TEXT) AS created_at_text, \
                CAST(updated_at AS TEXT) AS updated_at_text \
         FROM partner_territory \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 \
           AND deleted_at IS NULL AND ($4::BOOLEAN OR status = 'ACTIVE') \
         ORDER BY level, valid_from DESC, id DESC",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(query.partner_id)
    .bind(query.include_disabled)
    .fetch_all(pool)
    .await
    .map_err(error_from_sql)?;
    Ok(rows.iter().map(map_territory).collect())
}

pub(crate) async fn create_partner_territory(
    pool: &PgPool,
    command: CreatePartnerTerritoryCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerTerritoryItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    ensure_partner_exists(&mut tx, subject, command.partner_id).await?;
    lock_territory_scope(
        &mut tx,
        subject,
        &command.level,
        &command.province_code,
        &command.city_code,
    )
    .await?;
    let duplicate: i64 = sqlx::query(
        "SELECT COUNT(*) AS count FROM partner_territory \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 \
           AND level = $4 AND province_code = $5 AND city_code = $6 \
           AND deleted_at IS NULL AND status = 'ACTIVE'",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .bind(&command.level)
    .bind(&command.province_code)
    .bind(&command.city_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(error_from_sql)?
    .get("count");
    if duplicate > 0 {
        return Err(CommerceServiceError::conflict(
            "territory_scope_exists: this partner already has an active authorization for the scope",
        ));
    }
    if command.exclusive {
        ensure_no_exclusive_conflict(
            &mut tx,
            subject,
            command.partner_id,
            &command.level,
            &command.province_code,
            &command.city_code,
            &command.valid_from,
            command.valid_to.as_deref(),
            None,
        )
        .await?;
    }
    let id = next_bigint_id();
    let row = sqlx::query(
        r#"
        INSERT INTO partner_territory (
            id, uuid, tenant_id, organization_id, partner_id, level,
            province_code, province_name, city_code, city_name, exclusive,
            valid_from, valid_to, status, remark, created_at, updated_at
        )
        VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11,
            CAST($12 AS TIMESTAMPTZ), CAST($13 AS TIMESTAMPTZ),
            'ACTIVE', $14, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
        )
        RETURNING id, uuid, partner_id, level, province_code, province_name,
                  city_code, city_name, exclusive,
                  CAST(valid_from AS TEXT) AS valid_from_text,
                  CAST(valid_to AS TEXT) AS valid_to_text, status, remark,
                  CAST(created_at AS TEXT) AS created_at_text,
                  CAST(updated_at AS TEXT) AS updated_at_text
        "#,
    )
    .bind(id)
    .bind(next_uuid())
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .bind(&command.level)
    .bind(&command.province_code)
    .bind(&command.province_name)
    .bind(&command.city_code)
    .bind(&command.city_name)
    .bind(command.exclusive)
    .bind(&command.valid_from)
    .bind(command.valid_to.as_deref())
    .bind(&command.remark)
    .fetch_one(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "partner.territory.create",
        "partner_territory",
        Some(id),
        json!({
            "partnerId": command.partner_id,
            "level": command.level,
            "provinceCode": command.province_code,
            "cityCode": command.city_code,
            "exclusive": command.exclusive,
        }),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_territory(&row))
}

pub(crate) async fn update_partner_territory(
    pool: &PgPool,
    command: UpdatePartnerTerritoryCommand,
    subject: &PartnerAdminSubject,
) -> Result<PartnerTerritoryItem, CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    ensure_partner_exists(&mut tx, subject, command.partner_id).await?;
    lock_territory_scope(
        &mut tx,
        subject,
        &command.level,
        &command.province_code,
        &command.city_code,
    )
    .await?;
    let existing = sqlx::query(
        "SELECT id FROM partner_territory \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 AND id = $4 \
           AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .bind(command.territory_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if existing.is_none() {
        return Err(CommerceServiceError::not_found(
            "partner territory not found",
        ));
    }
    if command.exclusive && command.status == "ACTIVE" {
        ensure_no_exclusive_conflict(
            &mut tx,
            subject,
            command.partner_id,
            &command.level,
            &command.province_code,
            &command.city_code,
            &command.valid_from,
            command.valid_to.as_deref(),
            Some(command.territory_id),
        )
        .await?;
    }
    let row = sqlx::query(
        r#"
        UPDATE partner_territory
        SET level = $5,
            province_code = $6,
            province_name = $7,
            city_code = $8,
            city_name = $9,
            exclusive = $10,
            valid_from = CAST($11 AS TIMESTAMPTZ),
            valid_to = CAST($12 AS TIMESTAMPTZ),
            status = $13,
            remark = $14,
            updated_at = CURRENT_TIMESTAMP
        WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 AND id = $4
          AND deleted_at IS NULL
        RETURNING id, uuid, partner_id, level, province_code, province_name,
                  city_code, city_name, exclusive,
                  CAST(valid_from AS TEXT) AS valid_from_text,
                  CAST(valid_to AS TEXT) AS valid_to_text, status, remark,
                  CAST(created_at AS TEXT) AS created_at_text,
                  CAST(updated_at AS TEXT) AS updated_at_text
        "#,
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .bind(command.territory_id)
    .bind(&command.level)
    .bind(&command.province_code)
    .bind(&command.province_name)
    .bind(&command.city_code)
    .bind(&command.city_name)
    .bind(command.exclusive)
    .bind(&command.valid_from)
    .bind(command.valid_to.as_deref())
    .bind(&command.status)
    .bind(&command.remark)
    .fetch_one(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    insert_audit(
        &mut tx,
        subject,
        "partner.territory.update",
        "partner_territory",
        Some(command.territory_id),
        json!({
            "partnerId": command.partner_id,
            "level": command.level,
            "status": command.status,
        }),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(map_territory(&row))
}

pub(crate) async fn delete_partner_territory(
    pool: &PgPool,
    command: DeletePartnerTerritoryCommand,
    subject: &PartnerAdminSubject,
) -> Result<(), CommerceServiceError> {
    let mut tx = pool.begin().await.map_err(error_from_sql)?;
    let result = sqlx::query(
        "UPDATE partner_territory \
         SET status = 'DISABLED', deleted_at = CURRENT_TIMESTAMP, deleted_by = $5, \
             updated_at = CURRENT_TIMESTAMP \
         WHERE tenant_id = $1 AND organization_id = $2 AND partner_id = $3 AND id = $4 \
           AND deleted_at IS NULL",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(command.partner_id)
    .bind(command.territory_id)
    .bind(subject.user_id)
    .execute(&mut *tx)
    .await
    .map_err(error_from_sql)?;
    if result.rows_affected() == 0 {
        return Err(CommerceServiceError::not_found(
            "partner territory not found",
        ));
    }
    insert_audit(
        &mut tx,
        subject,
        "partner.territory.delete",
        "partner_territory",
        Some(command.territory_id),
        json!({ "partnerId": command.partner_id }),
    )
    .await
    .map_err(error_from_sql)?;
    tx.commit().await.map_err(error_from_sql)?;
    Ok(())
}
