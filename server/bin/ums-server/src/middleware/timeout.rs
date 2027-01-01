//! Layer 9 — Request timeout and cancellation (`DEC-PF-21`; SAD v3.2 §7.5, §13.3).
//!
//! The timeout comes from the `ums-config` middleware group (`UMS_REQUEST_TIMEOUT_MS`,
//! default 45 s, below the Nginx `proxy_read_timeout` of 75 s). A request that
//! outlives it is cancelled — its future is dropped, so an open transaction rolls
//! back (`PF-T08`) and the quota permit of layer 4 is released — and answered with
//! `504` `problem+json` (`KERNEL-005`) carrying the correlation id.
//!
//! trace: PF-T17, DEC-PF-21, SAD-7.5, SAD-13.3

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

use crate::middleware::correlation::Correlation;
use crate::middleware::problem;
use crate::middleware::stack::StackState;

/// Layer 9: bound the request with the configured timeout.
pub async fn layer(State(state): State<Arc<StackState>>, request: Request, next: Next) -> Response {
    let correlation_id = Correlation::of(request.extensions());
    let timeout = state.settings.config.request_timeout();
    match tokio::time::timeout(timeout, next.run(request)).await {
        Ok(response) => response,
        Err(_) => {
            tracing::warn!(
                correlation_id = %correlation_id,
                "the request exceeded the configured timeout and was cancelled"
            );
            problem::response(StatusCode::GATEWAY_TIMEOUT, &correlation_id)
        }
    }
}
