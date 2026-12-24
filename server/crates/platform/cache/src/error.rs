//! Cache error classification (SAD 11.1, 14.4).
//!
//! Valkey is never a source of truth (P-03): a cache error is classified so the
//! caller can continue without the cache, and so HTTP callers can distinguish a
//! backend outage (`503` + `Retry-After`) from a rejected key/TTL (`400`).

use std::fmt;

/// Classification of `ums-cache` failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheError {
    /// Valkey is unreachable, stopped, or timed out. Callers continue without
    /// the cache (SAD 14.4; `CCH-03`).
    Unavailable(String),
    /// The key was rejected (empty or colon-containing segment, or version 0;
    /// SAD 14.2).
    InvalidKey(String),
    /// The TTL was rejected (every key carries a non-zero TTL; SAD 14.2;
    /// `CCH-09`).
    InvalidTtl,
    /// Any other backend/protocol/programming failure.
    Backend(String),
}

impl CacheError {
    /// Stable machine-readable error code for logs and metrics.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unavailable(_) => "cache_unavailable",
            Self::InvalidKey(_) => "cache_invalid_key",
            Self::InvalidTtl => "cache_invalid_ttl",
            Self::Backend(_) => "cache_backend",
        }
    }

    /// HTTP status to classify the failure with (SAD 11.1).
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::Unavailable(_) | Self::Backend(_) => 503,
            Self::InvalidKey(_) | Self::InvalidTtl => 400,
        }
    }

    /// `Retry-After` value in seconds, if the failure is transient.
    #[must_use]
    pub fn retry_after_seconds(&self) -> Option<u32> {
        match self {
            Self::Unavailable(_) | Self::Backend(_) => Some(1),
            Self::InvalidKey(_) | Self::InvalidTtl => None,
        }
    }
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(f, "cache unavailable: {detail}"),
            Self::InvalidKey(detail) => write!(f, "invalid cache key: {detail}"),
            Self::InvalidTtl => write!(f, "invalid cache TTL: a non-zero TTL is required"),
            Self::Backend(detail) => write!(f, "cache backend error: {detail}"),
        }
    }
}

impl std::error::Error for CacheError {}
