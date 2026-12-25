//! Monthly partition pre-creation wrapper (`AUD-09`, plan §5.10; SAD v3.2
//! §12.5, §15.5).
//!
//! `audit.append()` creates the current month's partition on demand through
//! the migrated `audit.ensure_month_partition(now())`. This wrapper lets a
//! scheduled job pre-create future months by calling the same function, and
//! increments the canonical alert metric when creation fails. Scheduling is
//! `KRN-10`; the executor role is recorded in the PF-T11 handoff.

use std::sync::OnceLock;

use chrono::{DateTime, SecondsFormat, Utc};
use ums_db::{ModulePool, TxProfile};
use ums_observability::metrics::Metrics;

use crate::AuditError;

/// Canonical alert metric name for a failed partition pre-creation
/// (`DEC-PF-10`, `AUD-09`), re-exported from the single constants module in
/// `ums-observability` (code-review finding M1).
pub const PARTITION_FAILURES_METRIC: &str =
    ums_observability::metrics::AUDIT_PARTITION_FAILURES_TOTAL;

static PARTITION_METRICS: OnceLock<Metrics> = OnceLock::new();

/// Process metrics registry carrying the audit partition alert counter.
#[must_use]
pub fn partition_failure_metrics() -> &'static Metrics {
    PARTITION_METRICS.get_or_init(Metrics::new)
}

/// Result of pre-creating one month's partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionReport {
    /// Partition table name, e.g. `audit_entry_202702`.
    pub month: String,
    /// Whether the partition already existed before the call.
    pub already_existed: bool,
}

/// Ensure the monthly partition covering `at` exists by calling the migrated
/// `audit.ensure_month_partition(p_ts)` function.
///
/// # Errors
/// Returns [`AuditError::Db`] when the database call fails; the failure is
/// also counted in [`partition_failure_metrics`] (`AUD-09`).
pub async fn ensure_partition(
    pool: &ModulePool,
    at: DateTime<Utc>,
) -> Result<PartitionReport, AuditError> {
    match precreate(pool, at).await {
        Ok(report) => Ok(report),
        Err(error) => {
            partition_failure_metrics().inc_audit_partition_failure();
            Err(error)
        }
    }
}

async fn precreate(pool: &ModulePool, at: DateTime<Utc>) -> Result<PartitionReport, AuditError> {
    let ts = at.to_rfc3339_opts(SecondsFormat::AutoSi, true);
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(|err| AuditError::Db(err.to_string()))?;
    let step: Result<(String, bool), AuditError> = async {
        let suffix = tx
            .query_scalar_text_with(
                "SELECT to_char(date_trunc('month', $1::text::timestamptz), 'YYYYMM')",
                &[ts.as_str()],
            )
            .await
            .map_err(|err| AuditError::Db(err.to_string()))?
            .ok_or_else(|| {
                AuditError::Db("database returned no month for partition".to_string())
            })?;
        let month = format!("audit_entry_{suffix}");
        let existing = tx
            .query_scalar_i64_with(
                "SELECT count(*)::bigint FROM pg_class c \
                 JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE n.nspname = 'audit' AND c.relname = $1::text",
                &[month.as_str()],
            )
            .await
            .map_err(|err| AuditError::Db(err.to_string()))?;
        tx.execute_with(
            "SELECT audit.ensure_month_partition($1::text::timestamptz)",
            &[ts.as_str()],
        )
        .await
        .map_err(|err| AuditError::Db(err.to_string()))?;
        Ok((month, existing > 0))
    }
    .await;
    match step {
        Ok((month, already_existed)) => {
            tx.commit()
                .await
                .map_err(|err| AuditError::Db(err.to_string()))?;
            Ok(PartitionReport {
                month,
                already_existed,
            })
        }
        Err(error) => {
            let _ = tx.rollback().await;
            Err(error)
        }
    }
}
