//! Layer 3 — Panic capture (SAD v3.2 §7.5, §10.4; `KRN-05`).
//!
//! A panic in a handler or in a later layer is caught at the request boundary: the
//! response is `500` `problem+json` with no internal detail (`Problem::internal`),
//! `ucs_captured_panics_total` is incremented, and the process keeps serving. The
//! panic payload is never logged or echoed (it can carry request data, S-09).
//!
//! Requires `panic = "unwind"` (workspace `[profile.release]`, SAD v3.2 §10.4).
//!
//! trace: PF-T17, KRN-05, SAD-7.5, SAD-10.4, S-09

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use futures_util::FutureExt as _;

use crate::middleware::correlation::Correlation;
use crate::middleware::problem;
use crate::middleware::stack::StackState;

/// Layer 3: catch a panic, count it and answer `500` `problem+json`.
pub async fn layer(State(state): State<Arc<StackState>>, request: Request, next: Next) -> Response {
    let correlation_id = Correlation::of(request.extensions());
    match AssertUnwindSafe(next.run(request)).catch_unwind().await {
        Ok(response) => response,
        Err(_payload) => {
            state.metrics.inc_captured_panics();
            tracing::error!(
                correlation_id = %correlation_id,
                "a handler panicked; the request answered 500 and the process continues"
            );
            problem::response(StatusCode::INTERNAL_SERVER_ERROR, &correlation_id)
        }
    }
}
