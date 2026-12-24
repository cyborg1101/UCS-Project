//! The `Cache` port, the Valkey adapter, and the cache-aside helper
//! (SAD 14.1, 14.4; plan 5.7).

use std::fmt;
use std::time::Duration;

use async_trait::async_trait;
use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use redis::FromRedisValue;

use crate::{CacheError, CacheKey, Ttl};

/// Lua script for an atomic fixed-window counter: increment the key and set
/// its TTL when the counter is created (or repair a key that lost its TTL, so
/// no counter can live without a TTL; SAD 14.2).
const INCR_WINDOW_LUA: &str = r"
local current = redis.call('INCR', KEYS[1])
if current == 1 or redis.call('TTL', KEYS[1]) < 0 then
  redis.call('EXPIRE', KEYS[1], ARGV[1])
end
return current
";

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
pub struct ValkeyCache {
    client: redis::Client,
    timeout: Duration,
    /// Created lazily inside the async methods because `connect` is
    /// synchronous and the connection manager requires a Tokio runtime.
    manager: tokio::sync::Mutex<Option<ConnectionManager>>,
}

impl fmt::Debug for ValkeyCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ValkeyCache")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl ValkeyCache {
    /// Connect to Valkey with a bounded timeout (plan 5.7, ADR-40).
    pub fn connect(url: &str, timeout: Duration) -> Result<Self, CacheError> {
        let client = redis::Client::open(url)
            .map_err(|error| CacheError::Unavailable(format!("invalid Valkey URL: {error}")))?;
        Ok(Self {
            client,
            timeout,
            manager: tokio::sync::Mutex::new(None),
        })
    }

    async fn connection(&self) -> Result<ConnectionManager, CacheError> {
        let mut guard = self.manager.lock().await;
        if let Some(manager) = guard.as_ref() {
            return Ok(manager.clone());
        }
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(self.timeout))
            .set_response_timeout(Some(self.timeout))
            .set_number_of_retries(0);
        let manager = ConnectionManager::new_lazy_with_config(self.client.clone(), config)
            .map_err(|error| CacheError::Unavailable(error.to_string()))?;
        *guard = Some(manager.clone());
        Ok(manager)
    }

    async fn execute<T>(&self, cmd: &redis::Cmd) -> Result<T, CacheError>
    where
        T: FromRedisValue,
    {
        let mut connection = self.connection().await?;
        match tokio::time::timeout(self.timeout, cmd.query_async::<T>(&mut connection)).await {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(error)) => Err(classify_redis_error(error)),
            Err(_) => Err(CacheError::Unavailable(
                "Valkey command timed out".to_string(),
            )),
        }
    }
}

/// Map a client error to the classified cache error: transport/timeout errors
/// are retryable outages (`Unavailable`), while server, protocol or
/// configuration errors are a `Backend` failure that a retry will not fix.
fn classify_redis_error(error: redis::RedisError) -> CacheError {
    if error.is_io_error()
        || error.is_connection_dropped()
        || error.is_timeout()
        || error.is_unrecoverable_error()
    {
        CacheError::Unavailable(error.to_string())
    } else {
        CacheError::Backend(error.to_string())
    }
}

fn ttl_seconds(ttl: Ttl) -> u64 {
    let duration = ttl.as_duration();
    let whole = duration.as_secs();
    if duration.subsec_nanos() > 0 {
        whole.saturating_add(1)
    } else {
        whole.max(1)
    }
}

#[async_trait]
impl Cache for ValkeyCache {
    async fn get(&self, key: &CacheKey) -> Result<Option<Vec<u8>>, CacheError> {
        let mut cmd = redis::cmd("GET");
        cmd.arg(key.as_str());
        self.execute::<Option<Vec<u8>>>(&cmd).await
    }

    async fn set(&self, key: &CacheKey, value: &[u8], ttl: Ttl) -> Result<(), CacheError> {
        let mut cmd = redis::cmd("SET");
        cmd.arg(key.as_str())
            .arg(value)
            .arg("EX")
            .arg(ttl_seconds(ttl));
        let _: redis::Value = self.execute(&cmd).await?;
        Ok(())
    }

    async fn set_nx_ex(&self, key: &CacheKey, value: &[u8], ttl: Ttl) -> Result<bool, CacheError> {
        let mut cmd = redis::cmd("SET");
        cmd.arg(key.as_str())
            .arg(value)
            .arg("NX")
            .arg("EX")
            .arg(ttl_seconds(ttl));
        let response: Option<String> = self.execute(&cmd).await?;
        Ok(response.is_some())
    }

    async fn delete(&self, key: &CacheKey) -> Result<(), CacheError> {
        let mut cmd = redis::cmd("DEL");
        cmd.arg(key.as_str());
        let _: i64 = self.execute(&cmd).await?;
        Ok(())
    }

    async fn incr_window(&self, key: &CacheKey, ttl: Ttl) -> Result<i64, CacheError> {
        let mut cmd = redis::cmd("EVAL");
        cmd.arg(INCR_WINDOW_LUA)
            .arg(1)
            .arg(key.as_str())
            .arg(ttl_seconds(ttl));
        self.execute::<i64>(&cmd).await
    }
}

/// Cache-aside read: return the cached value, or load it from `source`, store
/// it with `ttl`, and return it (SAD 14.1; `CCH-01`).
///
/// When the cache is unavailable the caller still continues with `source`
/// (SAD 14.4; `CCH-03`). The source has its own error type `E`, so a source
/// failure keeps its domain meaning; cache errors never replace it.
pub async fn cache_aside<C, F, Fut, E>(
    cache: &C,
    key: &CacheKey,
    ttl: Ttl,
    source: F,
) -> Result<Vec<u8>, E>
where
    C: Cache + ?Sized,
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<Vec<u8>, E>>,
{
    match cache.get(key).await {
        Ok(Some(value)) => return Ok(value),
        Ok(None) => {}
        Err(error) => {
            tracing::warn!(%error, key = %key, "cache read failed; loading from source");
        }
    }
    let value = source().await?;
    if let Err(error) = cache.set(key, &value, ttl).await {
        tracing::warn!(%error, key = %key, "cache write failed; returning the source value");
    }
    Ok(value)
}
