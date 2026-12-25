//! `IDM-01..IDM-06` acceptance tests for `ums-idempotency` (plan §5.9, SAD v3.2
//! §11.1; P-07 in-transaction key; `DEC-11` 24 h TTL; `DEC-PF-05` (a)).
//!
//! Container tests (PostgreSQL 17 + PgBouncer via `ums-test-kit`); verified on
//! Linux CI (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{Duration as ChronoDuration, Utc};
use ums_config::{DbSettings, Secret};
use ums_db::{
    tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile,
};
use ums_idempotency::{
    claim, complete, purge_expired, Claim, IdemKey, StoredResponse, DEFAULT_TTL_HOURS,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::{PgBouncerOptions, TestDb};
use uuid::Uuid;

const TENANT_AA: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_BB: &str = "22222222-2222-4222-8222-222222222222";
const CORRELATION_A: &str = "01JGZ0000000000000000000AB";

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

fn settings_for(db: &TestDb) -> DbSettings {
    DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.pgbouncer_port().expect("PgBouncer is running"),
        database: db.database().to_string(),
        user: "app_kernel".to_string(),
        password: Secret::new(Vec::new()),
    }
}

fn ctx(tenant_id: &str) -> TxContext {
    TxContext {
        tenant_id: Uuid::parse_str(tenant_id).expect("valid tenant uuid"),
        user_id: None,
        correlation_id: CorrelationId::parse(CORRELATION_A).expect("valid correlation id"),
        profile: TxProfile::Interactive,
    }
}

fn hash(byte: u8) -> [u8; 32] {
    [byte; 32]
}

// trace: PF-T10, IDM-01, SAD-11.1, DEC-11
#[test]
fn idm_01_first_executes_and_second_replays_identical_response_without_reexecuting() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let ctx_aa = ctx(TENANT_AA);
        let key = IdemKey::new("idem-01-key").expect("valid key");
        let response = StoredResponse {
            status: 201,
            body: b"created-payload-bytes".to_vec(),
        };
        let effects = Arc::new(AtomicUsize::new(0));

        let first_effects = Arc::clone(&effects);
        tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            let token = match claim(tx, &key, hash(0x11))
                .await
                .map_err(|_| DbError::QueryFailed)?
            {
                Claim::Fresh(token) => token,
                _ => return Err(DbError::QueryFailed),
            };
            first_effects.fetch_add(1, Ordering::SeqCst);
            complete(tx, token, &response)
                .await
                .map_err(|_| DbError::QueryFailed)?;
            Ok(())
        })
        .await
        .expect("first transaction executes and stores");
        assert_eq!(effects.load(Ordering::SeqCst), 1);

        let second = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            match claim(tx, &key, hash(0x11))
                .await
                .map_err(|_| DbError::QueryFailed)?
            {
                Claim::Fresh(token) => {
                    complete(tx, token, &response)
                        .await
                        .map_err(|_| DbError::QueryFailed)?;
                    Ok(1_u8)
                }
                Claim::Replay(stored) => {
                    if stored != response {
                        return Err(DbError::QueryFailed);
                    }
                    Ok(2_u8)
                }
                Claim::Conflict => Err(DbError::QueryFailed),
            }
        })
        .await
        .expect("second transaction");
        assert_eq!(
            second, 2,
            "second request must be a Replay, not a Fresh claim"
        );
        assert_eq!(
            effects.load(Ordering::SeqCst),
            1,
            "the second request must not re-execute the effect"
        );
    });
}

// trace: PF-T10, IDM-02, IDM-03, SAD-11.1
#[test]
fn idm_02_same_key_with_different_body_returns_classified_conflict() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let ctx_aa = ctx(TENANT_AA);
        let key = IdemKey::new("idem-02-key").expect("valid key");
        let response = StoredResponse {
            status: 200,
            body: b"ok".to_vec(),
        };

        tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            let token = match claim(tx, &key, hash(0x01))
                .await
                .map_err(|_| DbError::QueryFailed)?
            {
                Claim::Fresh(token) => token,
                _ => return Err(DbError::QueryFailed),
            };
            complete(tx, token, &response)
                .await
                .map_err(|_| DbError::QueryFailed)?;
            Ok(())
        })
        .await
        .expect("first transaction");

        let conflict = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            claim(tx, &key, hash(0x02))
                .await
                .map_err(|_| DbError::QueryFailed)
        })
        .await
        .expect("second transaction");
        assert!(
            matches!(conflict, Claim::Conflict),
            "same key with a different body must be a Conflict"
        );
    });
}

// trace: PF-T10, IDM-03, PFP-06, SAD-11.1
#[test]
fn idm_03_twenty_parallel_requests_one_effect_and_nineteen_replays_twenty_times() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer_options(PgBouncerOptions {
        default_pool_size: 20,
        app_kernel_pool_size: 20,
        ..PgBouncerOptions::default()
    })
    .expect("single database with a 20-connection PgBouncer pool");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 20, TxProfile::Background);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let effects = Arc::new(AtomicUsize::new(0));

        // 20 consecutive rounds of 20 parallel requests with one key (PFP-06).
        for round in 0..20_u32 {
            let key = IdemKey::new(&format!("idm-03-key-{round}")).expect("valid key");
            let response = StoredResponse {
                status: 200,
                body: format!("round-{round}").into_bytes(),
            };
            effects.store(0, Ordering::SeqCst);
            let mut tasks = Vec::with_capacity(20);
            for _ in 0..20 {
                let pool = pool.clone();
                let ctx_aa = ctx(TENANT_AA);
                let key = key.clone();
                let response = response.clone();
                let effects = Arc::clone(&effects);
                tasks.push(tokio::spawn(async move {
                    tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
                        let outcome = claim(tx, &key, hash(0x33))
                            .await
                            .map_err(|_| DbError::QueryFailed)?;
                        match outcome {
                            Claim::Fresh(token) => {
                                effects.fetch_add(1, Ordering::SeqCst);
                                complete(tx, token, &response)
                                    .await
                                    .map_err(|_| DbError::QueryFailed)?;
                                Ok(1_u8)
                            }
                            Claim::Replay(stored) => {
                                if stored != response {
                                    return Err(DbError::QueryFailed);
                                }
                                Ok(2_u8)
                            }
                            Claim::Conflict => Err(DbError::QueryFailed),
                        }
                    })
                    .await
                }));
            }
            let mut fresh = 0_u32;
            let mut replays = 0_u32;
            for task in tasks {
                let outcome = task.await.expect("join parallel task");
                match outcome {
                    Ok(1) => fresh += 1,
                    Ok(2) => replays += 1,
                    other => assert!(
                        matches!(other, Ok(1) | Ok(2)),
                        "unexpected claim outcome in parallel round {round}: {other:?}"
                    ),
                }
            }
            assert_eq!(
                effects.load(Ordering::SeqCst),
                1,
                "round {round}: one effect"
            );
            assert_eq!(fresh, 1, "round {round}: exactly one Fresh claim");
            assert_eq!(replays, 19, "round {round}: nineteen Replay claims");
        }
    });
}

// trace: PF-T10, IDM-04, P-07, SAD-11.1
#[test]
fn idm_04_rolled_back_transaction_rolls_back_key_and_retry_executes() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let ctx_aa = ctx(TENANT_AA);
        let key = IdemKey::new("idem-04-key").expect("valid key");
        let response = StoredResponse {
            status: 200,
            body: b"retry-ok".to_vec(),
        };

        let rolled_back = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            let _token = match claim(tx, &key, hash(0x04))
                .await
                .map_err(|_| DbError::QueryFailed)?
            {
                Claim::Fresh(token) => token,
                _ => return Err(DbError::QueryFailed),
            };
            // Simulate a failing business transaction: roll back the key too.
            Err::<(), DbError>(DbError::QueryFailed)
        })
        .await;
        assert!(rolled_back.is_err(), "the first transaction rolls back");

        let retry = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            let token = match claim(tx, &key, hash(0x04))
                .await
                .map_err(|_| DbError::QueryFailed)?
            {
                Claim::Fresh(token) => token,
                _ => return Err(DbError::QueryFailed),
            };
            complete(tx, token, &response)
                .await
                .map_err(|_| DbError::QueryFailed)?;
            Ok(1_u8)
        })
        .await
        .expect("the retry transaction");
        assert_eq!(retry, 1, "a retry after rollback executes fresh");
    });
}

// trace: PF-T10, IDM-05, SAD-11.1, SAD-12.3
#[test]
fn idm_05_same_key_in_another_tenant_is_independent() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let key = IdemKey::new("idem-05-shared-key").expect("valid key");
        let response_aa = StoredResponse {
            status: 200,
            body: b"tenant-aa".to_vec(),
        };
        let response_bb = StoredResponse {
            status: 200,
            body: b"tenant-bb".to_vec(),
        };

        for (tenant, response) in [
            (ctx(TENANT_AA), response_aa.clone()),
            (ctx(TENANT_BB), response_bb.clone()),
        ] {
            tenant_tx(&pool, &tenant, async |tx: &mut TenantTx| {
                let token = match claim(tx, &key, hash(0x05))
                    .await
                    .map_err(|_| DbError::QueryFailed)?
                {
                    Claim::Fresh(token) => token,
                    _ => return Err(DbError::QueryFailed),
                };
                complete(tx, token, &response)
                    .await
                    .map_err(|_| DbError::QueryFailed)?;
                Ok(())
            })
            .await
            .expect("each tenant claims the same key independently");
        }

        for (tenant, expected) in [(ctx(TENANT_AA), response_aa), (ctx(TENANT_BB), response_bb)] {
            let replay = tenant_tx(&pool, &tenant, async |tx: &mut TenantTx| {
                claim(tx, &key, hash(0x05))
                    .await
                    .map_err(|_| DbError::QueryFailed)
            })
            .await
            .expect("replay per tenant");
            match replay {
                Claim::Replay(stored) => assert_eq!(stored, expected),
                other => assert!(
                    matches!(other, Claim::Replay(_)),
                    "each tenant must replay its own stored response"
                ),
            }
        }
    });
}

// trace: PF-T10, IDM-06, DEC-11, SAD-11.1
#[test]
fn idm_06_purge_expired_deletes_rows_past_ttl_with_injected_clock() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = settings_for(&db);
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();

    rt.block_on(async {
        let pool = ModulePool::connect(&settings, &spec)
            .await
            .expect("connect pool");
        let response = StoredResponse {
            status: 200,
            body: b"purge".to_vec(),
        };

        for (tenant, name) in [(TENANT_AA, "idem-06-aa"), (TENANT_BB, "idem-06-bb")] {
            let ctx_tenant = ctx(tenant);
            let key = IdemKey::new(name).expect("valid key");
            tenant_tx(&pool, &ctx_tenant, async |tx: &mut TenantTx| {
                let token = match claim(tx, &key, hash(0x06))
                    .await
                    .map_err(|_| DbError::QueryFailed)?
                {
                    Claim::Fresh(token) => token,
                    _ => return Err(DbError::QueryFailed),
                };
                complete(tx, token, &response)
                    .await
                    .map_err(|_| DbError::QueryFailed)?;
                Ok(())
            })
            .await
            .expect("seed row for purge");
        }

        let before_expiry = Utc::now() - ChronoDuration::hours(DEFAULT_TTL_HOURS - 1);
        let deleted_before = purge_expired(&pool, before_expiry, 100)
            .await
            .expect("purge before expiry");
        assert_eq!(deleted_before, 0, "rows inside the TTL must not be purged");

        let after_expiry = Utc::now() + ChronoDuration::hours(DEFAULT_TTL_HOURS + 1);
        let first_batch = purge_expired(&pool, after_expiry, 1)
            .await
            .expect("first purge batch");
        assert_eq!(
            first_batch, 1,
            "batch size 1 deletes exactly one expired row"
        );
        let second_batch = purge_expired(&pool, after_expiry, 100)
            .await
            .expect("second purge batch");
        assert_eq!(second_batch, 1, "the remaining expired row is purged");
        let third_batch = purge_expired(&pool, after_expiry, 100)
            .await
            .expect("third purge batch");
        assert_eq!(third_batch, 0, "nothing left to purge");
    });
}
