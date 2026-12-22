//! `ums-observability` — JSON tracing, OpenTelemetry export and metrics
//! (SAD v3.2 §24.1, §13.6; plan PF-T03 §5.3; `DEC-PF-10` / ADR-47).
#![forbid(unsafe_code)]
#![allow(unused_crate_dependencies)]

pub mod metrics;

use std::fmt;
use std::time::Duration;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::runtime::Tokio;
use opentelemetry_sdk::trace::span_processor_with_async_runtime::BatchSpanProcessor;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_subscriber::layer::SubscriberExt;

use ums_problem::CorrelationId;

/// Structural marker for a capability owned by `ums-observability`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ObservabilityCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "observability";

/// Observability setup failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObservabilityError {
    /// Exporter/configuration failure (never contains secret material).
    Exporter(String),
}

impl fmt::Display for ObservabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exporter(detail) => write!(f, "observability exporter error: {detail}"),
        }
    }
}

impl std::error::Error for ObservabilityError {}

/// Result alias for observability setup.
pub type ObservabilityResult<T> = Result<T, ObservabilityError>;

/// Reuse a valid incoming ULID Correlation-ID, otherwise generate a new one.
#[must_use]
pub fn resolve_correlation_id(incoming: Option<&str>) -> CorrelationId {
    incoming
        .and_then(CorrelationId::parse)
        .unwrap_or_else(CorrelationId::generate)
}

/// A request span carrying `correlation_id` for every log record inside it.
#[must_use]
pub fn request_span(correlation_id: &CorrelationId) -> tracing::Span {
    tracing::info_span!("request", correlation_id = %correlation_id)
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
pub struct TracingGuard {
    provider: Option<SdkTracerProvider>,
}

impl fmt::Debug for TracingGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TracingGuard")
            .field("initialized", &self.provider.is_some())
            .finish()
    }
}

impl TracingGuard {
    /// Flush and shut down the tracing pipeline.
    ///
    /// # Errors
    /// Returns [`ObservabilityError::Exporter`] if the provider cannot flush.
    pub fn shutdown(mut self) -> ObservabilityResult<()> {
        if let Some(provider) = self.provider.take() {
            provider
                .shutdown()
                .map_err(|err| ObservabilityError::Exporter(err.to_string()))?;
        }
        Ok(())
    }
}

/// Initialize JSON logging plus an OTLP trace exporter to `endpoint`.
///
/// # Errors
/// Returns [`ObservabilityError::Exporter`] when the exporter or global subscriber
/// cannot be installed.
pub fn init_otlp_tracing(endpoint: &str, service_name: &str) -> ObservabilityResult<TracingGuard> {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint.to_string())
        .with_timeout(Duration::from_secs(5))
        .build()
        .map_err(|err| ObservabilityError::Exporter(err.to_string()))?;
    let resource = opentelemetry_sdk::Resource::builder()
        .with_service_name(service_name.to_string())
        .build();
    // The thread-based batch processor has no Tokio context for the tonic
    // exporter; use the async-runtime processor on the caller's runtime.
    let batch = BatchSpanProcessor::builder(exporter, Tokio).build();
    let provider = SdkTracerProvider::builder()
        .with_resource(resource)
        .with_span_processor(batch)
        .build();
    let tracer = provider.tracer("ums-observability");
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);
    let fmt_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_current_span(true)
        .with_span_list(false);
    let subscriber = tracing_subscriber::registry()
        .with(fmt_layer)
        .with(telemetry);
    tracing::subscriber::set_global_default(subscriber)
        .map_err(|err| ObservabilityError::Exporter(err.to_string()))?;
    Ok(TracingGuard {
        provider: Some(provider),
    })
}
