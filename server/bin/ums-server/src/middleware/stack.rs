//! Assembly of the §5.14 middleware stack (`PF-T17`; `DEC-PF-16` / ADR-52).
//!
//! One call to [`stack`] wraps a router with the nine layers in the order the
//! plan fixes. The composition root (`PF-T19`) calls it for the `api` role; the
//! acceptance tests call it around probe routes.
//!
//! trace: PF-T17, KRN-04, KRN-05, KRN-06, KRN-08, IDM-07, DEC-PF-16, ADR-52

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use ums_authn::AuthnDeps;
use ums_cache::RateLimiter;
use ums_config::RouteGroups;
use ums_observability::metrics::Metrics;

use crate::middleware::quota::ConcurrencyQuota;
use crate::middleware::{matches_prefix, CONCURRENCY_QUOTA_TOTAL, DEFAULT_REQUEST_TIMEOUT, EXAM_QUOTA_RESERVED};

/// Paths that need no credentials (SAD v3.2 §7.1: in PF only health, readiness
/// and metrics exist). A later task adds the public login/portal paths.
pub const DEFAULT_PUBLIC_PREFIXES: [&str; 2] = ["/health", "/metrics"];

/// Configuration of the middleware stack (SAD v3.2 §5.2, §7.1, §11.2; DEC-PF-16).
#[derive(Debug, Clone)]
pub struct MiddlewareSettings {
    /// Exam and upload route groups, read from `ums-config` (`PF-T17`).
    pub routes: RouteGroups,
    /// Total in-flight permits per instance (`DEC-PF-16`: 512).
    pub quota_total: usize,
    /// Permits reserved for the exam group (`DEC-PF-16`: 256).
    pub exam_quota_reserved: usize,
    /// Request timeout of layer 9.
    pub request_timeout: Duration,
    /// Path prefixes served without credentials.
    pub public_prefixes: Vec<String>,
    /// Path prefixes exempt from the rate limit (SAD v3.2 §11.2: `/sync/v1`
    /// delivery and the return event). Empty until the sync contract names them.
    pub rate_limit_exempt_prefixes: Vec<String>,
}

impl Default for MiddlewareSettings {
    fn default() -> Self {
        Self {
            routes: RouteGroups::default(),
            quota_total: CONCURRENCY_QUOTA_TOTAL,
            exam_quota_reserved: EXAM_QUOTA_RESERVED,
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            public_prefixes: DEFAULT_PUBLIC_PREFIXES
                .iter()
                .map(|prefix| (*prefix).to_string())
                .collect(),
            rate_limit_exempt_prefixes: Vec::new(),
        }
    }
}

impl MiddlewareSettings {
    /// Whether `path` is served without credentials (and without a rate limit).
    #[must_use]
    pub fn is_public(&self, path: &str) -> bool {
        matches_prefix(path, &self.public_prefixes)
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
    pub settings: MiddlewareSettings,
}

impl fmt::Debug for MiddlewareDeps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MiddlewareDeps")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

/// Per-instance state shared by the layers.
pub(crate) struct StackState {
    pub(crate) authn: AuthnDeps,
    pub(crate) rate_limiter: Arc<RateLimiter>,
    pub(crate) metrics: Arc<Metrics>,
    pub(crate) settings: MiddlewareSettings,
    pub(crate) quota: ConcurrencyQuota,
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
/// layers are applied from 9 back to 1: correlation-id ends up wrapping
/// everything, including the responses produced by the other layers.
#[must_use]
pub fn stack(router: Router, deps: MiddlewareDeps) -> Router {
    // RED stub (PF-T17): the public API exists, the §5.14 layers are not wired
    // yet. Green replaces this body with the nine `from_fn_with_state` layers.
    let state = Arc::new(StackState::new(deps));
    let _ = (
        &state.authn,
        &state.rate_limiter,
        &state.metrics,
        &state.settings,
        &state.quota,
    );
    router
}
