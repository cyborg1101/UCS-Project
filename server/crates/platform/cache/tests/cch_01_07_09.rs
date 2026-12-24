//! `CCH-01..CCH-07` acceptance tests for `ums-cache` (plan 5.7, SAD 11.2,
//! 14.1-14.4; `CCH-09` is the unit test in `src/key.rs`).
//!
//! These tests start a Docker Valkey container through
//! `ums_test_kit::valkey::ValkeyServer`. They require Docker, are verified in
//! Linux CI (`DEC-17`), and are BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ums_cache::{
    cache_aside, Cache, CacheClock, CacheError, CacheKey, LocalLru, RateLimitClass,
    RateLimitConfig, RateLimiter, RevocationPulse, RevocationSource, SystemClock, Ttl, ValkeyCache,
    API_DEFAULT_PER_MINUTE, DEFAULT_REVOCATION_SYNC_INTERVAL, PERMISSION_SCOPE_TTL,
};
use ums_test_kit::valkey::ValkeyServer;

const TENANT_AA: &str = "11111111-1111-4111-8111-111111111111";
const USER_A: &str = "00000000-0000-7000-8000-0000000000a1";
const PAPER_ID: &str = "00000000-0000-7000-8000-0000000000a2";
const TICKET_ID: &str = "00000000-0000-7000-8000-0000000000a3";
const REVOCATION_CHANNEL: &str = "identity.revocations";

/// Serialize container-backed tests in one test binary.
fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

/// A local test clock implementing the foreign `CacheClock` trait.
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
}

impl CacheClock for TestClock {
    fn now(&self) -> SystemTime {
        *self.at.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A revocation source whose authoritative id list the test controls.
struct FakeRevocationSource {
    ids: Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl RevocationSource for FakeRevocationSource {
    async fn revoked_ids(&self) -> Result<Vec<String>, CacheError> {
        Ok(self
            .ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone())
    }
}

// trace: PF-T09, CCH-01, SAD-14.1, SAD-14.2
#[test]
fn cch_01_cache_aside_miss_loads_and_stores_and_hit_does_not_call_source() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let cache =
        ValkeyCache::connect(&server.url(), Duration::from_millis(500)).expect("connect Valkey");
    let key =
        CacheKey::new("test", "exam", TENANT_AA, "paper", PAPER_ID, 1).expect("valid cache key");
    let ttl = Ttl::new(Duration::from_secs(60)).expect("valid TTL");
    let calls = Arc::new(AtomicUsize::new(0));
    let rt = runtime();

    rt.block_on(async {
        let first_source = {
            let calls = Arc::clone(&calls);
            move || async move {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok::<Vec<u8>, CacheError>(b"paper-payload".to_vec())
            }
        };
        let first = cache_aside(&cache, &key, ttl, first_source)
            .await
            .expect("first cache_aside");
        assert_eq!(first, b"paper-payload".to_vec());
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "a miss reads the source once"
        );

        let stored = cache
            .get(&key)
            .await
            .expect("cache get")
            .expect("cache-aside stored the loaded value");
        assert_eq!(stored, b"paper-payload".to_vec());

        let second_source = {
            let calls = Arc::clone(&calls);
            move || async move {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok::<Vec<u8>, CacheError>(b"should-not-run".to_vec())
            }
        };
        let second = cache_aside(&cache, &key, ttl, second_source)
            .await
            .expect("second cache_aside");
        assert_eq!(second, b"paper-payload".to_vec());
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "a hit does not read the source"
        );
    });
}

// trace: PF-T09, CCH-02, SAD-14.1, SAD-15.3
#[test]
fn cch_02_set_nx_ex_twice_first_true_second_false() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let cache =
        ValkeyCache::connect(&server.url(), Duration::from_millis(500)).expect("connect Valkey");
    let key = CacheKey::new("test", "realtime", TENANT_AA, "ws_ticket", TICKET_ID, 1)
        .expect("valid cache key");
    let ttl = Ttl::new(Duration::from_secs(30)).expect("valid TTL");
    let rt = runtime();

    rt.block_on(async {
        let first = cache
            .set_nx_ex(&key, b"ticket-1", ttl)
            .await
            .expect("first set_nx_ex");
        assert!(first, "the first SET NX must acquire the key");

        let second = cache
            .set_nx_ex(&key, b"ticket-2", ttl)
            .await
            .expect("second set_nx_ex");
        assert!(!second, "the second SET NX on the same key must fail");
    });
}

// trace: PF-T09, CCH-03, SAD-5.2, SAD-14.4
#[test]
fn cch_03_valkey_stopped_get_returns_classified_error_within_short_timeout_and_caller_continues() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let cache =
        ValkeyCache::connect(&server.url(), Duration::from_millis(500)).expect("connect Valkey");
    let key =
        CacheKey::new("test", "exam", TENANT_AA, "paper", PAPER_ID, 1).expect("valid cache key");
    let ttl = Ttl::new(Duration::from_secs(60)).expect("valid TTL");
    server.stop().expect("stop Valkey");
    let rt = runtime();

    rt.block_on(async {
        let started = Instant::now();
        let error = cache.get(&key).await.expect_err("Valkey is stopped");
        let elapsed = started.elapsed();
        assert!(
            matches!(&error, CacheError::Unavailable(_)),
            "expected a classified Unavailable error, got {error:?}"
        );
        assert!(
            elapsed <= Duration::from_secs(3),
            "get took {elapsed:?}; expected a classified error within the short timeout"
        );

        let source_bytes = b"paper-from-source".to_vec();
        let value = cache_aside(&cache, &key, ttl, || async {
            Ok::<Vec<u8>, CacheError>(b"paper-from-source".to_vec())
        })
        .await
        .expect("the caller continues without cache");
        assert_eq!(value, source_bytes);
    });
}

// trace: PF-T09, CCH-04, SAD-11.2, SAD-14.1
#[test]
fn cch_04_rate_limit_121st_request_within_minute_is_429_with_retry_after() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let cache =
        ValkeyCache::connect(&server.url(), Duration::from_millis(500)).expect("connect Valkey");
    let limiter = RateLimiter::new(
        Some(Arc::new(cache)),
        RateLimitConfig::default(),
        Arc::new(SystemClock),
        "test",
    );
    let rt = runtime();

    rt.block_on(async {
        for request in 1..=120 {
            let decision = limiter.check(RateLimitClass::Api, TENANT_AA, USER_A).await;
            assert!(
                decision.allowed,
                "request {request} within the limit must be allowed: {decision:?}"
            );
            assert_eq!(
                decision.status(),
                200,
                "an allowed decision is not an error"
            );
        }

        let denied = limiter.check(RateLimitClass::Api, TENANT_AA, USER_A).await;
        assert!(
            !denied.allowed,
            "the 121st request within one minute must be denied"
        );
        assert_eq!(denied.status(), 429, "a rate-limit denial is HTTP 429");
        assert_eq!(denied.remaining, 0, "no capacity remains on denial");
        let retry_after = denied
            .retry_after_seconds
            .expect("429 carries Retry-After seconds");
        assert!(
            (1..=60).contains(&retry_after),
            "retry_after_seconds {retry_after} must be within 1..=60"
        );

        let exempt = limiter
            .check_exempt(RateLimitClass::Api, TENANT_AA, USER_A, true)
            .await;
        assert!(
            exempt.allowed,
            "sync delivery and the return event are always allowed"
        );
    });
}

// trace: PF-T09, CCH-05, SAD-11.2, SAD-14.4
#[test]
fn cch_05_valkey_stopped_limiter_uses_local_limit_and_is_never_unlimited() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let cache =
        ValkeyCache::connect(&server.url(), Duration::from_millis(500)).expect("connect Valkey");
    server.stop().expect("stop Valkey");
    let limiter = RateLimiter::new(
        Some(Arc::new(cache)),
        RateLimitConfig::default(),
        Arc::new(SystemClock),
        "test",
    );
    let rt = runtime();

    rt.block_on(async {
        let mut allowed = 0u32;
        let mut denied = 0u32;
        let mut first_denial: Option<u32> = None;
        for request in 1..=130 {
            let decision = limiter.check(RateLimitClass::Api, TENANT_AA, USER_A).await;
            if decision.allowed {
                allowed += 1;
            } else {
                denied += 1;
                if first_denial.is_none() {
                    first_denial = Some(request);
                }
            }
        }

        assert_eq!(
            allowed, API_DEFAULT_PER_MINUTE,
            "the local fallback must allow exactly the configured limit \
             ({API_DEFAULT_PER_MINUTE}), never unlimited; denied={denied}"
        );
        assert!(denied >= 1, "requests above the local limit must be denied");
        assert_eq!(
            first_denial,
            Some(API_DEFAULT_PER_MINUTE + 1),
            "the 121st request is the first local denial"
        );
    });
}

// trace: PF-T09, CCH-07, SAD-14.3, SAD-15.1
#[test]
fn cch_07_revocation_pulse_pubsub_invalidates_local_and_periodic_sync_catches_lost_message() {
    let _guard = container_guard();
    let server = ValkeyServer::start().expect("start Valkey");
    let url = server.url();
    let clock: Arc<dyn CacheClock> = Arc::new(TestClock::new());
    let local = Arc::new(LocalLru::new(PERMISSION_SCOPE_TTL, 128, clock));
    let source = Arc::new(FakeRevocationSource {
        ids: Mutex::new(Vec::new()),
    });
    let pulse = Arc::new(RevocationPulse::new(
        url.clone(),
        REVOCATION_CHANNEL.to_string(),
        Arc::clone(&local),
        DEFAULT_REVOCATION_SYNC_INTERVAL,
    ));
    let rt = runtime();

    rt.block_on(async {
        pulse
            .start(source.clone())
            .await
            .expect("start revocation pulse");
        assert_eq!(
            pulse.local().len(),
            0,
            "the pulse shares the caller's local revocation LRU"
        );

        local.insert("user-1", b"revoked-scope".to_vec(), PERMISSION_SCOPE_TTL);
        assert_eq!(local.get("user-1"), Some(b"revoked-scope".to_vec()));

        let client = redis::Client::open(url.as_str()).expect("raw redis client");
        let mut publisher = client
            .get_multiplexed_async_connection()
            .await
            .expect("publisher connection");
        let _: i64 = redis::cmd("PUBLISH")
            .arg(REVOCATION_CHANNEL)
            .arg("user-1")
            .query_async(&mut publisher)
            .await
            .expect("publish revocation pulse");

        let pubsub_deadline = Instant::now() + Duration::from_secs(2);
        while local.get("user-1").is_some() && Instant::now() < pubsub_deadline {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(
            local.get("user-1"),
            None,
            "a Pub/Sub message must invalidate the local entry within 2 s"
        );

        // Lost-message scenario: no PUBLISH; only the authoritative source changes.
        local.insert("user-2", b"revoked-scope".to_vec(), PERMISSION_SCOPE_TTL);
        assert_eq!(local.get("user-2"), Some(b"revoked-scope".to_vec()));
        source
            .ids
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push("user-2".to_string());

        let sync_deadline = Instant::now() + Duration::from_millis(5_500);
        while local.get("user-2").is_some() && Instant::now() < sync_deadline {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(
            local.get("user-2"),
            None,
            "the periodic sync must catch a lost Pub/Sub message within 5 s"
        );

        pulse.shutdown().await;
    });
}
