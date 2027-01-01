//! Assembly of the §5.14 middleware stack (`PF-T17`; `DEC-PF-16` / ADR-52).
//!
//! One call to [`stack`] wraps a router with the nine layers in the order the
//! plan fixes. The composition root (`PF-T19`) calls it for the `api` role with
//! `ums_config::Settings`; the acceptance tests call it around probe routes.
//!
//! trace: PF-T17, KRN-04, KRN-05, KRN-06, KRN-08, IDM-07, DEC-PF-16, DEC-PF-18, ADR-52

use std::fmt;
use std::sync::Arc;

use axum::http::Method;
use axum::middleware::from_fn_with_state;
use axum::Router;
use ums_authn::AuthnDeps;
use ums_cache::RateLimiter;
use ums_config::MiddlewareSettings;
use ums_observability::metrics::Metrics;

use crate::middleware::quota::ConcurrencyQuota;
use crate::middleware::{
    authn, body_limit, correlation, idempotency, is_canonical_path, matches_prefix, panic_capture,
    quota, rate_limit, tenant, timeout, CONCURRENCY_QUOTA_TOTAL, EXAM_QUOTA_RESERVED,
};

/// Paths that need no credentials (SAD v3.2 §7.1: in PF only health, readiness
/// and metrics exist). A later task adds the public login/portal paths.
pub const DEFAULT_PUBLIC_PREFIXES: [&str; 2] = ["/health", "/metrics"];

/// Configuration of the `ums-server` middleware stack: the `ums-config` group
/// (`DEC-PF-18`, `DEC-PF-20`, `DEC-PF-21`) plus the PF-wide quota numbers
/// (`DEC-PF-16`) and the two path lists that are not owner decisions.
#[derive(Debug, Clone)]
pub struct StackSettings {
    /// The `ums-config` middleware group: route groups and request timeout.
    pub config: MiddlewareSettings,
    /// Total in-flight permits per instance (`DEC-PF-16`: 512).
    pub quota_total: usize,
    /// Permits reserved for the exam group (`DEC-PF-16`: 256).
    pub exam_quota_reserved: usize,
    /// Path prefixes served without credentials.
    pub public_prefixes: Vec<String>,
    /// Path prefixes exempt from the rate limit (SAD v3.2 §11.2: `/sync/v1`
    /// delivery and the return event; empty until the sync contract names them,
    /// `ISSUE-PF17-07`).
    pub rate_limit_exempt_prefixes: Vec<String>,
}

impl Default for StackSettings {
    fn default() -> Self {
        Self {
            config: MiddlewareSettings::default(),
            quota_total: CONCURRENCY_QUOTA_TOTAL,
            exam_quota_reserved: EXAM_QUOTA_RESERVED,
            public_prefixes: DEFAULT_PUBLIC_PREFIXES
                .iter()
                .map(|prefix| (*prefix).to_string())
                .collect(),
            rate_limit_exempt_prefixes: Vec::new(),
        }
    }
}

impl StackSettings {
    /// Whether `method` on `path` is served without credentials (and without a
    /// rate limit). Only `GET` and `HEAD` are public, and only on a canonical
    /// path: a probe prefix never exempts a write (`IDM-07`, SAD v3.2 §7.1).
    #[must_use]
    pub fn is_public(&self, method: &Method, path: &str) -> bool {
        matches!(*method, Method::GET | Method::HEAD)
            && is_canonical_path(path)
            && matches_prefix(path, &self.public_prefixes)
    }

    /// Whether `path` is exempt from the rate limit (SAD v3.2 §11.2).
    #[must_use]
    pub fn is_rate_limit_exempt(&self, path: &str) -> bool {
        matches_prefix(path, &self.rate_limit_exempt_prefixes)
    }
}

/// Everything the stack needs, injected by the composition root (SAD v3.2 §7.3:
/// constructor injection with `Arc`, no DI framework).
#[derive(Clone)]
pub struct MiddlewareDeps {
    /// Authentication dependencies (`ums-authn`, `PF-T14`).
    pub authn: AuthnDeps,
    /// Rate limiter with its local fallback (`ums-cache`, `PF-T09`).
    pub rate_limiter: Arc<RateLimiter>,
    /// Process metrics registry (`ums-observability`, `DEC-PF-10`).
    pub metrics: Arc<Metrics>,
    /// Middleware configuration.
    pub settings: StackSettings,
}

impl fmt::Debug for MiddlewareDeps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MiddlewareDeps")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

/// Per-instance state shared by the layers.
pub struct StackState {
    pub(crate) authn: AuthnDeps,
    pub(crate) rate_limiter: Arc<RateLimiter>,
    pub(crate) metrics: Arc<Metrics>,
    pub(crate) settings: StackSettings,
    pub(crate) quota: ConcurrencyQuota,
}

impl fmt::Debug for StackState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StackState")
            .field("settings", &self.settings)
            .field("quota", &self.quota)
            .finish_non_exhaustive()
    }
}

impl StackState {
    fn new(deps: MiddlewareDeps) -> Self {
        let quota =
            ConcurrencyQuota::new(deps.settings.quota_total, deps.settings.exam_quota_reserved);
        Self {
            authn: deps.authn,
            rate_limiter: deps.rate_limiter,
            metrics: deps.metrics,
            settings: deps.settings,
            quota,
        }
    }
}

/// Wrap `router` with the nine §5.14 layers, outermost first.
///
/// `axum::Router::layer` makes the layer added last the outermost one, so the
/// layers are applied from 9 back to 1: the correlation id wraps everything,
/// including the responses produced by the other layers.
pub fn stack(router: Router, deps: MiddlewareDeps) -> Router {
    let state = Arc::new(StackState::new(deps));
    router
        // 9. Request timeout and cancellation
        .layer(from_fn_with_state(state.clone(), timeout::layer))
        // 8. Idempotency-Key mandatory for POST, PATCH, DELETE
        .layer(from_fn_with_state(state.clone(), idempotency::layer))
        // 7. Rate limit
        .layer(from_fn_with_state(state.clone(), rate_limit::layer))
        // 6. Tenant
        .layer(from_fn_with_state(state.clone(), tenant::layer))
        // 5. Authentication via ums-authn
        .layer(from_fn_with_state(state.clone(), authn::layer))
        // 4. Concurrency quota (DEC-PF-16: before authentication)
        .layer(from_fn_with_state(state.clone(), quota::layer))
        // 3. Panic capture
        .layer(from_fn_with_state(state.clone(), panic_capture::layer))
        // 2. Body size limit
        .layer(from_fn_with_state(state.clone(), body_limit::layer))
        // 1. Correlation-ID
        .layer(from_fn_with_state(state, correlation::layer))
}
