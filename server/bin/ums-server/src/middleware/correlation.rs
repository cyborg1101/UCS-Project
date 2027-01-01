//! Layer 1 — Correlation-ID (SAD v3.2 §12.4, §11.3; `OBS-02`).
//!
//! A well-formed incoming ULID is reused, anything else is replaced by a fresh
//! server ULID (`ums_observability::resolve_correlation_id`). The resolved value is
//! stored in the request extensions for every later layer and response, echoed in
//! the `x-correlation-id` response header, and carried by the request tracing span.
//!
//! Layer 1 also refuses a non-canonical request path (`//`, `.`, `..`, `\`) with
//! `400` `problem+json` before any classification looks at it, so a public or
//! exam prefix can never be matched on a path the router would read differently
//! (`S-09`).
//!
//! trace: PF-T17, SAD-12.4, SAD-11.3, OBS-02, S-09

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument as _;
use ums_problem::CorrelationId;

use crate::middleware::stack::StackState;
use crate::middleware::{is_canonical_path, problem, CORRELATION_HEADER};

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

/// Layer 1: honour a valid incoming ULID, otherwise generate one, and echo it.
pub async fn layer(
    State(state): State<Arc<StackState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let _ = &state;
    let incoming = request
        .headers()
        .get(CORRELATION_HEADER)
        .and_then(|value| value.to_str().ok());
    let correlation_id = ums_observability::resolve_correlation_id(incoming);
    request
        .extensions_mut()
        .insert(Correlation(correlation_id.clone()));

    let span = ums_observability::request_span(&correlation_id);
    let mut response = if is_canonical_path(request.uri().path()) {
        next.run(request).instrument(span).await
    } else {
        tracing::warn!(
            correlation_id = %correlation_id,
            "a non-canonical request path was refused before classification"
        );
        problem::response(StatusCode::BAD_REQUEST, &correlation_id)
    };
    if let Ok(value) = HeaderValue::from_str(correlation_id.as_str()) {
        response.headers_mut().insert(
            axum::http::HeaderName::from_static(CORRELATION_HEADER),
            value,
        );
    }
    response
}
