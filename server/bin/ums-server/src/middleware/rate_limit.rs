//! Layer 7 — Rate limit through `ums-cache::RateLimiter` (SAD v3.2 §11.2; `PF-T09`).
//!
//! The class is chosen by path: `/sync/v1` is the per (tenant, device) sync class,
//! everything else the per (tenant, user) api class. The key is the tenant of the
//! verified token and the subject of the verified token; no client value enters it.
//! A denied request is `429` `problem+json` (`KERNEL-003`) with `Retry-After`.
//!
//! Because the layer runs after authentication (plan §5.14, ADR-52), an
//! unauthenticated request consumes nothing from any user's limit (`KRN-06`), and a
//! public path (no tenant) is not rate limited here (Nginx limits those, SAD §5.2).
//!
//! trace: PF-T17, KRN-06, SAD-11.2, ADR-52

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use ums_authn::RequestContext;
use ums_cache::RateLimitClass;

use crate::middleware::correlation::Correlation;
use crate::middleware::problem;
use crate::middleware::stack::StackState;
use crate::middleware::tenant::TenantContext;

/// The rate-limit class of a path (SAD v3.2 §11.2).
#[must_use]
pub fn class_for(path: &str) -> RateLimitClass {
    if path == "/sync/v1" || path.starts_with("/sync/v1/") {
        RateLimitClass::Sync
    } else {
        RateLimitClass::Api
    }
}

/// The subject of the limit: the device for the sync class (falling back to the
/// user when the token carries no device), the user otherwise.
fn subject_for(class: RateLimitClass, context: &RequestContext) -> String {
    match class {
        RateLimitClass::Sync => context
            .device_id
            .map(|device| device.to_string())
            .unwrap_or_else(|| context.user_id.to_string()),
        _ => context.user_id.to_string(),
    }
}

/// Layer 7: check the request against the tenant's limit of its class.
pub async fn layer(State(state): State<Arc<StackState>>, request: Request, next: Next) -> Response {
    let Some(context) = request.extensions().get::<RequestContext>().cloned() else {
        return next.run(request).await;
    };
    let path = request.uri().path().to_string();
    let tenant_id = request
        .extensions()
        .get::<TenantContext>()
        .map_or(context.tenant_id, |tenant| tenant.tenant_id);
    let class = class_for(&path);
    let subject = subject_for(class, &context);
    let exempt = state.settings.is_rate_limit_exempt(&path);

    let decision = state
        .rate_limiter
        .check_exempt(class, &tenant_id.to_string(), &subject, exempt)
        .await;
    if decision.allowed {
        return next.run(request).await;
    }

    let correlation_id = Correlation::of(request.extensions());
    let seconds = decision.retry_after_seconds.unwrap_or(1).to_string();
    problem::with_retry_after(
        problem::response(StatusCode::TOO_MANY_REQUESTS, &correlation_id),
        &seconds,
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use ums_cache::RateLimitClass;

    use super::class_for;

    // trace: PF-T17, KRN-06, SAD-11.2
    #[test]
    fn the_sync_gateway_is_its_own_class() {
        assert_eq!(class_for("/sync/v1"), RateLimitClass::Sync);
        assert_eq!(class_for("/sync/v1/batch"), RateLimitClass::Sync);
        assert_eq!(class_for("/sync/v10"), RateLimitClass::Api);
        assert_eq!(class_for("/api/v1/probe"), RateLimitClass::Api);
        assert_eq!(class_for("/bff/v1/student/home"), RateLimitClass::Api);
    }
}
