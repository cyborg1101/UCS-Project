//! Container-backed S-07 harness acceptance tests (`ATH-12.3`, `ATH-12.4`;
//! plan §5.16, §7.2; SAD v3.2 §15.9, §15.12; `DEC-PF-03` (b), `DEC-PF-05` (a)).
//!
//! These tests require a Docker daemon (`DEC-17`: Linux CI). A host without
//! Docker reports them BLOCKED, never PASS.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use chrono::{DateTime, Utc};
use ums_authn::{
    KeySet, RevocationList, SystemClock as AuthnSystemClock, TokenSigner, VerificationKeys,
    REVOCATION_RETENTION,
};
use ums_cache::{LocalLru, SystemClock};
use ums_config::{DbSettings, Secret};
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_messaging::{outbox_sql, SchemaName};
use ums_system_tests::s07::{
    IssuanceHarness, RefreshError, RefreshHarness, TestWriteRoute, WriteRouteError,
};
use ums_test_kit::db::TestDb;
use ums_test_kit::identity;
use ums_test_kit::s07 as kit_s07;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const USER: &str = "00000000-0000-7000-8000-0000000000c1";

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

async fn pool_for(db: &TestDb, user: &str, module: ModuleName) -> ModulePool {
    let settings = DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.host_port(),
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    };
    ModulePool::connect(&settings, &PoolSpec::new(module, 4, TxProfile::Background))
        .await
        .expect("connect module pool")
}

fn key_set(kid: &str, seed: u8) -> KeySet {
    KeySet::from_secret(kid, Secret::new(vec![seed; 32])).expect("valid P-256 test scalar")
}

fn instant(rfc3339: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(rfc3339)
        .expect("valid RFC 3339 instant")
        .with_timezone(&Utc)
}

// trace: PF-T14, ATH-12.3, SAD-15.9, SAD-15.12, DEC-PF-03
#[test]
fn ath_12_3_refresh_harness_reads_fixture_store_signs_and_checks_revocation() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    identity::install(&db).expect("install identity fixtures");
    kit_s07::install_refresh_store(&db).expect("install refresh fixture store");
    let now = instant("2026-12-27T12:00:00Z");
    {
        let mut admin = db.client_as("postgres").expect("admin client");
        kit_s07::seed_refresh_session(
            &mut admin,
            TENANT_A,
            "sess-1",
            USER,
            "r-old-1",
            "2026-12-27T11:55:00Z",
        )
        .expect("seed session 1");
        kit_s07::seed_refresh_session(
            &mut admin,
            TENANT_A,
            "sess-2",
            USER,
            "r-old-2",
            "2026-12-27T11:55:00Z",
        )
        .expect("seed session 2");
        kit_s07::seed_refresh_session(
            &mut admin,
            TENANT_A,
            "sess-3",
            USER,
            "r-old-3",
            "2026-12-27T11:55:00Z",
        )
        .expect("seed session 3");
        kit_s07::revoke_refresh_session(&mut admin, TENANT_A, "sess-3")
            .expect("revoke session 3 in fixture store");
    }

    let rt = runtime();
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let revocations = Arc::new(RevocationList::new(Arc::new(LocalLru::new(
        Duration::from_secs(600),
        256,
        Arc::new(SystemClock),
    ))));
    revocations.mark_revoked("r-old-2", REVOCATION_RETENTION);

    let (ok, missing, revoked_fixture, revoked_list) = rt.block_on(async {
        let pool = Arc::new(pool_for(&db, "app_identity", ModuleName::Identity).await);
        let verifier = VerificationKeys::new(key_set("k1", 1), Arc::new(AuthnSystemClock));
        let issuance = IssuanceHarness::new(TokenSigner::new(key_set("k1", 1)), verifier);
        let harness = RefreshHarness::new(pool, issuance, Arc::clone(&revocations));
        let ok = harness
            .refresh_once(tenant, "sess-1", now, "tok-s07-refresh-1")
            .await;
        let missing = harness
            .refresh_once(tenant, "sess-missing", now, "tok-s07-refresh-missing")
            .await;
        let revoked_fixture = harness
            .refresh_once(tenant, "sess-3", now, "tok-s07-refresh-3")
            .await;
        let revoked_list = harness
            .refresh_once(tenant, "sess-2", now, "tok-s07-refresh-2")
            .await;
        (ok, missing, revoked_fixture, revoked_list)
    });

    let outcome = ok.expect("refresh succeeds");
    assert_eq!(outcome.generation, 2);
    assert_eq!(outcome.refresh_jti, "tok-s07-refresh-1-refresh");
    assert_eq!(outcome.claims.tid, tenant);
    assert_eq!(outcome.claims.jti, "tok-s07-refresh-1");

    let verifier = VerificationKeys::new(key_set("k1", 1), Arc::new(AuthnSystemClock));
    let issuance = IssuanceHarness::new(TokenSigner::new(key_set("k1", 1)), verifier);
    let verified = issuance
        .verify(&outcome.access_token)
        .expect("refresh token verifies");
    assert_eq!(verified, outcome.claims);

    assert!(matches!(missing, Err(RefreshError::MissingSession)));
    assert!(matches!(revoked_fixture, Err(RefreshError::Revoked)));
    assert!(matches!(revoked_list, Err(RefreshError::Revoked)));

    let mut admin = db.client_as("postgres").expect("admin client");
    let stored = kit_s07::read_refresh_session(&mut admin, TENANT_A, "sess-1")
        .expect("read rotated session")
        .expect("session exists");
    assert_eq!(stored, ("tok-s07-refresh-1-refresh".to_string(), 2, false));
}

// trace: PF-T14, ATH-12.4, SAD-15.9, SAD-15.12, DEC-PF-05
#[test]
fn ath_12_4_test_write_route_is_idempotent_and_emits_outbox_event() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let sql = outbox_sql("tenancy", "app_tenancy");
    kit_s07::install_write_route_fixture(&db, &sql).expect("install write route fixture");
    let now = instant("2026-12-27T12:00:00Z");
    let tenant = Uuid::parse_str(TENANT_A).expect("tenant uuid");
    let schema = SchemaName::new("tenancy").expect("approved schema");

    let rt = runtime();
    let (first, replay, conflict) = rt.block_on(async {
        let pool = Arc::new(pool_for(&db, "app_tenancy", ModuleName::Tenancy).await);
        let route = TestWriteRoute::new(pool, schema);
        let first = route
            .write_once(tenant, "idem-s07-1", serde_json::json!({"amount": 1}), now)
            .await;
        let replay = route
            .write_once(tenant, "idem-s07-1", serde_json::json!({"amount": 1}), now)
            .await;
        let conflict = route
            .write_once(tenant, "idem-s07-1", serde_json::json!({"amount": 2}), now)
            .await;
        (first, replay, conflict)
    });

    let first = first.expect("first write succeeds");
    assert_eq!(first.status, 200);
    assert!(!first.replayed);
    let event_id = first.event_id().expect("event id in response body");

    let replay = replay.expect("replay succeeds");
    assert_eq!(replay.status, first.status);
    assert_eq!(replay.body, first.body, "replay returns identical bytes");
    assert_eq!(replay.event_id(), Some(event_id));
    assert!(replay.replayed);

    assert!(matches!(conflict, Err(WriteRouteError::Conflict)));

    let mut admin = db.client_as("postgres").expect("admin client");
    let outbox_rows: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox
              WHERE tenant_id = $1::text::uuid AND id = $2::text::uuid",
            &[&TENANT_A, &event_id.to_string()],
        )
        .expect("count outbox rows")
        .get(0);
    assert_eq!(outbox_rows, 1, "exactly one outbox row for the event id");
    let total_rows: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox WHERE tenant_id = $1::text::uuid",
            &[&TENANT_A],
        )
        .expect("count tenant outbox rows")
        .get(0);
    assert_eq!(
        total_rows, 1,
        "replay and conflict write no extra outbox rows"
    );
}
