//! The `Cache` port, the Valkey adapter, and the cache-aside helper
//! (SAD 14.1, 14.4; plan 5.7).

use std::time::Duration;

use async_trait::async_trait;

use crate::{CacheError, CacheKey, Ttl};

/// The cache port. Implementations must be cheap to share across tasks.
#[async_trait]
pub trait Cache: Send + Sync {
    /// Read a key; `None` on a miss.
    async fn get(&self, key: &CacheKey) -> Result<Option<Vec<u8>>, CacheError>;

    /// Write a key with a mandatory TTL.
    async fn set(&self, key: &CacheKey, value: &[u8], ttl: Ttl) -> Result<(), CacheError>;

    /// Write a key only if absent (`SET NX EX`), returning whether it was set.
    async fn set_nx_ex(&self, key: &CacheKey, value: &[u8], ttl: Ttl) -> Result<bool, CacheError>;

    /// Delete a key.
    async fn delete(&self, key: &CacheKey) -> Result<(), CacheError>;

    /// Increment a fixed-window counter, setting the window TTL on creation.
    async fn incr_window(&self, key: &CacheKey, ttl: Ttl) -> Result<i64, CacheError>;
}

/// The Valkey-backed `Cache` adapter (`redis` 1.8, ADR-40).
#[derive(Debug)]
pub struct ValkeyCache;

impl ValkeyCache {
    /// Connect to Valkey with a bounded timeout (plan 5.7, ADR-40).
    pub fn connect(_url: &str, _timeout: Duration) -> Result<Self, CacheError> {
        // TODO(PF-T09 green): build the redis client and connection manager.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }
}

#[async_trait]
impl Cache for ValkeyCache {
    async fn get(&self, _key: &CacheKey) -> Result<Option<Vec<u8>>, CacheError> {
        // TODO(PF-T09 green): GET with the configured timeout.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    async fn set(&self, _key: &CacheKey, _value: &[u8], _ttl: Ttl) -> Result<(), CacheError> {
        // TODO(PF-T09 green): SET with mandatory EX.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    async fn set_nx_ex(
        &self,
        _key: &CacheKey,
        _value: &[u8],
        _ttl: Ttl,
    ) -> Result<bool, CacheError> {
        // TODO(PF-T09 green): SET NX EX and return whether the key was acquired.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    async fn delete(&self, _key: &CacheKey) -> Result<(), CacheError> {
        // TODO(PF-T09 green): DEL.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }

    async fn incr_window(&self, _key: &CacheKey, _ttl: Ttl) -> Result<i64, CacheError> {
        // TODO(PF-T09 green): atomic INCR + EXPIRE window counter.
        Err(CacheError::Unavailable("not implemented".to_string()))
    }
}

/// Cache-aside read: return the cached value, or load it from `source`, store
/// it with `ttl`, and return it (SAD 14.1; `CCH-01`).
///
/// When the cache is unavailable the caller still continues with `source`
/// (SAD 14.4; `CCH-03`).
pub async fn cache_aside<C, F, Fut>(
    _cache: &C,
    _key: &CacheKey,
    _ttl: Ttl,
    _source: F,
) -> Result<Vec<u8>, CacheError>
where
    C: Cache + ?Sized,
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<Vec<u8>, CacheError>>,
{
    // TODO(PF-T09 green): get -> hit; miss -> source(), set, return; degrade to
    // source() when the cache call fails.
    Err(CacheError::Unavailable("not implemented".to_string()))
}
