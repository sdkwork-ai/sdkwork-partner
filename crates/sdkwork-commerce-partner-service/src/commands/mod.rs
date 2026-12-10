//! Validated write commands for the partner admin surface.

use crate::validation::require_non_empty;
use sdkwork_contract_service::CommerceServiceError;
use serde::Deserialize as _;

const PARTNER_ENTITY_TYPES: [&str; 2] = ["INDIVIDUAL", "ORGANIZATION"];

/// Partner identity fields submitted with a create/update command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartnerIdentityFields {
    pub subject_type: String,
    pub organization_name: String,
    pub unified_social_credit_code: String,
    pub legal_representative: String,
    pub registered_address: String,
    pub business_license_url: String,
}

/// Normalize and validate the partner identity.
///
/// Individual partners are limited to agency levels L1–L3; franchisee levels
/// L4+ require an organization entity because they carry territory and
/// contract obligations. A non-empty credit code must be the 18-character
/// unified social credit code shape.
fn normalize_partner_identity(
    identity: PartnerIdentityFields,
    fallback_name: &str,
    level_no: i32,
) -> Result<PartnerIdentityFields, CommerceServiceError> {
    if level_no <= 0 {
        return Err(CommerceServiceError::validation(
            "level_no must be a positive integer",
        ));
    }
    let subject_type = if identity.subject_type.trim().is_empty() {
        "INDIVIDUAL".to_string()
    } else {
        identity.subject_type.trim().to_ascii_uppercase()
    };
    if !PARTNER_ENTITY_TYPES.contains(&subject_type.as_str()) {
        return Err(CommerceServiceError::validation(
            "entity_type must be INDIVIDUAL or ORGANIZATION",
        ));
    }
    if subject_type == "INDIVIDUAL" && level_no >= 4 {
        return Err(CommerceServiceError::validation(
            "individual partners cannot hold franchisee level (L4+)",
        ));
    }
    let organization_name = if subject_type == "ORGANIZATION" {
        if identity.organization_name.trim().is_empty() {
            fallback_name.trim().to_string()
        } else {
            identity.organization_name.trim().to_string()
        }
    } else {
        String::new()
    };
    if subject_type == "ORGANIZATION" && organization_name.is_empty() {
        return Err(CommerceServiceError::validation(
            "organization_name is required for organization partners",
        ));
    }
    let unified_social_credit_code = identity
        .unified_social_credit_code
        .trim()
        .to_ascii_uppercase();
    if subject_type == "ORGANIZATION" && unified_social_credit_code.is_empty() {
        return Err(CommerceServiceError::validation(
            "unified_social_credit_code is required for organization partners",
        ));
    }
    if !unified_social_credit_code.is_empty()
        && (unified_social_credit_code.len() != 18
            || !unified_social_credit_code
                .chars()
                .all(|c| c.is_ascii_alphanumeric()))
    {
        return Err(CommerceServiceError::validation(
            "credit_code must be an 18-character unified social credit code",
        ));
    }
    if subject_type == "INDIVIDUAL" {
        return Ok(PartnerIdentityFields {
            subject_type,
            organization_name: String::new(),
            ..PartnerIdentityFields::default()
        });
    }
    Ok(PartnerIdentityFields {
        subject_type,
        organization_name,
        unified_social_credit_code,
        legal_representative: identity.legal_representative.trim().to_string(),
        registered_address: identity.registered_address.trim().to_string(),
        business_license_url: identity.business_license_url.trim().to_string(),
    })
}

/// One structured benefit (权益) entry granted by a partner level.
///
/// Benefits are stored as a JSONB array on `partner_level` so operators can
/// plan and maintain the entitlement ladder of every level from the admin UI
/// without schema changes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelBenefitItem {
    /// Stable machine-readable benefit key (e.g. `account_manager`).
    pub code: String,
    /// Display name of the benefit (e.g. 专属客户经理).
    pub name: String,
    /// Display value of the benefit (e.g. 月 10 条商机线索). `None` when the
    /// operator did not provide one (or the JSONB holds `null`); normalized
    /// to `None` from blank strings. Omitted from serialized output so the
    /// API never emits a bare `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Display sort order within the level's benefit list. Missing or `null`
    /// JSONB entries deserialize as 0 so one malformed field cannot wipe the
    /// whole ladder.
    #[serde(default, deserialize_with = "deserialize_sort_or_zero")]
    pub sort: i32,
}

/// Deserialize `sort` tolerantly: missing fields (serde `default`) and
/// explicit `null` both become 0 instead of failing the whole benefit list.
fn deserialize_sort_or_zero<'de, D>(deserializer: D) -> Result<i32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<i32>::deserialize(deserializer).map(|value| value.unwrap_or(0))
}

impl LevelBenefitItem {
    pub fn new(
        code: &str,
        name: &str,
        value: Option<&str>,
        sort: i32,
    ) -> Result<Self, CommerceServiceError> {
        let code = require_non_empty("benefit.code", code)?;
        let name = require_non_empty("benefit.name", name)?;
        if sort < 0 {
            return Err(CommerceServiceError::validation(
                "benefit.sort must not be negative",
            ));
        }
        Ok(Self {
            code,
            name,
            value: value
                .map(str::trim)
                .filter(|trimmed| !trimmed.is_empty())
                .map(str::to_string),
            sort,
        })
    }
}

/// Validate a level's benefit list; returns the normalized list.
fn validate_benefits(
    benefits: &[LevelBenefitItem],
) -> Result<Vec<LevelBenefitItem>, CommerceServiceError> {
    let mut normalized = Vec::with_capacity(benefits.len());
    for benefit in benefits {
        normalized.push(LevelBenefitItem::new(
            &benefit.code,
            &benefit.name,
            benefit.value.as_deref(),
            benefit.sort,
        )?);
    }
    Ok(normalized)
}

#[derive(Clone, Debug)]
pub struct UpdateCommissionConfigCommand {
    pub enabled: bool,
    pub usage_settlement_enabled: bool,
    pub recharge_enabled: bool,
    pub max_commission_depth: i64,
    pub currency: String,
    pub min_withdrawal_amount: i64,
    /// Platform gross profit margin, per-10000 (40.00% -> 4000).
    pub profit_margin_per_10000: i64,
}

impl UpdateCommissionConfigCommand {
    pub fn new(
        enabled: bool,
        usage_settlement_enabled: bool,
        recharge_enabled: bool,
        max_commission_depth: i64,
        currency: &str,
        min_withdrawal_amount: i64,
        profit_margin_per_10000: i64,
    ) -> Result<Self, CommerceServiceError> {
        let currency = require_non_empty("currency", currency)?;
        if max_commission_depth < 0 {
            return Err(CommerceServiceError::validation(
                "max_commission_depth must not be negative",
            ));
        }
        if min_withdrawal_amount < 0 {
            return Err(CommerceServiceError::validation(
                "min_withdrawal_amount must not be negative",
            ));
        }
        if !(0..=10_000).contains(&profit_margin_per_10000) {
            return Err(CommerceServiceError::validation(
                "profit_margin_ratio must be within 0% and 100%",
            ));
        }
        Ok(Self {
            enabled,
            usage_settlement_enabled,
            recharge_enabled,
            max_commission_depth,
            currency,
            min_withdrawal_amount,
            profit_margin_per_10000,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CreatePartnerLevelCommand {
    pub level_no: i32,
    pub name: String,
    pub customer_revenue_ratio_per_10000: i64,
    pub join_fee_commission_ratio_per_10000: i64,
    pub join_fee_cents: i64,
    pub sort_order: i32,
    pub benefits: Vec<LevelBenefitItem>,
}

impl CreatePartnerLevelCommand {
    pub fn new(
        level_no: i32,
        name: &str,
        customer_revenue_ratio_per_10000: i64,
        join_fee_commission_ratio_per_10000: i64,
        join_fee_cents: i64,
        sort_order: i32,
        benefits: Vec<LevelBenefitItem>,
    ) -> Result<Self, CommerceServiceError> {
        let name = require_non_empty("name", name)?;
        if level_no <= 0 {
            return Err(CommerceServiceError::validation(
                "level_no must be a positive integer",
            ));
        }
        if customer_revenue_ratio_per_10000 < 0 || join_fee_commission_ratio_per_10000 < 0 {
            return Err(CommerceServiceError::validation(
                "commission ratios must not be negative",
            ));
        }
        if join_fee_cents < 0 {
            return Err(CommerceServiceError::validation(
                "join_fee must not be negative",
            ));
        }
        let benefits = validate_benefits(&benefits)?;
        Ok(Self {
            level_no,
            name,
            customer_revenue_ratio_per_10000,
            join_fee_commission_ratio_per_10000,
            join_fee_cents,
            sort_order,
            benefits,
        })
    }
}

#[derive(Clone, Debug)]
pub struct UpdatePartnerLevelCommand {
    pub level_id: i64,
    pub name: String,
    pub customer_revenue_ratio_per_10000: i64,
    pub join_fee_commission_ratio_per_10000: i64,
    pub join_fee_cents: i64,
    pub status: String,
    pub sort_order: i32,
    pub benefits: Vec<LevelBenefitItem>,
}

impl UpdatePartnerLevelCommand {
    // Domain command constructor: parameters mirror the command fields
    // (clippy::too_many_arguments is the accepted pattern for command builders).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        level_id: i64,
        name: &str,
        customer_revenue_ratio_per_10000: i64,
        join_fee_commission_ratio_per_10000: i64,
        join_fee_cents: i64,
        status: &str,
        sort_order: i32,
        benefits: Vec<LevelBenefitItem>,
    ) -> Result<Self, CommerceServiceError> {
        let name = require_non_empty("name", name)?;
        let status = require_non_empty("status", status)?;
        if level_id <= 0 {
            return Err(CommerceServiceError::validation(
                "level_id must be a positive integer",
            ));
        }
        if customer_revenue_ratio_per_10000 < 0 || join_fee_commission_ratio_per_10000 < 0 {
            return Err(CommerceServiceError::validation(
                "commission ratios must not be negative",
            ));
        }
        if join_fee_cents < 0 {
            return Err(CommerceServiceError::validation(
                "join_fee must not be negative",
            ));
        }
        let benefits = validate_benefits(&benefits)?;
        Ok(Self {
            level_id,
            name,
            customer_revenue_ratio_per_10000,
            join_fee_commission_ratio_per_10000,
            join_fee_cents,
            status,
            sort_order,
            benefits,
        })
    }
}

#[derive(Clone, Debug)]
pub struct DeletePartnerLevelCommand {
    pub level_id: i64,
}

impl DeletePartnerLevelCommand {
    pub fn new(level_id: i64) -> Result<Self, CommerceServiceError> {
        if level_id <= 0 {
            return Err(CommerceServiceError::validation(
                "level_id must be a positive integer",
            ));
        }
        Ok(Self { level_id })
    }
}

#[derive(Clone, Debug)]
pub struct CreatePartnerCommand {
    pub name: String,
    pub contact_name: String,
    pub phone: String,
    pub email: String,
    pub level_no: i32,
    pub parent_partner_id: Option<i64>,
    /// None = the partner has no bound IAM user account yet; it can be bound
    /// later via `BindPartnerUserAccountCommand`.
    pub user_account_id: Option<i64>,
    pub identity: PartnerIdentityFields,
    pub remark: String,
}

impl CreatePartnerCommand {
    // Domain command constructor: parameters mirror the command fields
    // (clippy::too_many_arguments is the accepted pattern for command builders).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: &str,
        contact_name: &str,
        phone: &str,
        email: &str,
        level_no: i32,
        parent_partner_id: Option<i64>,
        user_account_id: Option<i64>,
        identity: PartnerIdentityFields,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        let name = require_non_empty("name", name)?;
        let identity = normalize_partner_identity(identity, &name, level_no)?;
        if let Some(user_account_id) = user_account_id {
            if user_account_id <= 0 {
                return Err(CommerceServiceError::validation(
                    "user_account_id must be a positive integer",
                ));
            }
        }
        Ok(Self {
            name,
            contact_name: contact_name.trim().to_string(),
            phone: phone.trim().to_string(),
            email: email.trim().to_string(),
            level_no,
            parent_partner_id,
            user_account_id,
            identity,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct BindPartnerUserAccountCommand {
    pub partner_id: i64,
    pub user_account_id: i64,
}

impl BindPartnerUserAccountCommand {
    pub fn new(partner_id: i64, user_account_id: i64) -> Result<Self, CommerceServiceError> {
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        if user_account_id <= 0 {
            return Err(CommerceServiceError::validation(
                "user_account_id must be a positive integer",
            ));
        }
        Ok(Self {
            partner_id,
            user_account_id,
        })
    }
}

#[derive(Clone, Debug)]
pub struct UpdatePartnerCommand {
    pub partner_id: i64,
    pub name: String,
    pub contact_name: String,
    pub phone: String,
    pub email: String,
    pub level_no: i32,
    /// `None` = top-level partner (clears the current parent).
    pub parent_partner_id: Option<i64>,
    /// `None` = no bound IAM user account (clears the current binding).
    pub user_account_id: Option<i64>,
    pub identity: PartnerIdentityFields,
    pub status: String,
    pub remark: String,
}

impl UpdatePartnerCommand {
    // Domain command constructor: parameters mirror the command fields
    // (clippy::too_many_arguments is the accepted pattern for command builders).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        partner_id: i64,
        name: &str,
        contact_name: &str,
        phone: &str,
        email: &str,
        level_no: i32,
        parent_partner_id: Option<i64>,
        user_account_id: Option<i64>,
        identity: PartnerIdentityFields,
        status: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        let name = require_non_empty("name", name)?;
        let status = require_non_empty("status", status)?;
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        let identity = normalize_partner_identity(identity, &name, level_no)?;
        if let Some(parent_partner_id) = parent_partner_id {
            if parent_partner_id <= 0 {
                return Err(CommerceServiceError::validation(
                    "parent_partner_id must be a positive integer",
                ));
            }
        }
        if let Some(user_account_id) = user_account_id {
            if user_account_id <= 0 {
                return Err(CommerceServiceError::validation(
                    "user_account_id must be a positive integer",
                ));
            }
        }
        Ok(Self {
            partner_id,
            name,
            contact_name: contact_name.trim().to_string(),
            phone: phone.trim().to_string(),
            email: email.trim().to_string(),
            level_no,
            parent_partner_id,
            user_account_id,
            identity,
            status,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct CreateJoinFeePaymentCommand {
    pub partner_id: i64,
    pub amount_cents: i64,
    pub currency: String,
    pub payment_method: String,
    pub remark: String,
    /// Client-generated idempotency key: repeated submissions with the same
    /// key replay the original payment instead of creating a duplicate
    /// payment and duplicate ancestor commission.
    pub idempotency_key: Option<String>,
}

impl CreateJoinFeePaymentCommand {
    pub fn new(
        partner_id: i64,
        amount_cents: i64,
        currency: &str,
        payment_method: &str,
        remark: &str,
        idempotency_key: Option<&str>,
    ) -> Result<Self, CommerceServiceError> {
        let currency = require_non_empty("currency", currency)?;
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        if amount_cents <= 0 {
            return Err(CommerceServiceError::validation(
                "amount must be a positive amount",
            ));
        }
        let idempotency_key = idempotency_key.map(str::trim).filter(|k| !k.is_empty());
        if let Some(key) = idempotency_key {
            if key.len() > 128 {
                return Err(CommerceServiceError::validation(
                    "idempotency_key must not exceed 128 characters",
                ));
            }
        }
        Ok(Self {
            partner_id,
            amount_cents,
            currency,
            payment_method: payment_method.trim().to_string(),
            remark: remark.trim().to_string(),
            idempotency_key: idempotency_key.map(str::to_string),
        })
    }
}

#[derive(Clone, Debug)]
pub struct BindCustomerCommand {
    pub partner_id: i64,
    pub customer_user_id: i64,
    pub binding_type: String,
}

impl BindCustomerCommand {
    pub fn new(
        partner_id: i64,
        customer_user_id: i64,
        binding_type: &str,
    ) -> Result<Self, CommerceServiceError> {
        let binding_type = require_non_empty("binding_type", binding_type)?;
        if partner_id <= 0 || customer_user_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id and customer_user_id must be positive integers",
            ));
        }
        Ok(Self {
            partner_id,
            customer_user_id,
            binding_type,
        })
    }
}

#[derive(Clone, Debug)]
pub struct UnbindCustomerCommand {
    pub binding_id: i64,
}

impl UnbindCustomerCommand {
    pub fn new(binding_id: i64) -> Result<Self, CommerceServiceError> {
        if binding_id <= 0 {
            return Err(CommerceServiceError::validation(
                "binding_id must be a positive integer",
            ));
        }
        Ok(Self { binding_id })
    }
}

#[derive(Clone, Debug)]
pub struct CreateManualCommissionEventCommand {
    pub source_ref: String,
    pub customer_user_id: i64,
    pub base_amount_cents: i64,
    pub event_at: String,
    pub remark: String,
}

impl CreateManualCommissionEventCommand {
    pub fn new(
        source_ref: &str,
        customer_user_id: i64,
        base_amount_cents: i64,
        event_at: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        let source_ref = require_non_empty("source_ref", source_ref)?;
        if customer_user_id <= 0 {
            return Err(CommerceServiceError::validation(
                "customer_user_id must be a positive integer",
            ));
        }
        if base_amount_cents <= 0 {
            return Err(CommerceServiceError::validation(
                "base_amount must be a positive amount",
            ));
        }
        Ok(Self {
            source_ref,
            customer_user_id,
            base_amount_cents,
            event_at: event_at.trim().to_string(),
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct RunCommissionSettlementCommand {
    pub limit: i64,
}

impl RunCommissionSettlementCommand {
    pub fn new(limit: i64) -> Result<Self, CommerceServiceError> {
        if limit <= 0 {
            return Err(CommerceServiceError::validation(
                "limit must be a positive integer",
            ));
        }
        Ok(Self { limit })
    }
}

#[derive(Clone, Debug)]
pub struct CreateLedgerAdjustmentCommand {
    pub partner_id: i64,
    pub amount_cents: i64,
    pub remark: String,
}

impl CreateLedgerAdjustmentCommand {
    pub fn new(
        partner_id: i64,
        amount_cents: i64,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        let remark = require_non_empty("remark", remark)?;
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        if amount_cents == 0 {
            return Err(CommerceServiceError::validation("amount must not be zero"));
        }
        Ok(Self {
            partner_id,
            amount_cents,
            remark,
        })
    }
}

#[derive(Clone, Debug)]
pub struct CreateWithdrawalCommand {
    pub partner_id: i64,
    pub amount_cents: i64,
    pub remark: String,
}

impl CreateWithdrawalCommand {
    pub fn new(
        partner_id: i64,
        amount_cents: i64,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        if amount_cents <= 0 {
            return Err(CommerceServiceError::validation(
                "amount must be a positive amount",
            ));
        }
        Ok(Self {
            partner_id,
            amount_cents,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct ReviewWithdrawalCommand {
    pub withdrawal_id: i64,
    pub approve: bool,
    pub review_remark: String,
}

impl ReviewWithdrawalCommand {
    pub fn new(
        withdrawal_id: i64,
        approve: bool,
        review_remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if withdrawal_id <= 0 {
            return Err(CommerceServiceError::validation(
                "withdrawal_id must be a positive integer",
            ));
        }
        Ok(Self {
            withdrawal_id,
            approve,
            review_remark: review_remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct PayWithdrawalCommand {
    pub withdrawal_id: i64,
    pub remark: String,
}

/// One territory authorization level. City and province authorizations carry
/// their administrative codes; region/national authorizations may leave the
/// lower-level codes empty.
pub const PARTNER_TERRITORY_LEVELS: [&str; 4] = ["CITY", "PROVINCE", "REGION", "NATIONAL"];

pub fn is_valid_partner_territory_level(value: &str) -> bool {
    PARTNER_TERRITORY_LEVELS.contains(&value)
}

fn normalize_territory_level(value: &str) -> Result<String, CommerceServiceError> {
    let level = value.trim().to_ascii_uppercase();
    if !is_valid_partner_territory_level(&level) {
        return Err(CommerceServiceError::validation(
            "territory level must be CITY, PROVINCE, REGION, or NATIONAL",
        ));
    }
    Ok(level)
}

fn require_territory_code(field: &str, value: &str) -> Result<String, CommerceServiceError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(CommerceServiceError::validation(format!(
            "{field} is required for this territory level"
        )));
    }
    Ok(value)
}

fn require_territory_text(field: &str, value: &str) -> Result<String, CommerceServiceError> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(CommerceServiceError::validation(format!(
            "{field} must not be empty"
        )));
    }
    Ok(value)
}

fn validate_territory_window(
    valid_from: &str,
    valid_to: Option<&str>,
) -> Result<(String, Option<String>), CommerceServiceError> {
    let from = chrono::DateTime::parse_from_rfc3339(valid_from.trim())
        .map_err(|_| CommerceServiceError::validation("valid_from must be RFC 3339"))?
        .with_timezone(&chrono::Utc);
    let to = match valid_to.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => {
            let parsed = chrono::DateTime::parse_from_rfc3339(value)
                .map_err(|_| CommerceServiceError::validation("valid_to must be RFC 3339"))?
                .with_timezone(&chrono::Utc);
            if parsed <= from {
                return Err(CommerceServiceError::validation(
                    "valid_to must be later than valid_from",
                ));
            }
            Some(parsed.to_rfc3339())
        }
        None => None,
    };
    Ok((from.to_rfc3339(), to))
}

#[derive(Clone, Debug)]
pub struct CreatePartnerTerritoryCommand {
    pub partner_id: i64,
    pub level: String,
    pub province_code: String,
    pub province_name: String,
    pub city_code: String,
    pub city_name: String,
    pub exclusive: bool,
    pub valid_from: String,
    pub valid_to: Option<String>,
    pub remark: String,
}

impl CreatePartnerTerritoryCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        partner_id: i64,
        level: &str,
        province_code: &str,
        province_name: &str,
        city_code: &str,
        city_name: &str,
        exclusive: bool,
        valid_from: &str,
        valid_to: Option<&str>,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        let level = normalize_territory_level(level)?;
        let (province_code, province_name, city_code, city_name) =
            normalize_territory_scope(&level, province_code, province_name, city_code, city_name)?;
        let (valid_from, valid_to) = validate_territory_window(valid_from, valid_to)?;
        Ok(Self {
            partner_id,
            level,
            province_code,
            province_name,
            city_code,
            city_name,
            exclusive,
            valid_from,
            valid_to,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct UpdatePartnerTerritoryCommand {
    pub territory_id: i64,
    pub partner_id: i64,
    pub level: String,
    pub province_code: String,
    pub province_name: String,
    pub city_code: String,
    pub city_name: String,
    pub exclusive: bool,
    pub valid_from: String,
    pub valid_to: Option<String>,
    pub status: String,
    pub remark: String,
}

impl UpdatePartnerTerritoryCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        territory_id: i64,
        partner_id: i64,
        level: &str,
        province_code: &str,
        province_name: &str,
        city_code: &str,
        city_name: &str,
        exclusive: bool,
        valid_from: &str,
        valid_to: Option<&str>,
        status: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if territory_id <= 0 || partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "territory_id and partner_id must be positive integers",
            ));
        }
        let level = normalize_territory_level(level)?;
        let (province_code, province_name, city_code, city_name) =
            normalize_territory_scope(&level, province_code, province_name, city_code, city_name)?;
        let (valid_from, valid_to) = validate_territory_window(valid_from, valid_to)?;
        let status = status.trim().to_ascii_uppercase();
        if status != "ACTIVE" && status != "DISABLED" {
            return Err(CommerceServiceError::validation(
                "status must be ACTIVE or DISABLED",
            ));
        }
        Ok(Self {
            territory_id,
            partner_id,
            level,
            province_code,
            province_name,
            city_code,
            city_name,
            exclusive,
            valid_from,
            valid_to,
            status,
            remark: remark.trim().to_string(),
        })
    }
}

fn normalize_territory_scope(
    level: &str,
    province_code: &str,
    province_name: &str,
    city_code: &str,
    city_name: &str,
) -> Result<(String, String, String, String), CommerceServiceError> {
    match level {
        "CITY" => Ok((
            require_territory_code("province_code", province_code)?,
            require_territory_text("province_name", province_name)?,
            require_territory_code("city_code", city_code)?,
            require_territory_text("city_name", city_name)?,
        )),
        "PROVINCE" => Ok((
            require_territory_code("province_code", province_code)?,
            require_territory_text("province_name", province_name)?,
            String::new(),
            String::new(),
        )),
        "REGION" | "NATIONAL" => Ok((
            province_code.trim().to_string(),
            province_name.trim().to_string(),
            String::new(),
            String::new(),
        )),
        _ => Err(CommerceServiceError::validation(
            "territory level must be CITY, PROVINCE, REGION, or NATIONAL",
        )),
    }
}

#[derive(Clone, Debug)]
pub struct DeletePartnerTerritoryCommand {
    pub territory_id: i64,
    pub partner_id: i64,
}

impl DeletePartnerTerritoryCommand {
    pub fn new(territory_id: i64, partner_id: i64) -> Result<Self, CommerceServiceError> {
        if territory_id <= 0 || partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "territory_id and partner_id must be positive integers",
            ));
        }
        Ok(Self {
            territory_id,
            partner_id,
        })
    }
}

/// Partner agreement lifecycle statuses.
pub const PARTNER_AGREEMENT_STATUSES: [&str; 4] = ["DRAFT", "ACTIVE", "EXPIRED", "TERMINATED"];

fn normalize_agreement_status(value: &str, default: &str) -> Result<String, CommerceServiceError> {
    let status = if value.trim().is_empty() {
        default.to_string()
    } else {
        value.trim().to_ascii_uppercase()
    };
    if !PARTNER_AGREEMENT_STATUSES.contains(&status.as_str()) {
        return Err(CommerceServiceError::validation(
            "agreement status must be DRAFT, ACTIVE, EXPIRED, or TERMINATED",
        ));
    }
    Ok(status)
}

fn parse_agreement_date(
    field: &str,
    value: &str,
) -> Result<chrono::NaiveDate, CommerceServiceError> {
    chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| CommerceServiceError::validation(format!("{field} must be YYYY-MM-DD")))
}

fn validate_agreement_dates(
    start_date: &str,
    end_date: Option<&str>,
) -> Result<(String, Option<String>), CommerceServiceError> {
    let start = parse_agreement_date("start_date", start_date)?;
    let end = match end_date.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => {
            let parsed = parse_agreement_date("end_date", value)?;
            if parsed < start {
                return Err(CommerceServiceError::validation(
                    "end_date must not be earlier than start_date",
                ));
            }
            Some(parsed.format("%Y-%m-%d").to_string())
        }
        None => None,
    };
    Ok((start.format("%Y-%m-%d").to_string(), end))
}

#[derive(Clone, Debug)]
pub struct CreatePartnerAgreementCommand {
    pub partner_id: i64,
    pub agreement_no: String,
    pub title: String,
    pub start_date: String,
    pub end_date: Option<String>,
    pub signed_at: Option<String>,
    pub file_url: String,
    pub status: String,
    pub remark: String,
}

impl CreatePartnerAgreementCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        partner_id: i64,
        agreement_no: &str,
        title: &str,
        start_date: &str,
        end_date: Option<&str>,
        signed_at: Option<&str>,
        file_url: &str,
        status: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        let agreement_no = require_non_empty("agreement_no", agreement_no)?;
        let (start_date, end_date) = validate_agreement_dates(start_date, end_date)?;
        let signed_at = signed_at
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                chrono::DateTime::parse_from_rfc3339(value)
                    .map(|parsed| parsed.with_timezone(&chrono::Utc).to_rfc3339())
                    .map_err(|_| CommerceServiceError::validation("signed_at must be RFC 3339"))
            })
            .transpose()?;
        Ok(Self {
            partner_id,
            agreement_no,
            title: title.trim().to_string(),
            start_date,
            end_date,
            signed_at,
            file_url: file_url.trim().to_string(),
            status: normalize_agreement_status(status, "DRAFT")?,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct UpdatePartnerAgreementCommand {
    pub agreement_id: i64,
    pub partner_id: i64,
    pub agreement_no: String,
    pub title: String,
    pub start_date: String,
    pub end_date: Option<String>,
    pub signed_at: Option<String>,
    pub file_url: String,
    pub status: String,
    pub remark: String,
}

impl UpdatePartnerAgreementCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        agreement_id: i64,
        partner_id: i64,
        agreement_no: &str,
        title: &str,
        start_date: &str,
        end_date: Option<&str>,
        signed_at: Option<&str>,
        file_url: &str,
        status: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if agreement_id <= 0 || partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "agreement_id and partner_id must be positive integers",
            ));
        }
        let agreement_no = require_non_empty("agreement_no", agreement_no)?;
        let (start_date, end_date) = validate_agreement_dates(start_date, end_date)?;
        let signed_at = signed_at
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                chrono::DateTime::parse_from_rfc3339(value)
                    .map(|parsed| parsed.with_timezone(&chrono::Utc).to_rfc3339())
                    .map_err(|_| CommerceServiceError::validation("signed_at must be RFC 3339"))
            })
            .transpose()?;
        Ok(Self {
            agreement_id,
            partner_id,
            agreement_no,
            title: title.trim().to_string(),
            start_date,
            end_date,
            signed_at,
            file_url: file_url.trim().to_string(),
            status: normalize_agreement_status(status, "DRAFT")?,
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct DeletePartnerAgreementCommand {
    pub agreement_id: i64,
    pub partner_id: i64,
}

impl DeletePartnerAgreementCommand {
    pub fn new(agreement_id: i64, partner_id: i64) -> Result<Self, CommerceServiceError> {
        if agreement_id <= 0 || partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "agreement_id and partner_id must be positive integers",
            ));
        }
        Ok(Self {
            agreement_id,
            partner_id,
        })
    }
}

/// Deposit ledger entry types and statuses.
pub const PARTNER_DEPOSIT_ENTRY_TYPES: [&str; 3] = ["CHARGE", "REFUND", "ADJUST"];
pub const PARTNER_DEPOSIT_STATUSES: [&str; 2] = ["PENDING", "SETTLED"];

#[derive(Clone, Debug)]
pub struct CreatePartnerDepositEntryCommand {
    pub partner_id: i64,
    pub entry_type: String,
    pub direction: String,
    pub amount_cents: i64,
    pub status: String,
    pub occurred_at: String,
    pub reference: String,
    pub remark: String,
}

impl CreatePartnerDepositEntryCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        partner_id: i64,
        entry_type: &str,
        direction: &str,
        amount_cents: i64,
        status: &str,
        occurred_at: &str,
        reference: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if partner_id <= 0 {
            return Err(CommerceServiceError::validation(
                "partner_id must be a positive integer",
            ));
        }
        if amount_cents <= 0 {
            return Err(CommerceServiceError::validation(
                "deposit amount must be positive",
            ));
        }
        let entry_type = entry_type.trim().to_ascii_uppercase();
        if !PARTNER_DEPOSIT_ENTRY_TYPES.contains(&entry_type.as_str()) {
            return Err(CommerceServiceError::validation(
                "entry_type must be CHARGE, REFUND, or ADJUST",
            ));
        }
        let direction = match entry_type.as_str() {
            "CHARGE" => "CREDIT".to_string(),
            "REFUND" => "DEBIT".to_string(),
            _ => {
                let value = direction.trim().to_ascii_uppercase();
                if value != "CREDIT" && value != "DEBIT" {
                    return Err(CommerceServiceError::validation(
                        "ADJUST direction must be CREDIT or DEBIT",
                    ));
                }
                value
            }
        };
        let status = if status.trim().is_empty() {
            "PENDING".to_string()
        } else {
            status.trim().to_ascii_uppercase()
        };
        if !PARTNER_DEPOSIT_STATUSES.contains(&status.as_str()) {
            return Err(CommerceServiceError::validation(
                "deposit status must be PENDING or SETTLED",
            ));
        }
        let occurred_at = chrono::DateTime::parse_from_rfc3339(occurred_at.trim())
            .map(|parsed| parsed.with_timezone(&chrono::Utc).to_rfc3339())
            .map_err(|_| CommerceServiceError::validation("occurred_at must be RFC 3339"))?;
        Ok(Self {
            partner_id,
            entry_type,
            direction,
            amount_cents,
            status,
            occurred_at,
            reference: reference.trim().to_string(),
            remark: remark.trim().to_string(),
        })
    }
}

#[derive(Clone, Debug)]
pub struct UpdatePartnerDepositEntryCommand {
    pub entry_id: i64,
    pub partner_id: i64,
    pub entry_type: String,
    pub direction: String,
    pub amount_cents: i64,
    pub status: String,
    pub occurred_at: String,
    pub reference: String,
    pub remark: String,
}

impl UpdatePartnerDepositEntryCommand {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        entry_id: i64,
        partner_id: i64,
        entry_type: &str,
        direction: &str,
        amount_cents: i64,
        status: &str,
        occurred_at: &str,
        reference: &str,
        remark: &str,
    ) -> Result<Self, CommerceServiceError> {
        if entry_id <= 0 {
            return Err(CommerceServiceError::validation(
                "entry_id must be a positive integer",
            ));
        }
        let create = CreatePartnerDepositEntryCommand::new(
            partner_id,
            entry_type,
            direction,
            amount_cents,
            status,
            occurred_at,
            reference,
            remark,
        )?;
        Ok(Self {
            entry_id,
            partner_id: create.partner_id,
            entry_type: create.entry_type,
            direction: create.direction,
            amount_cents: create.amount_cents,
            status: create.status,
            occurred_at: create.occurred_at,
            reference: create.reference,
            remark: create.remark,
        })
    }
}

impl PayWithdrawalCommand {
    pub fn new(withdrawal_id: i64, remark: &str) -> Result<Self, CommerceServiceError> {
        if withdrawal_id <= 0 {
            return Err(CommerceServiceError::validation(
                "withdrawal_id must be a positive integer",
            ));
        }
        Ok(Self {
            withdrawal_id,
            remark: remark.trim().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_partner_command_accepts_optional_relations() {
        let command = UpdatePartnerCommand::new(
            1,
            "partner-a",
            "",
            "",
            "",
            1,
            Some(10),
            Some(20),
            PartnerIdentityFields::default(),
            "ACTIVE",
            "",
        )
        .expect("valid update command");
        assert_eq!(command.partner_id, 1);
        assert_eq!(command.parent_partner_id, Some(10));
        assert_eq!(command.user_account_id, Some(20));
    }

    #[test]
    fn update_partner_command_accepts_null_relations() {
        let command = UpdatePartnerCommand::new(
            1,
            "partner-a",
            "",
            "",
            "",
            1,
            None,
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            "",
        )
        .expect("valid update command");
        assert_eq!(command.parent_partner_id, None);
        assert_eq!(command.user_account_id, None);
    }

    #[test]
    fn update_partner_command_rejects_invalid_relations() {
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            1,
            Some(0),
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            1,
            Some(-5),
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            1,
            None,
            Some(0),
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            1,
            None,
            Some(-5),
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
    }

    #[test]
    fn update_partner_command_rejects_blank_name_and_bad_ids() {
        assert!(UpdatePartnerCommand::new(
            0,
            "a",
            "",
            "",
            "",
            1,
            None,
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "",
            "",
            "",
            "",
            1,
            None,
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            0,
            None,
            None,
            PartnerIdentityFields::default(),
            "ACTIVE",
            ""
        )
        .is_err());
        assert!(UpdatePartnerCommand::new(
            1,
            "a",
            "",
            "",
            "",
            1,
            None,
            None,
            PartnerIdentityFields::default(),
            "",
            ""
        )
        .is_err());
    }

    #[test]
    fn individual_partners_cannot_hold_franchisee_levels() {
        let individual = PartnerIdentityFields {
            subject_type: "INDIVIDUAL".to_string(),
            organization_name: "张三".to_string(),
            ..PartnerIdentityFields::default()
        };
        let error = CreatePartnerCommand::new(
            "partner-a",
            "",
            "",
            "",
            5,
            None,
            None,
            individual.clone(),
            "",
        )
        .unwrap_err();
        assert!(error.message().contains("franchisee"));

        assert!(
            CreatePartnerCommand::new("partner-a", "", "", "", 3, None, None, individual, "",)
                .is_ok()
        );
    }

    #[test]
    fn organization_partners_can_hold_franchisee_levels_and_validate_credit_code() {
        let organization = PartnerIdentityFields {
            subject_type: "ORGANIZATION".to_string(),
            organization_name: "深圳某某科技有限公司".to_string(),
            unified_social_credit_code: "91440300MA5F000000".to_string(),
            legal_representative: "李四".to_string(),
            ..PartnerIdentityFields::default()
        };
        assert!(CreatePartnerCommand::new(
            "partner-a",
            "",
            "",
            "",
            5,
            None,
            None,
            organization,
            "",
        )
        .is_ok());

        let bad = PartnerIdentityFields {
            subject_type: "ORGANIZATION".to_string(),
            organization_name: "X".to_string(),
            unified_social_credit_code: "123".to_string(),
            ..PartnerIdentityFields::default()
        };
        assert!(CreatePartnerCommand::new("a", "", "", "", 1, None, None, bad, "").is_err());
    }

    #[test]
    fn level_commands_accept_benefit_list() {
        let benefits = vec![
            LevelBenefitItem::new("commission_rate", "返佣比例", Some("30%"), 1).unwrap(),
            LevelBenefitItem::new("account_manager", "专属客户经理", Some(""), 2).unwrap(),
        ];
        let create = CreatePartnerLevelCommand::new(
            5,
            "城市合伙人",
            3000,
            2000,
            20_000_000,
            5,
            benefits.clone(),
        )
        .expect("valid create command");
        assert_eq!(create.benefits.len(), 2);
        assert_eq!(create.benefits[0].code, "commission_rate");
        let update = UpdatePartnerLevelCommand::new(
            1,
            "城市合伙人",
            3000,
            2000,
            20_000_000,
            "ACTIVE",
            5,
            benefits,
        )
        .expect("valid update command");
        // Blank values are normalized to None.
        assert_eq!(update.benefits[1].value, None);
        assert_eq!(update.benefits[0].value.as_deref(), Some("30%"));
    }

    #[test]
    fn benefit_item_normalizes_null_and_blank_values() {
        assert_eq!(
            LevelBenefitItem::new("code", "名称", None, 1)
                .unwrap()
                .value,
            None
        );
        assert_eq!(
            LevelBenefitItem::new("code", "名称", Some("  "), 1)
                .unwrap()
                .value,
            None
        );
        let parsed: LevelBenefitItem =
            serde_json::from_str(r#"{"code":"c","name":"n","value":null}"#).unwrap();
        assert_eq!(parsed.value, None);
        assert_eq!(parsed.sort, 0);
        // Explicit JSONB nulls in sort and value must not wipe the entry.
        let parsed: LevelBenefitItem =
            serde_json::from_str(r#"{"code":"c","name":"n","value":null,"sort":null}"#).unwrap();
        assert_eq!(parsed.value, None);
        assert_eq!(parsed.sort, 0);
        let parsed: LevelBenefitItem =
            serde_json::from_str(r#"{"code":"c","name":"n","sort":7}"#).unwrap();
        assert_eq!(parsed.sort, 7);
        // Serialized output omits a missing value instead of emitting null.
        let item = LevelBenefitItem::new("code", "名称", None, 1).unwrap();
        assert_eq!(
            serde_json::to_string(&item).unwrap(),
            r#"{"code":"code","name":"名称","sort":1}"#
        );
    }

    #[test]
    fn level_commands_reject_invalid_benefits() {
        // LevelBenefitItem::new() already rejects invalid entries, so build
        // raw structs to exercise the command-level validation path.
        let bad_code = vec![LevelBenefitItem {
            code: String::new(),
            name: "名称".to_string(),
            value: Some("值".to_string()),
            sort: 1,
        }];
        assert!(CreatePartnerLevelCommand::new(1, "a", 1000, 800, 0, 1, bad_code).is_err());
        let bad_name = vec![LevelBenefitItem {
            code: "code".to_string(),
            name: "  ".to_string(),
            value: Some("值".to_string()),
            sort: 1,
        }];
        assert!(
            UpdatePartnerLevelCommand::new(1, "a", 1000, 800, 0, "ACTIVE", 1, bad_name).is_err()
        );
        let bad_sort = vec![LevelBenefitItem {
            code: "code".to_string(),
            name: "名称".to_string(),
            value: Some("值".to_string()),
            sort: -1,
        }];
        assert!(CreatePartnerLevelCommand::new(1, "a", 1000, 800, 0, 1, bad_sort).is_err());
        assert!(CreatePartnerLevelCommand::new(1, "a", 1000, 800, 0, 1, vec![]).is_ok());
    }

    #[test]
    fn territory_command_validates_level_scope_and_window() {
        assert!(CreatePartnerTerritoryCommand::new(
            1,
            "CITY",
            "440000",
            "广东省",
            "440300",
            "深圳市",
            true,
            "2026-01-01T00:00:00Z",
            Some("2027-01-01T00:00:00Z"),
            "",
        )
        .is_ok());
        assert!(CreatePartnerTerritoryCommand::new(
            1,
            "PROVINCE",
            "440000",
            "广东省",
            "",
            "",
            false,
            "2026-01-01T00:00:00Z",
            None,
            "",
        )
        .is_ok());
        assert!(CreatePartnerTerritoryCommand::new(
            1,
            "CITY",
            "440000",
            "广东省",
            "",
            "",
            true,
            "2026-01-01T00:00:00Z",
            None,
            "",
        )
        .is_err());
        assert!(CreatePartnerTerritoryCommand::new(
            0,
            "CITY",
            "440000",
            "广东省",
            "440300",
            "深圳市",
            true,
            "2026-01-01T00:00:00Z",
            None,
            "",
        )
        .is_err());
        assert!(CreatePartnerTerritoryCommand::new(
            1,
            "COUNTRY",
            "440000",
            "广东省",
            "440300",
            "深圳市",
            true,
            "2026-01-01T00:00:00Z",
            None,
            "",
        )
        .is_err());
        assert!(CreatePartnerTerritoryCommand::new(
            1,
            "CITY",
            "440000",
            "广东省",
            "440300",
            "深圳市",
            true,
            "2027-01-01T00:00:00Z",
            Some("2026-01-01T00:00:00Z"),
            "",
        )
        .is_err());
    }

    #[test]
    fn agreement_commands_validate_dates_and_status() {
        assert!(CreatePartnerAgreementCommand::new(
            1,
            "FR-001",
            "Franchise",
            "2026-01-01",
            Some("2025-12-31"),
            None,
            "",
            "ACTIVE",
            "",
        )
        .is_err());
        assert!(CreatePartnerAgreementCommand::new(
            1,
            "FR-001",
            "Franchise",
            "2026-01-01",
            Some("2027-01-01"),
            None,
            "",
            "UNKNOWN",
            "",
        )
        .is_err());
        assert!(CreatePartnerAgreementCommand::new(
            1,
            "FR-001",
            "Franchise",
            "2026-01-01",
            Some("2027-01-01"),
            None,
            "",
            "ACTIVE",
            "",
        )
        .is_ok());
    }

    #[test]
    fn deposit_commands_validate_amount_and_direction() {
        assert!(CreatePartnerDepositEntryCommand::new(
            1,
            "CHARGE",
            "",
            0,
            "PENDING",
            "2026-01-01T00:00:00Z",
            "",
            "",
        )
        .is_err());
        assert!(CreatePartnerDepositEntryCommand::new(
            1,
            "ADJUST",
            "SIDEWAYS",
            100,
            "PENDING",
            "2026-01-01T00:00:00Z",
            "",
            "",
        )
        .is_err());
        assert!(CreatePartnerDepositEntryCommand::new(
            1,
            "REFUND",
            "",
            100,
            "SETTLED",
            "2026-01-01T00:00:00Z",
            "",
            "",
        )
        .is_ok());
    }
}
