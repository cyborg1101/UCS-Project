//! Kernel job scheduling API (`PF-T16`, plan §5.14; SAD v3.2 §7.6).
//!
//! Thin Rust wrappers over the migrated `kernel.schedule_job(p_module, p_job_type,
//! p_due_at, p_payload, p_recurrence, p_unique_key)` and `kernel.cancel_job(p_id)`
//! functions. Both require the tenant context in `app.tenant_id` and operate on
//! the Kernel pool (`app_kernel`).

use chrono::{DateTime, SecondsFormat, Utc};
use ums_db::{tenant_tx, ModulePool, TenantTx, TxContext, TxProfile};
use ums_problem::CorrelationId;
use uuid::Uuid;

use crate::KernelError;

/// One job to schedule for a tenant (`kernel.job_schedule` row).
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleRequest<'a> {
    /// Producing module (`kernel`, `messaging`, `identity`, `audit`, ...).
    pub module: &'a str,
    /// Job type within the module (`[a-z][a-z0-9_]*`).
    pub job_type: &'a str,
    /// When the job is first due (UTC).
    pub due_at: DateTime<Utc>,
    /// JSON payload delivered in `kernel.job_due`.
    pub payload: serde_json::Value,
    /// SQL interval literal for a recurring job, e.g. `"1 hour"`; `None` one-shot.
    pub recurrence: Option<&'a str>,
    /// Tenant-scoped idempotent scheduling key; `None` always inserts.
    pub unique_key: Option<&'a str>,
}

/// Validate a `module` / `job_type` identifier (`^[a-z][a-z0-9_]*$`).
pub(crate) fn validate_identifier(kind: &str, value: &str) -> Result<(), KernelError> {
    let mut chars = value.chars();
    let first = chars.next();
    let valid = matches!(first, Some(c) if c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if valid {
        Ok(())
    } else {
        Err(KernelError::InvalidArgument(format!(
            "{kind} must match ^[a-z][a-z0-9_]*$: {value:?}"
        )))
    }
}

/// Validate a recurrence interval literal: a positive whole number, one space
/// and a supported unit (`second(s)`, `minute(s)`, `hour(s)`, `day(s)`,
/// `week(s)`, `month(s)`, `year(s)`).
///
/// # Errors
/// Returns [`KernelError::InvalidArgument`] for anything else, so a malformed
/// recurrence never reaches the SQL `interval` cast or the positivity check in
/// `kernel.schedule_job` (which would surface as a retryable database error).
pub(crate) fn validate_recurrence(value: &str) -> Result<(), KernelError> {
    const UNITS: [&str; 14] = [
        "second", "seconds", "minute", "minutes", "hour", "hours", "day", "days", "week", "weeks",
        "month", "months", "year", "years",
    ];
    let valid = value.split_once(' ').is_some_and(|(count, unit)| {
        count.bytes().all(|b| b.is_ascii_digit())
            && matches!(count.parse::<u64>(), Ok(n) if n > 0)
            && UNITS.contains(&unit)
    });
    if valid {
        Ok(())
    } else {
        Err(KernelError::InvalidArgument(format!(
            "recurrence must be a positive number and a supported unit (e.g. \"1 hour\"): {value:?}"
        )))
    }
}

/// Schedule (or idempotently re-schedule) a job for `tenant`.
///
/// # Errors
/// Returns [`KernelError::InvalidArgument`] for an invalid module/type/recurrence
/// and [`KernelError::Db`] for a database failure.
pub async fn schedule_job(
    pool: &ModulePool,
    tenant: Uuid,
    request: &ScheduleRequest<'_>,
    correlation: &CorrelationId,
) -> Result<Uuid, KernelError> {
    validate_identifier("module", request.module)?;
    validate_identifier("job_type", request.job_type)?;
    if let Some(recurrence) = request.recurrence {
        validate_recurrence(recurrence)?;
    }
    let recurrence = request.recurrence.unwrap_or_default();
    let unique_key = request.unique_key.unwrap_or_default();
    let due = request.due_at.to_rfc3339_opts(SecondsFormat::AutoSi, true);
    let payload = serde_json::to_string(&request.payload)
        .map_err(|err| KernelError::InvalidArgument(format!("payload is not valid JSON: {err}")))?;

    let ctx = TxContext {
        tenant_id: tenant,
        user_id: None,
        correlation_id: correlation.clone(),
        profile: TxProfile::Background,
    };
    let created = tenant_tx(pool, &ctx, async |tx: &mut TenantTx| {
        tx.query_scalar_text_with(
            "SELECT kernel.schedule_job($1::text, $2::text, $3::text::timestamptz, \
             $4::text::jsonb, NULLIF($5::text, '')::interval, NULLIF($6::text, ''))::text",
            &[
                request.module,
                request.job_type,
                due.as_str(),
                payload.as_str(),
                recurrence,
                unique_key,
            ],
        )
        .await
    })
    .await?;
    let created =
        created.ok_or_else(|| KernelError::Db("kernel.schedule_job returned NULL".to_string()))?;
    Uuid::parse_str(&created).map_err(|err| {
        KernelError::Db(format!("kernel.schedule_job returned an invalid id: {err}"))
    })
}

/// Cancel a pending job of `tenant`; `false` when it is not pending for that
/// tenant.
///
/// # Errors
/// Returns [`KernelError::Db`] for a database failure.
pub async fn cancel_job(
    pool: &ModulePool,
    tenant: Uuid,
    job_id: Uuid,
    correlation: &CorrelationId,
) -> Result<bool, KernelError> {
    let ctx = TxContext {
        tenant_id: tenant,
        user_id: None,
        correlation_id: correlation.clone(),
        profile: TxProfile::Background,
    };
    let id = job_id.to_string();
    let cancelled = tenant_tx(pool, &ctx, async |tx: &mut TenantTx| {
        tx.query_scalar_bool_with("SELECT kernel.cancel_job($1::text::uuid)", &[id.as_str()])
            .await
    })
    .await?;
    Ok(cancelled)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::{validate_identifier, validate_recurrence};

    // trace: PF-T16, K12-T01.1, SAD-7.6
    #[test]
    fn identifiers_follow_the_sql_check() {
        for good in ["kernel", "idempotency_purge", "a", "a1_b2"] {
            assert!(validate_identifier("module", good).is_ok(), "{good:?}");
        }
        for bad in ["", "Kernel", "1x", "a-b", "a b", "a;drop"] {
            assert!(validate_identifier("module", bad).is_err(), "{bad:?}");
        }
    }

    // trace: PF-T16, KRN-03, KRN-09, SAD-7.6
    #[test]
    fn recurrence_literals_must_be_positive_and_well_formed() {
        for good in [
            "1 second",
            "30 seconds",
            "1 minute",
            "15 minutes",
            "1 hour",
            "6 hours",
            "1 day",
            "7 days",
            "1 week",
            "2 weeks",
            "1 month",
            "12 months",
            "1 year",
        ] {
            assert!(validate_recurrence(good).is_ok(), "{good:?}");
        }
        for bad in [
            "",
            " ",
            "hour",
            "1",
            "0 seconds",
            "+1 hour",
            "-1 hour",
            "1.5 hours",
            "1 hour ",
            " 1 hour",
            "1 hour ago",
            "1h",
            "1 Hour",
            "1 fortnight",
            "1 day 2 hours",
        ] {
            assert!(validate_recurrence(bad).is_err(), "{bad:?}");
        }
    }
}
