//! Layer 1 — Correlation-ID (SAD v3.2 §12.4, §11.3; `OBS-02`).
//!
//! A well-formed incoming ULID is reused, anything else is replaced by a fresh
//! server ULID (`ums_observability::resolve_correlation_id`). The resolved value is
//! stored in the request extensions for every later layer and response, and echoed
//! in the `x-correlation-id` response header.
//!
//! trace: PF-T17, SAD-12.4, SAD-11.3, OBS-02

use ums_problem::CorrelationId;

/// The server-resolved correlation id of one request, set by layer 1.
#[derive(Debug, Clone)]
pub struct Correlation(pub CorrelationId);

impl Correlation {
    /// The correlation id a preceding layer stored, or a fresh one for a request
    /// that reached a component outside the stack (never a client value).
    #[must_use]
    pub fn of(extensions: &axum::http::Extensions) -> CorrelationId {
        extensions
            .get::<Self>()
            .map(|correlation| correlation.0.clone())
            .unwrap_or_else(CorrelationId::generate)
    }
}
