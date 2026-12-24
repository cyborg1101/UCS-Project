//! `ums-cache` - Valkey, the local LRU, rate limits, and the revocation pulse.
//!
//! PF-T09 scope (plan 5.7, SAD 11.2, 14.1-14.4; ADR-40): cache-aside over
//! Valkey, `SET NX EX` tickets, non-critical rate limits with a local fallback,
//! the first `jti` layer and the revocation pulse.
//!
//! RED phase: public contracts and compiling stubs only (`// TODO(PF-T09 green)`);
//! no real cache behaviour is implemented yet.
#![forbid(unsafe_code)]
// Phase 0 crates encode SAD 10.3/10.5 dependency edges; declared-but-unused
// dependencies remain intentional for the platform edges.
#![allow(unused_crate_dependencies)]

mod cache;
mod error;
mod key;
mod lru;
mod rate_limit;
mod revocation;
mod ttl;

pub use cache::{cache_aside, Cache, ValkeyCache};
pub use error::CacheError;
pub use key::CacheKey;
pub use lru::{CacheClock, LocalLru, SystemClock, PERMISSION_SCOPE_TTL};
pub use rate_limit::{
    RateLimitClass, RateLimitConfig, RateLimitDecision, RateLimiter, API_DEFAULT_PER_MINUTE,
    LOGIN_ALLOWED_NAT_DEFAULT_PER_MINUTE, LOGIN_OTHER_DEFAULT_PER_MINUTE,
    PAYMENT_UPLOAD_DEFAULT_PER_HOUR, PORTAL_CODE_DEFAULT_PER_MINUTE, SYNC_DEFAULT_PER_MINUTE,
    WS_TICKET_DEFAULT_PER_MINUTE,
};
pub use revocation::{RevocationPulse, RevocationSource, DEFAULT_REVOCATION_SYNC_INTERVAL};
pub use ttl::Ttl;

/// Structural marker for a capability owned by `ums-cache` (no logic in Phase 0).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheCapability;

/// Capability marker used by `xtask check-arch` to prove the crate is a real unit.
pub const CAPABILITY: &str = "cache";
