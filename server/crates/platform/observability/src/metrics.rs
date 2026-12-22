//! The single canonical Prometheus metric-name module (`DEC-PF-10`, ADR-47)
//! and the minimum `/metrics` exposition (plan §5.3).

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
];

/// Process metrics registry.
#[derive(Debug, Default)]
pub struct Metrics {
    captured_panics: AtomicU64,
    p05_violations: AtomicU64,
    openbao_rejected: AtomicU64,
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

    /// Render the Prometheus text exposition for `/metrics`.
    #[must_use]
    pub fn render_prometheus(&self) -> String {
        // RED STUB: no exposition yet.
        String::new()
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
