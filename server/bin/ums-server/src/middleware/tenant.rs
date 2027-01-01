//! Layer 6 — Tenant (SAD v3.2 §7.4.3, §15.1; invariant 3).
//!
//! The tenant scope of a request is the one inside the verified access token
//! (`ums_authn::RequestContext`). No client header, body field or query parameter
//! can set or change it: a client-supplied tenant value is never read.
//!
//! A non-public request that reaches this layer without a verified context is a
//! wiring defect, so the layer fails closed with `500` rather than letting the
//! request continue without a tenant scope.
//!
//! trace: PF-T17, KRN-06, SAD-7.4.3, SAD-15.1

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use ums_authn::RequestContext;
use uuid::Uuid;

use crate::middleware::correlation::Correlation;
use crate::middleware::problem;
use crate::middleware::stack::StackState;

/// The tenant scope the server built from the verified access token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantContext {
    /// Tenant id from the verified access token.
    pub tenant_id: Uuid,
}

/// Layer 6: publish the tenant of the verified token and refuse a non-public
/// request that has no verified context.
pub async fn layer(
    State(state): State<Arc<StackState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let tenant_id = request
        .extensions()
        .get::<RequestContext>()
        .map(|context| context.tenant_id);
    match tenant_id {
        Some(tenant_id) => {
            request.extensions_mut().insert(TenantContext { tenant_id });
            next.run(request).await
        }
        None => {
            let method = request.method().clone();
            let path = request.uri().path().to_string();
            if state.settings.is_public(&method, &path) {
                return next.run(request).await;
            }
            let correlation_id = Correlation::of(request.extensions());
            tracing::error!(
                correlation_id = %correlation_id,
                "a non-public request reached the tenant layer without a verified context"
            );
            problem::response(StatusCode::INTERNAL_SERVER_ERROR, &correlation_id)
        }
    }
}
