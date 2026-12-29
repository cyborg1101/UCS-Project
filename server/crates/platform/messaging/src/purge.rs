//! Retention purge and event-log partition pre-creation (`PF-T12`, plan
//! §5.11.2 step 4, `MSG-T08`, `MSG-T09`; SAD v3.2 §12.5).

use std::sync::OnceLock;

use chrono::{DateTime, SecondsFormat, Utc};
use ums_db::{ModulePool, TxProfile};
use ums_observability::metrics::Metrics;

use crate::schema::APPROVED_SCHEMAS;
use crate::MsgError;

/// `event_dedup` retention window in days (plan §5.11.2 step 4).
pub const EVENT_DEDUP_RETENTION_DAYS: i64 = 30;
/// `event_log` retention window in days (plan §5.11.2 step 4).
pub const EVENT_LOG_RETENTION_DAYS: i64 = 90;
/// Resolved `{schema}.dead_letter` retention window in days (SAD §12.5;
/// `PF-T13`, `MSG-T08` DLQ half).
pub const DEAD_LETTER_RETENTION_DAYS: i64 = 90;
/// Default rows deleted per purge call.
pub const DEFAULT_PURGE_BATCH: i32 = 1000;
/// Canonical alert metric name for a failed event-log partition pre-creation
/// (`DEC-PF-10`, `MSG-T09`).
pub const PARTITION_FAILURES_METRIC: &str =
    ums_observability::metrics::MESSAGING_PARTITION_FAILURES_TOTAL;

static PARTITION_METRICS: OnceLock<Metrics> = OnceLock::new();

/// Process metrics registry carrying the messaging partition alert counter.
#[must_use]
pub fn partition_failure_metrics() -> &'static Metrics {
    PARTITION_METRICS.get_or_init(Metrics::new)
}

/// Counts deleted by one [`purge_retention`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PurgeReport {
    /// Sent outbox rows deleted after the 7-day window.
    pub outbox_rows: u64,
    /// `messaging.event_dedup` rows deleted after the 30-day window.
    pub event_dedup_rows: u64,
    /// `messaging.event_log` rows deleted after the 90-day window.
    pub event_log_rows: u64,
    /// Resolved `{schema}.dead_letter` rows deleted after the 90-day window.
    pub dead_letter_rows: u64,
}

/// Result of pre-creating one month's `messaging.event_log` partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionReport {
    /// Partition table name, e.g. `event_log_202702`.
    pub month: String,
    /// Whether the partition already existed before the call.
    pub already_existed: bool,
}

/// Apply the SAD §12.5 retention windows with the injected clock `now`.
///
/// Sent outbox rows older than 7 days, `event_dedup` rows older than 30 days,
/// `event_log` rows older than 90 days and resolved `{schema}.dead_letter`
/// rows older than 90 days are deleted; unsent outbox rows and unresolved DLQ
/// rows are never deleted (`MSG-T08`). Scheduled by `PF-T16`.
///
/// # Errors
/// Returns [`MsgError::Db`] when the database call fails.
pub async fn purge_retention(
    pool: &ModulePool,
    now: DateTime<Utc>,
) -> Result<PurgeReport, MsgError> {
    let ts = timestamp_param(now);
    let batch = DEFAULT_PURGE_BATCH.to_string();
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(MsgError::from)?;
    let step: Result<PurgeReport, MsgError> = async {
        let mut outbox_rows = 0u64;
        let mut dead_letter_rows = 0u64;
        for schema in APPROVED_SCHEMAS {
            let deleted = tx
                .query_scalar_i64_with(
                    "SELECT messaging.purge_outbox($1::text, $2::text::timestamptz, $3::text::int)::bigint",
                    &[schema, ts.as_str(), batch.as_str()],
                )
                .await
                .map_err(MsgError::from)?;
            outbox_rows += u64::try_from(deleted).unwrap_or(0);
            let dead = tx
                .query_scalar_i64_with(
                    "SELECT messaging.purge_dead_letter($1::text, $2::text::timestamptz, $3::text::int)::bigint",
                    &[schema, ts.as_str(), batch.as_str()],
                )
                .await
                .map_err(MsgError::from)?;
            dead_letter_rows += u64::try_from(dead).unwrap_or(0);
        }
        let dedup = tx
            .query_scalar_i64_with(
                "SELECT messaging.purge_event_dedup($1::text::timestamptz, $2::text::int)::bigint",
                &[ts.as_str(), batch.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        let log = tx
            .query_scalar_i64_with(
                "SELECT messaging.purge_event_log($1::text::timestamptz, $2::text::int)::bigint",
                &[ts.as_str(), batch.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        Ok(PurgeReport {
            outbox_rows,
            dead_letter_rows,
            event_dedup_rows: u64::try_from(dedup).unwrap_or(0),
            event_log_rows: u64::try_from(log).unwrap_or(0),
        })
    }
    .await;
    match step {
        Ok(report) => {
            tx.commit().await.map_err(MsgError::from)?;
            Ok(report)
        }
        Err(error) => {
            let _ = tx.rollback().await;
            Err(error)
        }
    }
}

/// Ensure the monthly `messaging.event_log` partition covering `at` exists.
///
/// Calls the migrated `messaging.ensure_month_partition(p_ts)`; a failure
/// increments `ucs_messaging_partition_failures_total` (`MSG-T09`, SAD §12.5).
///
/// # Errors
/// Returns [`MsgError::Db`] when the database call fails.
pub async fn ensure_event_log_partitions(
    pool: &ModulePool,
    at: DateTime<Utc>,
) -> Result<PartitionReport, MsgError> {
    match precreate(pool, at).await {
        Ok(report) => Ok(report),
        Err(error) => {
            partition_failure_metrics().inc_messaging_partition_failure();
            Err(error)
        }
    }
}

async fn precreate(pool: &ModulePool, at: DateTime<Utc>) -> Result<PartitionReport, MsgError> {
    let ts = timestamp_param(at);
    let mut tx = pool
        .begin(TxProfile::Background)
        .await
        .map_err(MsgError::from)?;
    let step: Result<(String, bool), MsgError> = async {
        let suffix = tx
            .query_scalar_text_with(
                "SELECT to_char(date_trunc('month', $1::text::timestamptz), 'YYYYMM')",
                &[ts.as_str()],
            )
            .await
            .map_err(MsgError::from)?
            .ok_or_else(|| MsgError::Db("database returned no month for partition".to_string()))?;
        let month = format!("event_log_{suffix}");
        let existing = tx
            .query_scalar_i64_with(
                "SELECT count(*)::bigint FROM pg_class c \
                 JOIN pg_namespace n ON n.oid = c.relnamespace \
                 WHERE n.nspname = 'messaging' AND c.relname = $1::text",
                &[month.as_str()],
            )
            .await
            .map_err(MsgError::from)?;
        tx.execute_with(
            "SELECT messaging.ensure_month_partition($1::text::timestamptz)",
            &[ts.as_str()],
        )
        .await
        .map_err(MsgError::from)?;
        Ok((month, existing > 0))
    }
    .await;
    match step {
        Ok((month, already_existed)) => {
            tx.commit().await.map_err(MsgError::from)?;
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

/// Render an instant as UTC RFC 3339 for SQL parameters.
#[must_use]
pub fn timestamp_param(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use chrono::{TimeZone, Utc};

    use super::{
        partition_failure_metrics, timestamp_param, DEAD_LETTER_RETENTION_DAYS,
        EVENT_DEDUP_RETENTION_DAYS, EVENT_LOG_RETENTION_DAYS, PARTITION_FAILURES_METRIC,
    };

    // trace: PF-T12, PF-T13, MSG-T08, MSG-T09, SAD-12.5, DEC-PF-10
    #[test]
    fn retention_windows_and_metric_name_are_the_plan_values() {
        assert_eq!(EVENT_DEDUP_RETENTION_DAYS, 30);
        assert_eq!(EVENT_LOG_RETENTION_DAYS, 90);
        assert_eq!(DEAD_LETTER_RETENTION_DAYS, 90);
        assert_eq!(
            PARTITION_FAILURES_METRIC,
            "ucs_messaging_partition_failures_total"
        );
        let at = Utc
            .with_ymd_and_hms(2026, 12, 25, 12, 0, 0)
            .single()
            .expect("instant");
        assert_eq!(timestamp_param(at), "2026-12-25T12:00:00Z");
        assert_eq!(
            partition_failure_metrics().messaging_partition_failures_total(),
            0
        );
    }
}
