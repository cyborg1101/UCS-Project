//! Container-backed `PF-T14` acceptance tests: `ATH-01` (integration part),
//! `ATH-03`, `ATH-08`, `ATH-11` and `ATH-13` (plan §5.12; SAD v3.2 §15.1,
//! §7.4.3, §14.3, §14.4, §12.5; `DEC-PF-03`, `DEC-PF-06`).
//!
//! These tests require a Docker daemon (`DEC-17`: Linux CI). A host without
//! Docker reports them BLOCKED, never PASS.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use ums_authn::{
    authenticate, AuthnDeps, CachedPermissionScopeSource, DpopJtiStore, IdentityScopeBackend,
    JtiStore, NonceIssuer, PermissionLevel, PermissionScope, PermissionScopeSource, PurgeReport,
    RequestParts, RevocationList, ScopeError, TokenSigner, VerificationKeys, DPOP_JTI_TTL,
    PERMISSION_CHANGED_CHANNEL, SCOPE_LRU_TTL,
};
use ums_cache::{LocalLru, SystemClock, ValkeyCache};
use ums_config::{DbSettings, Secret};
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_test_kit::db::TestDb;
use ums_test_kit::identity;
use ums_test_kit::issuer::TestIssuer;
use ums_test_kit::valkey::ValkeyServer;
use uuid::Uuid;

use common::*;

fn container_guard() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("tokio runtime")
}

async fn identity_pool(db: &TestDb) -> ModulePool {
    let settings = DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.host_port(),
        database: db.database().to_string(),
        user: "app_identity".to_string(),
        password: Secret::new(Vec::new()),
    };
    ModulePool::connect(
        &settings,
        &PoolSpec::new(ModuleName::Identity, 4, TxProfile::Background),
    )
    .await
    .expect("connect Identity module pool")
}

fn parts(token: &str, proof: &str) -> RequestParts {
    RequestParts {
        method: METHOD.to_string(),
        uri: URI.to_string(),
        authorization: Some(format!("Bearer {token}")),
        dpop: Some(proof.to_string()),
        correlation_id: Some(CORRELATION.to_string()),
        idempotency_key: Some(IDEMPOTENCY.to_string()),
    }
}

// trace: PF-T14, ATH-01, SAD-7.4.3, SAD-15.1, K-03
#[test]
fn ath_01_integration_complete_context_with_postgres_jti_store() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    let valkey = ValkeyServer::start().expect("start Valkey");
    let cache = ValkeyCache::connect(&valkey.url(), Duration::from_secs(2)).expect("cache");
    let rt = runtime();
    rt.block_on(async {
        let pool = Arc::new(identity_pool(&db).await);
        let clock = FixedClock::new("2026-12-27T12:00:00Z");
        let issuer = TestIssuer::with_seed("k1", 1);
        let keys = Arc::new(VerificationKeys::new(key_set("k1", 1), clock.clone()));
        let nonces = Arc::new(NonceIssuer::new(
            Secret::new(b"test-nonce-root-secret".to_vec()),
            clock.clone(),
        ));
        let revocations = Arc::new(RevocationList::new(Arc::new(LocalLru::new(
            Duration::from_secs(600),
            256,
            Arc::new(SystemClock),
        ))));
        let jti = Arc::new(DpopJtiStore::new(
            Some(Arc::new(cache)),
            pool,
            clock.clone(),
        ));
        let scopes = Arc::new(FakeScopeSource::new(standard_scope()));
        let deps = AuthnDeps {
            keys,
            nonces: nonces.clone(),
            revocations,
            jti,
            scopes,
            clock: clock.clone(),
        };
        let signer = TokenSigner::new(key_set("k1", 1));
        let claims = standard_claims(&issuer, clock.now(), "tok-int-1");
        let token = signer.sign_access(&claims).expect("sign access token");
        let nonce = nonces.current_nonce().expect("current nonce");
        let proof = issuer
            .sign_dpop_proof(
                METHOD,
                URI,
                clock.now().timestamp(),
                "proof-int-1",
                Some(&nonce),
                Some(&TestIssuer::ath(&token)),
            )
            .expect("sign proof");

        let ctx = authenticate(&parts(&token, &proof), &deps)
            .await
            .expect("valid request authenticates");
        assert_eq!(ctx.tenant_id, Uuid::parse_str(TENANT_A).unwrap());
        assert_eq!(ctx.user_id, Uuid::parse_str(USER).unwrap());
        assert_eq!(ctx.permission_scope, standard_scope());
        assert_eq!(ctx.request_time_server, clock.now());
    });
}

// trace: PF-T14, ATH-03, S-03, DEC-PF-06, SAD-15.1, K-03
#[test]
fn ath_03_replayed_proof_missing_nonce_wrong_ath_rejected_and_retry_accepted() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    let valkey = ValkeyServer::start().expect("start Valkey");
    let cache = ValkeyCache::connect(&valkey.url(), Duration::from_secs(2)).expect("cache");
    let rt = runtime();
    rt.block_on(async {
        let pool = Arc::new(identity_pool(&db).await);
        let clock = FixedClock::new("2026-12-27T12:00:00Z");
        let issuer = TestIssuer::with_seed("k1", 1);
        let keys = Arc::new(VerificationKeys::new(key_set("k1", 1), clock.clone()));
        let nonces = Arc::new(NonceIssuer::new(
            Secret::new(b"test-nonce-root-secret".to_vec()),
            clock.clone(),
        ));
        let revocations = Arc::new(RevocationList::new(Arc::new(LocalLru::new(
            Duration::from_secs(600),
            256,
            Arc::new(SystemClock),
        ))));
        let jti = Arc::new(DpopJtiStore::new(
            Some(Arc::new(cache)),
            pool,
            clock.clone(),
        ));
        let scopes = Arc::new(FakeScopeSource::new(standard_scope()));
        let deps = AuthnDeps {
            keys,
            nonces: nonces.clone(),
            revocations,
            jti,
            scopes,
            clock: clock.clone(),
        };
        let signer = TokenSigner::new(key_set("k1", 1));
        let claims = standard_claims(&issuer, clock.now(), "tok-s03");
        let token = signer.sign_access(&claims).expect("sign access token");
        let ath = TestIssuer::ath(&token);
        let proof = |nonce: Option<&str>, ath: Option<&str>, jti: &str| {
            issuer
                .sign_dpop_proof(METHOD, URI, clock.now().timestamp(), jti, nonce, ath)
                .expect("sign proof")
        };

        // A proof without a Nonce is challenged with a fresh DPoP-Nonce.
        let no_nonce = proof(None, Some(&ath), "jti-no-nonce");
        let err = authenticate(&parts(&token, &no_nonce), &deps)
            .await
            .expect_err("proof without Nonce must be rejected");
        assert_eq!(err.status(), 401);
        let fresh = err
            .challenge_nonce()
            .expect("the 401 carries a fresh nonce")
            .to_string();
        assert_eq!(fresh, nonces.current_nonce().expect("current nonce"));

        // A proof with the wrong ath is rejected even with a valid Nonce.
        let wrong_ath = proof(Some(&fresh), Some("wrong-ath"), "jti-wrong-ath");
        let err = authenticate(&parts(&token, &wrong_ath), &deps)
            .await
            .expect_err("proof with wrong ath must be rejected");
        assert_eq!(err.status(), 401);

        // A valid proof is accepted once.
        let valid = proof(Some(&fresh), Some(&ath), "jti-valid");
        authenticate(&parts(&token, &valid), &deps)
            .await
            .expect("valid proof accepted");

        // Replaying the exact proof is rejected.
        let err = authenticate(&parts(&token, &valid), &deps)
            .await
            .expect_err("replayed proof must be rejected");
        assert_eq!(err.status(), 401);
        assert!(
            matches!(err, ums_authn::AuthnError::JtiReused),
            "got {err:?}"
        );

        // The automatic retry: a stale Nonce yields a fresh Nonce, and the
        // retry with it (and a fresh jti) is accepted.
        let stale = proof(Some("stale-nonce"), Some(&ath), "jti-stale");
        let err = authenticate(&parts(&token, &stale), &deps)
            .await
            .expect_err("stale Nonce must be challenged");
        let next_nonce = err
            .challenge_nonce()
            .expect("the 401 carries a fresh nonce")
            .to_string();
        let retry = proof(Some(&next_nonce), Some(&ath), "jti-retry");
        authenticate(&parts(&token, &retry), &deps)
            .await
            .expect("automatic retry with the fresh Nonce is accepted");
    });
}

// trace: PF-T14, ATH-08, SAD-14.4, SAD-15.1, DEC-PF-03, K-03
#[test]
fn ath_08_reused_jti_with_valkey_stopped_caught_through_dpop_jti_used() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    let valkey = ValkeyServer::start().expect("start Valkey");
    let url = valkey.url();
    valkey.stop().expect("stop Valkey");
    let cache = ValkeyCache::connect(&url, Duration::from_millis(250)).expect("cache client");
    let rt = runtime();
    let clock = FixedClock::new("2026-12-27T12:00:00Z");
    let tenant = Uuid::parse_str(TENANT_A).unwrap();
    let store = rt.block_on(async {
        let pool = Arc::new(identity_pool(&db).await);
        let store = Arc::new(DpopJtiStore::new(
            Some(Arc::new(cache)),
            pool,
            clock.clone(),
        ));
        assert!(
            store
                .first_use(&tenant, "jti-db-1", DPOP_JTI_TTL)
                .await
                .expect("first use falls back to PostgreSQL"),
            "the first use of a jti must be accepted"
        );
        assert!(
            !store
                .first_use(&tenant, "jti-db-1", DPOP_JTI_TTL)
                .await
                .expect("reuse check falls back to PostgreSQL"),
            "a reused jti must be caught through identity.dpop_jti_used with Valkey stopped"
        );
        store
    });

    let mut admin = db.client_as("postgres").expect("postgres client");
    assert_eq!(
        identity::count_used_jtis(&mut admin, TENANT_A).expect("count jti rows"),
        1,
        "the authoritative row lives in identity.dpop_jti_used"
    );

    // Same result through the full authenticate() path.
    rt.block_on(async {
        let issuer = TestIssuer::with_seed("k1", 1);
        let keys = Arc::new(VerificationKeys::new(key_set("k1", 1), clock.clone()));
        let nonces = Arc::new(NonceIssuer::new(
            Secret::new(b"test-nonce-root-secret".to_vec()),
            clock.clone(),
        ));
        let revocations = Arc::new(RevocationList::new(Arc::new(LocalLru::new(
            Duration::from_secs(600),
            256,
            Arc::new(SystemClock),
        ))));
        let deps = AuthnDeps {
            keys,
            nonces: nonces.clone(),
            revocations,
            jti: store,
            scopes: Arc::new(FakeScopeSource::new(standard_scope())),
            clock: clock.clone(),
        };
        let signer = TokenSigner::new(key_set("k1", 1));
        let claims = standard_claims(&issuer, clock.now(), "tok-ath08");
        let token = signer.sign_access(&claims).expect("sign token");
        let nonce = nonces.current_nonce().expect("current nonce");
        let proof = issuer
            .sign_dpop_proof(
                METHOD,
                URI,
                clock.now().timestamp(),
                "jti-auth-8",
                Some(&nonce),
                Some(&TestIssuer::ath(&token)),
            )
            .expect("sign proof");
        authenticate(&parts(&token, &proof), &deps)
            .await
            .expect("first authenticated proof accepted");
        let err = authenticate(&parts(&token, &proof), &deps)
            .await
            .expect_err("replayed proof with Valkey stopped must be rejected");
        assert_eq!(err.status(), 401);
        assert!(
            matches!(err, ums_authn::AuthnError::JtiReused),
            "got {err:?}"
        );
    });
    assert_eq!(
        identity::count_used_jtis(&mut admin, TENANT_A).expect("count jti rows"),
        2
    );
}

// trace: PF-T14, ATH-08, SAD-14.4, SAD-15.1, K-03
#[test]
fn ath_08_jti_is_written_to_dpop_jti_used_while_valkey_answers_and_survives_a_valkey_restart() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    let valkey = ValkeyServer::start().expect("start Valkey");
    let url = valkey.url();
    let cache = ValkeyCache::connect(&url, Duration::from_millis(250)).expect("cache client");
    let rt = runtime();
    let clock = FixedClock::new("2026-12-27T12:00:00Z");
    let tenant = Uuid::parse_str(TENANT_A).unwrap();
    let pool = Arc::new(rt.block_on(identity_pool(&db)));

    // Valkey healthy: the first use is accepted and the authoritative row is written.
    rt.block_on(async {
        let store = DpopJtiStore::new(Some(Arc::new(cache)), pool.clone(), clock.clone());
        assert!(
            store
                .first_use(&tenant, "jti-dual-1", DPOP_JTI_TTL)
                .await
                .expect("first use"),
            "the first use of a jti must be accepted"
        );
        assert!(
            !store
                .first_use(&tenant, "jti-dual-1", DPOP_JTI_TTL)
                .await
                .expect("reuse with Valkey healthy"),
            "a reused jti must be rejected while Valkey answers"
        );
    });

    let mut admin = db.client_as("postgres").expect("postgres client");
    assert_eq!(
        identity::count_used_jtis(&mut admin, TENANT_A).expect("count jti rows"),
        1,
        "identity.dpop_jti_used is the authoritative store and must be written even while \
         Valkey answers (SAD 14.1, SAD 15.1, P-03)"
    );

    // Valkey restarts empty (no keys): the replay must still be rejected.
    valkey.stop().expect("stop Valkey");
    let restarted = ValkeyServer::start().expect("restart Valkey");
    let fresh_cache =
        ValkeyCache::connect(&restarted.url(), Duration::from_millis(250)).expect("cache client");
    rt.block_on(async {
        let store = DpopJtiStore::new(Some(Arc::new(fresh_cache)), pool.clone(), clock.clone());
        assert!(
            !store
                .first_use(&tenant, "jti-dual-1", DPOP_JTI_TTL)
                .await
                .expect("replay after Valkey restart"),
            "a jti used before a Valkey restart must still be rejected through \
             identity.dpop_jti_used"
        );
    });
}

#[derive(Debug)]
struct CountingBackend {
    level: Mutex<PermissionLevel>,
    calls: AtomicUsize,
}

impl CountingBackend {
    fn new(level: PermissionLevel) -> Self {
        Self {
            level: Mutex::new(level),
            calls: AtomicUsize::new(0),
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn set(&self, level: PermissionLevel) {
        *self.level.lock().unwrap_or_else(PoisonError::into_inner) = level;
    }
}

#[async_trait]
impl IdentityScopeBackend for CountingBackend {
    async fn load_scope(
        &self,
        _tenant: &Uuid,
        _user: &Uuid,
    ) -> Result<PermissionScope, ScopeError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let level = *self
            .level
            .lock()
            .map_err(|_| ScopeError::Unavailable("backend poisoned".to_string()))?;
        Ok(PermissionScope::new([("finance".to_string(), level)]))
    }
}

// trace: PF-T14, ATH-11, SAD-7.4.3, SAD-14.3, K-03
#[test]
fn ath_11_permissions_changed_invalidates_permission_scope_cache() {
    let _guard = container_guard();
    let valkey = ValkeyServer::start().expect("start Valkey");
    let url = valkey.url();
    let cache = Arc::new(ValkeyCache::connect(&url, Duration::from_secs(2)).expect("cache"));
    let lru = Arc::new(LocalLru::new(SCOPE_LRU_TTL, 128, Arc::new(SystemClock)));
    let backend = Arc::new(CountingBackend::new(PermissionLevel::Read));
    let source = Arc::new(CachedPermissionScopeSource::new(
        backend.clone(),
        Some(cache),
        lru,
    ));
    let rt = runtime();
    rt.block_on(async {
        source
            .start_invalidation(url.clone(), PERMISSION_CHANGED_CHANNEL.to_string())
            .await
            .expect("start invalidation listener");
        let tenant = Uuid::parse_str(TENANT_A).unwrap();
        let user = Uuid::parse_str(USER).unwrap();

        let first = source.scope(&tenant, &user).await.expect("scope");
        assert_eq!(first.get("finance"), Some(PermissionLevel::Read));
        assert_eq!(backend.calls(), 1);

        let cached = source.scope(&tenant, &user).await.expect("cached scope");
        assert_eq!(cached.get("finance"), Some(PermissionLevel::Read));
        assert_eq!(backend.calls(), 1, "the second read must be a cache hit");

        backend.set(PermissionLevel::ReadWrite);
        let client = redis::Client::open(url.as_str()).expect("redis client");
        let mut publisher = client
            .get_multiplexed_async_connection()
            .await
            .expect("publisher connection");
        let payload = serde_json::json!({
            "tenant_id": TENANT_A,
            "user_id": USER,
        })
        .to_string();
        let receivers: i64 = redis::cmd("PUBLISH")
            .arg(PERMISSION_CHANGED_CHANNEL)
            .arg(payload)
            .query_async(&mut publisher)
            .await
            .expect("publish permissions_changed");
        assert!(
            receivers >= 1,
            "the invalidation listener must be subscribed before PUBLISH"
        );

        let mut refreshed = false;
        for _ in 0..60 {
            let scope = source
                .scope(&tenant, &user)
                .await
                .expect("scope after invalidation");
            if scope.get("finance") == Some(PermissionLevel::ReadWrite) {
                refreshed = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(
            refreshed,
            "identity.permissions_changed must invalidate the permission_scope cache within seconds"
        );
        assert!(
            backend.calls() >= 2,
            "the backend reloads after invalidation"
        );

        let calls_after_refresh = backend.calls();
        let again = source
            .scope(&tenant, &user)
            .await
            .expect("cached refreshed scope");
        assert_eq!(again.get("finance"), Some(PermissionLevel::ReadWrite));
        assert_eq!(
            backend.calls(),
            calls_after_refresh,
            "the refreshed scope is cached again"
        );
        source.shutdown().await;
    });
}

// trace: PF-T14, ATH-13, SAD-12.5, SAD-15.1, DEC-PF-03, K-03
#[test]
fn ath_13_purge_security_tables_uses_injected_clock_and_retention() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    let now = DateTime::parse_from_rfc3339("2026-12-27T12:00:00Z")
        .expect("valid instant")
        .with_timezone(&Utc);
    let mut admin = db.client_as("postgres").expect("postgres client");

    let revocations = [
        (TENANT_A, "rev-old", now - ChronoDuration::hours(25)),
        (TENANT_A, "rev-exact", now - ChronoDuration::hours(24)),
        (TENANT_A, "rev-keep", now - ChronoDuration::hours(23)),
        (TENANT_B, "rev-old-b", now - ChronoDuration::hours(25)),
        (TENANT_B, "rev-keep-b", now - ChronoDuration::minutes(10)),
    ];
    for (tenant, jti, at) in revocations {
        identity::seed_revocation(&mut admin, tenant, jti, &at.to_rfc3339())
            .expect("seed token_revocation");
    }
    let used_jtis = [
        (TENANT_A, "jti-old", now - ChronoDuration::minutes(11)),
        (TENANT_A, "jti-exact", now - ChronoDuration::minutes(10)),
        (TENANT_A, "jti-keep", now - ChronoDuration::minutes(9)),
        (TENANT_B, "jti-old-b", now - ChronoDuration::minutes(15)),
        (TENANT_B, "jti-keep-b", now - ChronoDuration::minutes(1)),
    ];
    for (tenant, jti, at) in used_jtis {
        identity::seed_used_jti(&mut admin, tenant, jti, &at.to_rfc3339())
            .expect("seed dpop_jti_used");
    }

    let rt = runtime();
    let (report, second) = rt.block_on(async {
        let pool = identity_pool(&db).await;
        let report = ums_authn::purge_security_tables(&pool, now)
            .await
            .expect("purge security tables");
        let second = ums_authn::purge_security_tables(&pool, now)
            .await
            .expect("second purge");
        (report, second)
    });
    assert_eq!(
        report,
        PurgeReport {
            revocations_deleted: 3,
            jtis_deleted: 3,
        },
        "24 h after revoked_at and 10 min after use are purged across tenants"
    );
    assert_eq!(
        identity::count_revocations(&mut admin, TENANT_A).expect("count revocations"),
        1
    );
    assert_eq!(
        identity::count_revocations(&mut admin, TENANT_B).expect("count revocations"),
        1
    );
    assert_eq!(
        identity::count_used_jtis(&mut admin, TENANT_A).expect("count jtis"),
        1
    );
    assert_eq!(
        identity::count_used_jtis(&mut admin, TENANT_B).expect("count jtis"),
        1
    );
    assert_eq!(
        second,
        PurgeReport {
            revocations_deleted: 0,
            jtis_deleted: 0,
        }
    );
}
