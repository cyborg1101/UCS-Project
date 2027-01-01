//! Layer 8 — `Idempotency-Key` mandatory for `POST`, `PATCH` and `DELETE`
//! (`IDM-07`; SAD v3.2 §11.1, §11.3; plan §5.9).
//!
//! The header is validated with `ums_idempotency::IdemKey` (non-empty, at most 255
//! bytes, no control character) and published to the handler as the `Idempotency`
//! extension. A missing, blank or malformed key is refused with `400`
//! `problem+json` (`KERNEL-001`) before any handler or transaction runs. The
//! claim, replay and the `Idempotency-Replayed` marker stay with the idempotency
//! store (`PF-T10`) and the composition root (`ISSUE-PF17-06`).
//!
//! trace: PF-T17, IDM-07, SAD-11.1, SAD-11.3

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use ums_idempotency::IdemKey;

use crate::middleware::correlation::Correlation;
use crate::middleware::problem;
use crate::middleware::stack::StackState;
use crate::middleware::IDEMPOTENCY_HEADER;

/// The validated `Idempotency-Key` of one write request, set by layer 8.
#[derive(Debug, Clone)]
pub struct Idempotency(pub IdemKey);

/// Whether `method` is a write that needs an `Idempotency-Key` (SAD v3.2 §11.1).
#[must_use]
pub fn requires_key(method: &Method) -> bool {
    matches!(*method, Method::POST | Method::PATCH | Method::DELETE)
}

/// Layer 8: refuse a write without a valid `Idempotency-Key`.
pub async fn layer(
    State(state): State<Arc<StackState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path().to_string();
    if state.settings.is_public(request.method(), &path) || !requires_key(request.method()) {
        return next.run(request).await;
    }
    let correlation_id = Correlation::of(request.extensions());
    let raw = request
        .headers()
        .get(IDEMPOTENCY_HEADER)
        .and_then(|value| value.to_str().ok());
    let key = match raw.map(IdemKey::new) {
        Some(Ok(key)) => key,
        Some(Err(_)) | None => {
            return problem::response(StatusCode::BAD_REQUEST, &correlation_id);
        }
    };
    request.extensions_mut().insert(Idempotency(key));
    next.run(request).await
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use axum::http::Method;

    use super::requires_key;

    // trace: PF-T17, IDM-07, SAD-11.1
    #[test]
    fn only_the_three_write_methods_need_a_key() {
        for method in [Method::POST, Method::PATCH, Method::DELETE] {
            assert!(requires_key(&method), "{method} is a write");
        }
        for method in [Method::GET, Method::HEAD, Method::OPTIONS, Method::PUT] {
            assert!(!requires_key(&method), "{method} needs no key");
        }
    }
}
