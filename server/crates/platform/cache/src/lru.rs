//! The local in-memory LRU with an injected clock (first `jti` layer; SAD 14.3,
//! plan 5.7).

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// The 60 s permission-scope cache TTL (SAD 7.4.1; plan 5.7).
pub const PERMISSION_SCOPE_TTL: Duration = Duration::from_secs(60);

/// Clock port for cache TTL expiry so tests never sleep (`CCH-06`).
pub trait CacheClock: Send + Sync + fmt::Debug {
    /// The current instant as seen by the cache.
    fn now(&self) -> SystemTime;
}

/// Wall-clock implementation of `CacheClock`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl CacheClock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// Thread-safe local LRU with TTL expiry driven by an injected `CacheClock`.
#[derive(Debug)]
pub struct LocalLru {
    _default_ttl: Duration,
    _capacity: usize,
    _clock: Arc<dyn CacheClock>,
}

impl LocalLru {
    /// Build a local LRU bounded to `capacity` entries with a default TTL.
    #[must_use]
    pub fn new(default_ttl: Duration, capacity: usize, clock: Arc<dyn CacheClock>) -> Self {
        Self {
            _default_ttl: default_ttl,
            _capacity: capacity,
            _clock: clock,
        }
    }

    /// Read a live entry, expiring it first if its TTL has elapsed (`CCH-06`).
    #[must_use]
    pub fn get(&self, _key: &str) -> Option<Vec<u8>> {
        // TODO(PF-T09 green): check expiry with the injected clock, update LRU order.
        None
    }

    /// Insert an entry with `ttl`, evicting the least-recently used entry at
    /// capacity.
    pub fn insert(&self, _key: &str, _value: Vec<u8>, _ttl: Duration) {
        // TODO(PF-T09 green): store value + expiry, evict at capacity.
    }

    /// Remove an entry, returning whether it was present.
    pub fn remove(&self, _key: &str) -> bool {
        // TODO(PF-T09 green): remove and report presence.
        false
    }

    /// Number of live entries.
    #[must_use]
    pub fn len(&self) -> usize {
        // TODO(PF-T09 green): count live entries.
        0
    }

    /// Whether there are no live entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        // TODO(PF-T09 green): delegate to len().
        true
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::{CacheClock, LocalLru, PERMISSION_SCOPE_TTL};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[derive(Debug)]
    struct TestClock {
        at: Mutex<SystemTime>,
    }

    impl TestClock {
        fn new() -> Self {
            Self {
                at: Mutex::new(UNIX_EPOCH + Duration::from_secs(1_700_000_000)),
            }
        }

        fn advance(&self, by: Duration) {
            let mut at = self.at.lock().unwrap_or_else(PoisonError::into_inner);
            *at += by;
        }
    }

    impl CacheClock for TestClock {
        fn now(&self) -> SystemTime {
            *self.at.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    // trace: PF-T09, CCH-06, SAD-14.3
    #[test]
    fn cch_06_lru_expires_after_permission_scope_ttl_with_injected_clock() {
        let clock = Arc::new(TestClock::new());
        let lru = LocalLru::new(PERMISSION_SCOPE_TTL, 128, clock.clone());

        lru.insert("user-1", b"scope".to_vec(), PERMISSION_SCOPE_TTL);
        assert_eq!(
            lru.get("user-1"),
            Some(b"scope".to_vec()),
            "an unexpired entry must be readable"
        );
        assert_eq!(lru.len(), 1);

        clock.advance(Duration::from_secs(59));
        assert_eq!(
            lru.get("user-1"),
            Some(b"scope".to_vec()),
            "59 s is still inside the 60 s TTL"
        );

        clock.advance(Duration::from_secs(2));
        assert_eq!(
            lru.get("user-1"),
            None,
            "past 60 s the entry must be expired without sleeping"
        );
        assert!(lru.is_empty(), "an expired entry is not counted");
    }

    // trace: PF-T09, CCH-06, SAD-14.3
    #[test]
    fn cch_06_lru_evicts_oldest_entries_at_capacity() {
        let clock = Arc::new(TestClock::new());
        let lru = LocalLru::new(PERMISSION_SCOPE_TTL, 2, clock);

        lru.insert("a", b"1".to_vec(), PERMISSION_SCOPE_TTL);
        lru.insert("b", b"2".to_vec(), PERMISSION_SCOPE_TTL);
        lru.insert("c", b"3".to_vec(), PERMISSION_SCOPE_TTL);

        assert_eq!(lru.len(), 2, "capacity bounds the local LRU");
        assert_eq!(
            lru.get("a"),
            None,
            "the oldest entry is evicted at capacity"
        );
        assert_eq!(lru.get("b"), Some(b"2".to_vec()));
        assert_eq!(lru.get("c"), Some(b"3".to_vec()));
    }
}
