//! The single canonical Prometheus metric-name module (`DEC-PF-10`, ADR-47)
//! and the minimum `/metrics` exposition (plan §5.3).

use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};

/// Request latency histogram (p95 per route group).
pub const REQUEST_DURATION_SECONDS: &str = "ucs_http_request_duration_seconds";
/// In-flight requests gauge (compared with the concurrency quota).
pub const IN_FLIGHT_REQUESTS: &str = "ucs_http_in_flight_requests";
/// Concurrency quota gauge.
pub const CONCURRENCY_QUOTA: &str = "ucs_http_concurrency_quota";
/// Module pool borrow-time histogram.
pub const POOL_BORROW_DURATION_SECONDS: &str = "ucs_pool_borrow_duration_seconds";
/// Outbox lag gauge (seconds).
pub const OUTBOX_LAG_SECONDS: &str = "ucs_outbox_lag_seconds";
/// DLQ size gauge (per subscription).
pub const DLQ_SIZE: &str = "ucs_dlq_size";
/// Consumer lag gauge.
pub const CONSUMER_LAG: &str = "ucs_consumer_lag";
/// Captured panics counter.
pub const CAPTURED_PANICS_TOTAL: &str = "ucs_captured_panics_total";
/// P-05 violations in production counter.
pub const P05_VIOLATIONS_TOTAL: &str = "ucs_p05_violations_total";
/// OpenBao-dependent operations rejected during an outage counter.
pub const OPENBAO_REJECTED_OPERATIONS_TOTAL: &str = "ucs_openbao_rejected_operations_total";
/// Failed audit monthly partition pre-creations (`AUD-09`, SAD §12.5).
pub const AUDIT_PARTITION_FAILURES_TOTAL: &str = "ucs_audit_partition_failures_total";
/// Failed messaging event-log monthly partition pre-creations (`MSG-T09`, SAD §12.5).
pub const MESSAGING_PARTITION_FAILURES_TOTAL: &str = "ucs_messaging_partition_failures_total";

/// Every minimum metric name; the single list `OBS-03` asserts.
pub const ALL: &[&str] = &[
    REQUEST_DURATION_SECONDS,
    IN_FLIGHT_REQUESTS,
    CONCURRENCY_QUOTA,
    POOL_BORROW_DURATION_SECONDS,
    OUTBOX_LAG_SECONDS,
    DLQ_SIZE,
    CONSUMER_LAG,
    CAPTURED_PANICS_TOTAL,
    P05_VIOLATIONS_TOTAL,
    OPENBAO_REJECTED_OPERATIONS_TOTAL,
    AUDIT_PARTITION_FAILURES_TOTAL,
    MESSAGING_PARTITION_FAILURES_TOTAL,
];

/// Process metrics registry.
#[derive(Debug, Default)]
pub struct Metrics {
    captured_panics: AtomicU64,
    p05_violations: AtomicU64,
    openbao_rejected: AtomicU64,
    audit_partition_failures: AtomicU64,
    messaging_partition_failures: AtomicU64,
}

impl Metrics {
    /// A fresh registry with zeroed counters.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Increment the captured-panics counter.
    pub fn inc_captured_panics(&self) {
        self.captured_panics.fetch_add(1, Ordering::Relaxed);
    }

    /// Current captured-panics count.
    #[must_use]
    pub fn captured_panics_total(&self) -> u64 {
        self.captured_panics.load(Ordering::Relaxed)
    }

    /// Increment the P-05 violation counter.
    pub fn inc_p05_violation(&self) {
        self.p05_violations.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment the OpenBao-rejected-operations counter.
    pub fn inc_openbao_rejected(&self) {
        self.openbao_rejected.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment the audit partition failure counter (`AUD-09`).
    pub fn inc_audit_partition_failure(&self) {
        self.audit_partition_failures
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Current audit partition failure count.
    #[must_use]
    pub fn audit_partition_failures_total(&self) -> u64 {
        self.audit_partition_failures.load(Ordering::Relaxed)
    }

    /// Increment the messaging event-log partition failure counter (`MSG-T09`).
    pub fn inc_messaging_partition_failure(&self) {
        self.messaging_partition_failures
            .fetch_add(1, Ordering::Relaxed);
    }

    /// Current messaging partition failure count.
    #[must_use]
    pub fn messaging_partition_failures_total(&self) -> u64 {
        self.messaging_partition_failures.load(Ordering::Relaxed)
    }

    /// Render the Prometheus text exposition for `/metrics`.
    #[must_use]
    pub fn render_prometheus(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "# HELP {REQUEST_DURATION_SECONDS} HTTP request latency in seconds by route group"
        );
        let _ = writeln!(out, "# TYPE {REQUEST_DURATION_SECONDS} histogram");
        let _ = writeln!(
            out,
            "{REQUEST_DURATION_SECONDS}_bucket{{route_group=\"all\",le=\"+Inf\"}} 0"
        );
        let _ = writeln!(out, "{REQUEST_DURATION_SECONDS}_sum 0");
        let _ = writeln!(out, "{REQUEST_DURATION_SECONDS}_count 0");

        let _ = writeln!(out, "# HELP {IN_FLIGHT_REQUESTS} In-flight HTTP requests");
        let _ = writeln!(out, "# TYPE {IN_FLIGHT_REQUESTS} gauge");
        let _ = writeln!(out, "{IN_FLIGHT_REQUESTS} 0");

        let _ = writeln!(
            out,
            "# HELP {CONCURRENCY_QUOTA} Concurrency quota (in-flight requests)"
        );
        let _ = writeln!(out, "# TYPE {CONCURRENCY_QUOTA} gauge");
        let _ = writeln!(out, "{CONCURRENCY_QUOTA} 0");

        let _ = writeln!(
            out,
            "# HELP {POOL_BORROW_DURATION_SECONDS} Module pool borrow time in seconds"
        );
        let _ = writeln!(out, "# TYPE {POOL_BORROW_DURATION_SECONDS} histogram");
        let _ = writeln!(
            out,
            "{POOL_BORROW_DURATION_SECONDS}_bucket{{module=\"all\",le=\"+Inf\"}} 0"
        );
        let _ = writeln!(out, "{POOL_BORROW_DURATION_SECONDS}_sum 0");
        let _ = writeln!(out, "{POOL_BORROW_DURATION_SECONDS}_count 0");

        let _ = writeln!(out, "# HELP {OUTBOX_LAG_SECONDS} Outbox lag in seconds");
        let _ = writeln!(out, "# TYPE {OUTBOX_LAG_SECONDS} gauge");
        let _ = writeln!(out, "{OUTBOX_LAG_SECONDS} 0");

        let _ = writeln!(out, "# HELP {DLQ_SIZE} DLQ size per subscription");
        let _ = writeln!(out, "# TYPE {DLQ_SIZE} gauge");
        let _ = writeln!(out, "{DLQ_SIZE} 0");

        let _ = writeln!(out, "# HELP {CONSUMER_LAG} Consumer lag");
        let _ = writeln!(out, "# TYPE {CONSUMER_LAG} gauge");
        let _ = writeln!(out, "{CONSUMER_LAG} 0");

        let _ = writeln!(out, "# HELP {CAPTURED_PANICS_TOTAL} Captured panics");
        let _ = writeln!(out, "# TYPE {CAPTURED_PANICS_TOTAL} counter");
        let _ = writeln!(
            out,
            "{CAPTURED_PANICS_TOTAL} {}",
            self.captured_panics.load(Ordering::Relaxed)
        );

        let _ = writeln!(
            out,
            "# HELP {P05_VIOLATIONS_TOTAL} P-05 violations in production"
        );
        let _ = writeln!(out, "# TYPE {P05_VIOLATIONS_TOTAL} counter");
        let _ = writeln!(
            out,
            "{P05_VIOLATIONS_TOTAL} {}",
            self.p05_violations.load(Ordering::Relaxed)
        );

        let _ = writeln!(
            out,
            "# HELP {OPENBAO_REJECTED_OPERATIONS_TOTAL} OpenBao-dependent operations rejected during an outage"
        );
        let _ = writeln!(out, "# TYPE {OPENBAO_REJECTED_OPERATIONS_TOTAL} counter");
        let _ = writeln!(
            out,
            "{OPENBAO_REJECTED_OPERATIONS_TOTAL} {}",
            self.openbao_rejected.load(Ordering::Relaxed)
        );

        let _ = writeln!(
            out,
            "# HELP {AUDIT_PARTITION_FAILURES_TOTAL} Audit monthly partition pre-creation failures"
        );
        let _ = writeln!(out, "# TYPE {AUDIT_PARTITION_FAILURES_TOTAL} counter");
        let _ = writeln!(
            out,
            "{AUDIT_PARTITION_FAILURES_TOTAL} {}",
            self.audit_partition_failures.load(Ordering::Relaxed)
        );

        let _ = writeln!(
            out,
            "# HELP {MESSAGING_PARTITION_FAILURES_TOTAL} Messaging event-log monthly partition pre-creation failures"
        );
        let _ = writeln!(out, "# TYPE {MESSAGING_PARTITION_FAILURES_TOTAL} counter");
        let _ = writeln!(
            out,
            "{MESSAGING_PARTITION_FAILURES_TOTAL} {}",
            self.messaging_partition_failures.load(Ordering::Relaxed)
        );
        out
    }

    /// HTTP response for `/metrics`.
    #[must_use]
    pub fn http_response(&self) -> http::Response<String> {
        let mut response = http::Response::new(self.render_prometheus());
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("text/plain; version=0.0.4; charset=utf-8"),
        );
        response
    }
}
