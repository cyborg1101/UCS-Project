//! Mandatory key TTL (`Ttl`, SAD 14.2).
//!
//! Every key written to Valkey carries a TTL; a TTL-less write is rejected
//! (`CCH-09`).

use std::time::Duration;

use crate::CacheError;

/// A validated, non-zero key lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ttl(Duration);

impl Ttl {
    /// Build a TTL, rejecting `Duration::ZERO` with `CacheError::InvalidTtl`
    /// (SAD 14.2; `CCH-09`).
    pub fn new(ttl: Duration) -> Result<Self, CacheError> {
        if ttl.is_zero() {
            Err(CacheError::InvalidTtl)
        } else {
            Ok(Self(ttl))
        }
    }

    /// The TTL in whole seconds.
    #[must_use]
    pub fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }

    /// The TTL as a `Duration`.
    #[must_use]
    pub fn as_duration(&self) -> Duration {
        self.0
    }
}
