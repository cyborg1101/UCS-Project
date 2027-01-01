//! Layer 5 — Authentication through `ums-authn` (SAD v3.2 §15.1, §7.4.3; `PF-T14`).
//!
//! The middleware builds `ums_authn::RequestParts` from the request and calls
//! `ums_authn::authenticate`: token signature and claims, DPoP proof (`htm`, `htu`,
//! `iat`, `ath`), Nonce window, revocation, single-use `jti` and the permission
//! scope all stay in `ums-authn`. On success the server-built `RequestContext` is
//! stored in the request extensions; on failure the `AuthnError` status is
//! answered as `problem+json`, with a fresh `DPoP-Nonce` header for a challenge
//! (`DEC-PF-06`).
//!
//! A public path (`/health`, `/metrics` in PF; `GET`/`HEAD` only, canonical path
//! only) passes without credentials.
//!
//! trace: PF-T17, KRN-06, SAD-15.1, SAD-7.4.3, DEC-PF-06

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use ums_authn::RequestParts;
use ums_problem::CorrelationId;

use crate::middleware::correlation::Correlation;
use crate::middleware::stack::StackState;
use crate::middleware::{problem, DPOP_NONCE_HEADER, IDEMPOTENCY_HEADER, RETRY_AFTER_SECONDS};

fn header(request: &Request, name: &str) -> Option<String> {
    request
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

/// The `htu` of the DPoP proof: scheme and host plus the request path.
///
/// RFC 9449 defines `htu` as the HTTP URI without query and fragment, so a
/// request target with a query string compares equal to a proof signed for the
/// bare path. TLS terminates at Nginx (SAD v3.2 §5.2), so the scheme is
/// `https`; the host comes from the `Host` header the proxy preserves (the
/// trusted-proxy assumption recorded in `ISSUE-PF17-08`).
fn request_uri(request: &Request) -> String {
    let host = header(request, "host").unwrap_or_else(|| "localhost".to_string());
    let path = request.uri().path();
    format!("https://{host}{path}")
}

fn request_parts(request: &Request, correlation_id: &CorrelationId) -> RequestParts {
    RequestParts {
        method: request.method().as_str().to_string(),
        uri: request_uri(request),
        authorization: header(request, "authorization"),
        dpop: header(request, "dpop"),
        correlation_id: Some(correlation_id.as_str().to_string()),
        idempotency_key: header(request, IDEMPOTENCY_HEADER),
    }
}

/// Layer 5: authenticate every non-public request and publish the server-built
/// `RequestContext`.
pub async fn layer(
    State(state): State<Arc<StackState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path().to_string();
    if state.settings.is_public(request.method(), &path) {
        return next.run(request).await;
    }
    let correlation_id = Correlation::of(request.extensions());
    let parts = request_parts(&request, &correlation_id);
    match ums_authn::authenticate(&parts, &state.authn).await {
        Ok(context) => {
            request.extensions_mut().insert(context);
            next.run(request).await
        }
        Err(error) => {
            let status = error.status();
            let mut response = problem::response(status, &correlation_id);
            if status == StatusCode::SERVICE_UNAVAILABLE {
                response = problem::with_retry_after(response, RETRY_AFTER_SECONDS);
            }
            if let Some(nonce) = error.challenge_nonce() {
                problem::insert_header(&mut response, DPOP_NONCE_HEADER, nonce);
            }
            if status == StatusCode::INTERNAL_SERVER_ERROR {
                tracing::error!(correlation_id = %correlation_id, "authentication failed internally");
            }
            response
        }
    }
}
