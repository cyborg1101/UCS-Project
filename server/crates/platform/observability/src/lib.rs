//! `ums-observability` — JSON tracing, OpenTelemetry export and metrics
//! (SAD v3.2 §24.1, §13.6; plan PF-T03 §5.3; `DEC-PF-10` / ADR-47).
//!
//! RED STUB for PF-T03: `request_span`, `resolve_correlation_id`,
//! `init_otlp_tracing` and metric rendering are not implemented yet.
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

pub mod metrics;

use std::fmt;

use ums_problem::CorrelationId;

/// Structural marker for a capability owned by `ums-observability`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObservabilityCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "observability";

/// Observability setup failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservabilityError {
    /// RED STUB only.
    NotImplemented,
    /// Exporter/configuration failure (never contains secret material).
    Exporter(String),
}

impl fmt::Display for ObservabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotImplemented => f.write_str("not implemented"),
            Self::Exporter(detail) => write!(f, "observability exporter error: {detail}"),
        }
    }
}

impl std::error::Error for ObservabilityError {}

/// Result alias for observability setup.
pub type ObservabilityResult<T> = Result<T, ObservabilityError>;

/// Reuse a valid incoming ULID Correlation-ID, otherwise generate a new one.
#[must_use]
pub fn resolve_correlation_id(_incoming: Option<&str>) -> CorrelationId {
    // RED STUB: ignores the incoming value.
    CorrelationId::generate()
}

/// A request span carrying `correlation_id` for every log record inside it.
#[must_use]
pub fn request_span(_correlation_id: &CorrelationId) -> tracing::Span {
    // RED STUB: no span and therefore no correlation_id on records.
    tracing::Span::none()
}

/// Build a JSON tracing subscriber with the current span's fields attached.
pub fn json_subscriber<W>(writer: W) -> impl tracing::Subscriber + Send + Sync + 'static
where
    W: for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .json()
        .with_current_span(true)
        .with_span_list(false)
        .with_writer(writer)
        .with_max_level(tracing::Level::TRACE)
        .finish()
}

/// Guard for an initialized tracing/OTLP pipeline; shutting it down flushes spans.
#[derive(Debug)]
pub struct TracingGuard {
    _private: (),
}

impl TracingGuard {
    /// Flush and shut down the tracing pipeline.
    pub fn shutdown(self) -> ObservabilityResult<()> {
        Ok(())
    }
}

/// Initialize JSON logging plus an OTLP trace exporter to `endpoint`.
pub fn init_otlp_tracing(
    _endpoint: &str,
    _service_name: &str,
) -> ObservabilityResult<TracingGuard> {
    // RED STUB: no exporter yet.
    Err(ObservabilityError::NotImplemented)
}
