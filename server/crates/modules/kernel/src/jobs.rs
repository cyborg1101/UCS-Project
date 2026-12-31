//! Kernel job scheduling API (`PF-T16`, plan §5.14; SAD v3.2 §7.6).
//!
//! Thin Rust wrappers over the migrated `kernel.schedule_job(p_module, p_job_type,
//! p_due_at, p_payload, p_recurrence, p_unique_key)` and `kernel.cancel_job(p_id)`
//! functions. Both require the tenant context in `app.tenant_id` and operate on
//! the Kernel pool (`app_kernel`).

use chrono::{DateTime, Utc};
use ums_db::ModulePool;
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

/// Schedule (or idempotently re-schedule) a job for `tenant`.
///
/// # Errors
/// Returns [`KernelError::InvalidArgument`] for an invalid module/type/recurrence
/// and [`KernelError::Db`] for a database failure.
pub async fn schedule_job(
    _pool: &ModulePool,
    _tenant: Uuid,
    request: &ScheduleRequest<'_>,
    _correlation: &CorrelationId,
) -> Result<Uuid, KernelError> {
    validate_identifier("module", request.module)?;
    validate_identifier("job_type", request.job_type)?;
    Err(KernelError::NotImplemented("schedule_job"))
}

/// Cancel a pending job of `tenant`; `false` when it is not pending for that
/// tenant.
///
/// # Errors
/// Returns [`KernelError::Db`] for a database failure.
pub async fn cancel_job(
    _pool: &ModulePool,
    _tenant: Uuid,
    _job_id: Uuid,
    _correlation: &CorrelationId,
) -> Result<bool, KernelError> {
    Err(KernelError::NotImplemented("cancel_job"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::validate_identifier;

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
}
