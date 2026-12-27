//! Retention purge and event-log partition pre-creation (`PF-T12`, plan
//! §5.11.2 step 4, `MSG-T08`, `MSG-T09`; SAD v3.2 §12.5).

use std::sync::OnceLock;

use chrono::{DateTime, SecondsFormat, Utc};
use ums_db::{ModulePool, TxProfile};
use ums_observability::metrics::Metrics;

use crate::MsgError;

/// `event_dedup` retention window in days (plan §5.11.2 step 4).
pub const EVENT_DEDUP_RETENTION_DAYS: i64 = 30;
/// `event_log` retention window in days (plan §5.11.2 step 4).
pub const EVENT_LOG_RETENTION_DAYS: i64 = 90;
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
/// Sent outbox rows older than 7 days, `event_dedup` rows older than 30 days
/// and `event_log` rows older than 90 days are deleted; unsent outbox rows and
/// unresolved DLQ rows are never deleted (`MSG-T08`). Scheduled by `PF-T16`.
///
/// # Errors
/// Returns [`MsgError::Db`] when the database call fails.
pub async fn purge_retention(
    pool: &ModulePool,
    now: DateTime<Utc>,
) -> Result<PurgeReport, MsgError> {
    let _ = (pool, now);
    // RED STUB (PF-T12): contract only; green calls messaging.purge_outbox for
    // every approved schema, messaging.purge_event_dedup and
    // messaging.purge_event_log with the injected clock.
    Err(MsgError::Db(
        "purge_retention is not implemented yet (PF-T12 red)".to_string(),
    ))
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
    let _ = (pool, at);
    // RED STUB (PF-T12): contract only; green calls
    // messaging.ensure_month_partition(p_ts) and increments the metric on error.
    Err(MsgError::Db(
        "ensure_event_log_partitions is not implemented yet (PF-T12 red)".to_string(),
    ))
}

/// Render an instant as UTC RFC 3339 for SQL parameters.
#[must_use]
#[allow(dead_code)]
pub fn timestamp_param(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

/// Background-profile transaction helper used by the green implementation.
#[allow(dead_code)]
async fn begin(pool: &ModulePool) -> Result<ums_db::Tx<'static>, MsgError> {
    pool.begin(TxProfile::Background)
        .await
        .map_err(MsgError::from)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use chrono::{TimeZone, Utc};

    use super::{
        partition_failure_metrics, timestamp_param, EVENT_DEDUP_RETENTION_DAYS,
        EVENT_LOG_RETENTION_DAYS, PARTITION_FAILURES_METRIC,
    };

    // trace: PF-T12, MSG-T08, MSG-T09, SAD-12.5, DEC-PF-10
    #[test]
    fn retention_windows_and_metric_name_are_the_plan_values() {
        assert_eq!(EVENT_DEDUP_RETENTION_DAYS, 30);
        assert_eq!(EVENT_LOG_RETENTION_DAYS, 90);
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
