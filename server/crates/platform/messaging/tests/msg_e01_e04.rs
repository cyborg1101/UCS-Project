//! `MSG-E01`, `MSG-E02`, `MSG-E03` acceptance tests for `ums-messaging`
//! (plan §5.11.4; SAD v3.2 §17.5; `DEC-PF-13`; legacy K-08).
//!
//! Container tests (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker. `MSG-E04` (frozen old
//! leader) lives in `ums-system-tests` against the `relay-harness` binary.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::sync::{Mutex, MutexGuard, PoisonError};

use ums_config::{DbSettings, Secret};
use ums_db::lease::HolderId;
use ums_db::{ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_messaging::{
    outbox_sql, Envelope, Relay, RelayConfig, RelayOutcome, SchemaName, DEFAULT_LEASE_TTL,
    DEFAULT_RELAY_BATCH,
};
use ums_test_kit::db::TestDb;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";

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

fn settings_for(db: &TestDb, user: &str) -> DbSettings {
    DbSettings {
        host: "127.0.0.1".to_string(),
        port: db.host_port(),
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    }
}

/// `app_relay` is created with `CONNECTION LIMIT 1` (`db/bootstrap/0001_roles.sql`,
/// SAD §13.4 pool_size = 1, `server/bin/ums-server/pools/relay.toml`), so the
/// relay pool is size 1. A larger pool would try to open a second connection
/// while sqlx is still returning the previous one and time out.
async fn relay_pool(db: &TestDb) -> ModulePool {
    ModulePool::connect(
        &settings_for(db, "app_relay"),
        &PoolSpec::new(ModuleName::Relay, 1, TxProfile::Background),
    )
    .await
    .expect("connect relay pool")
}

fn relay(pool: &ModulePool, holder: &str, schemas: Vec<SchemaName>) -> Relay {
    Relay::new(
        pool.clone(),
        RelayConfig {
            holder: HolderId::new(holder).expect("holder id"),
            schemas,
            batch: DEFAULT_RELAY_BATCH,
            lease_ttl: DEFAULT_LEASE_TTL,
        },
    )
    .expect("relay")
}

fn seed_outbox(admin: &mut postgres::Client, id: Uuid, event_type: &str) {
    let id_text = id.to_string();
    admin
        .execute(
            "INSERT INTO tenancy.outbox
               (id, tenant_id, aggregate_type, aggregate_id, aggregate_seq,
                event_type, event_version, payload, occurred_at)
             VALUES ($1::text::uuid, $2::text::uuid, 'item', $3::text::uuid, 1,
                     $4, 1, '{}'::jsonb, now())",
            &[
                &id_text,
                &TENANT_A,
                &Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0001).to_string(),
                &event_type,
            ],
        )
        .expect("seed outbox row");
}

#[cfg(feature = "failpoints")]
fn outbox_count(admin: &mut postgres::Client, published: bool) -> i64 {
    let sql = if published {
        "SELECT count(*)::bigint FROM tenancy.outbox WHERE published_at IS NOT NULL"
    } else {
        "SELECT count(*)::bigint FROM tenancy.outbox WHERE published_at IS NULL"
    };
    admin.query_one(sql, &[]).expect("count outbox").get(0)
}

#[cfg(feature = "failpoints")]
fn event_log_count(admin: &mut postgres::Client, event_type: &str) -> i64 {
    admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type = $1",
            &[&event_type],
        )
        .expect("count event_log")
        .get(0)
}

fn expire_lease(admin: &mut postgres::Client) {
    admin
        .execute(
            "UPDATE messaging.writer_lease SET expires_at = now() - interval '1 second' WHERE id = 1",
            &[],
        )
        .expect("expire writer lease");
}

fn setup() -> (TestDb, postgres::Client, SchemaName) {
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    admin
        .batch_execute(&outbox_sql("tenancy", "app_tenancy"))
        .expect("apply outbox template");
    (db, admin, SchemaName::new("tenancy").expect("schema"))
}

// trace: PF-T12, MSG-E01, E-01, DEC-PF-13, SAD-17.5
#[cfg(feature = "failpoints")]
#[test]
fn msg_e01_relay_crash_before_appending_moves_rows_next_cycle() {
    let _guard = container_guard();
    let (db, mut admin, schema) = setup();
    let rt = runtime();
    let id = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0101);
    seed_outbox(&mut admin, id, "tenancy.e01");

    rt.block_on(async {
        let pool = relay_pool(&db).await;
        let mut relay = relay(&pool, "relay-e01", vec![schema]);
        ums_messaging::failpoints::arm(ums_messaging::failpoints::Failpoint::AfterOutboxFetch);
        let crashed = relay.run_once().await;
        ums_messaging::failpoints::disarm_all();
        assert!(
            crashed.is_err(),
            "failpoint simulates a crash before append"
        );

        let outcome = relay
            .run_once()
            .await
            .unwrap_or_else(|err| panic!("next cycle drains: {err:?}"));
        assert!(
            matches!(
                outcome,
                RelayOutcome::Drained {
                    fetched: 1,
                    appended: 1,
                    acked: 1,
                    ..
                }
            ),
            "unexpected outcome {outcome:?}"
        );
    });

    assert_eq!(
        outbox_count(&mut admin, false),
        0,
        "row moved out of the outbox"
    );
    assert_eq!(outbox_count(&mut admin, true), 1, "row acknowledged");
    assert_eq!(
        event_log_count(&mut admin, "tenancy.e01"),
        1,
        "event appended once"
    );
}

// trace: PF-T12, MSG-E02, E-02, DEC-PF-13, SAD-17.5
#[cfg(feature = "failpoints")]
#[test]
fn msg_e02_crash_after_append_before_commit_rolls_back_and_retries_once() {
    let _guard = container_guard();
    let (db, mut admin, schema) = setup();
    let rt = runtime();
    let id = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0201);
    seed_outbox(&mut admin, id, "tenancy.e02");

    rt.block_on(async {
        let pool = relay_pool(&db).await;
        let mut relay = relay(&pool, "relay-e02", vec![schema]);
        ums_messaging::failpoints::arm(ums_messaging::failpoints::Failpoint::BeforeCommit);
        let crashed = relay.run_once().await;
        ums_messaging::failpoints::disarm_all();
        assert!(
            crashed.is_err(),
            "failpoint simulates a crash before commit"
        );

        // Full rollback: nothing appended, row still unpublished.
        let outcome = relay
            .run_once()
            .await
            .unwrap_or_else(|err| panic!("retry cycle: {err:?}"));
        assert!(
            matches!(
                outcome,
                RelayOutcome::Drained {
                    fetched: 1,
                    appended: 1,
                    acked: 1,
                    ..
                }
            ),
            "unexpected outcome {outcome:?}"
        );
        // A third cycle is a no-op (no duplicate delivery).
        let _ = relay.run_once().await.expect("idle cycle");
    });

    assert_eq!(
        event_log_count(&mut admin, "tenancy.e02"),
        1,
        "zero duplicates"
    );
    assert_eq!(outbox_count(&mut admin, true), 1, "row acknowledged once");
}

// trace: PF-T12, MSG-E03, E-03, K08-T06, SAD-17.4
#[test]
fn msg_e03_lease_lost_during_batch_epoch_rejected_new_leader_completes_20_times() {
    let _guard = container_guard();
    let (db, mut admin, schema) = setup();
    let rt = runtime();
    // Keep the blocking `postgres::Client` out of the Tokio runtime context:
    // every async step gets its own `block_on`, with admin calls in between.
    let pool = rt.block_on(relay_pool(&db));
    for iteration in 0..20u128 {
        expire_lease(&mut admin);
        let id_a = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_1000 + iteration * 3);
        let id_b = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_1001 + iteration * 3);
        let id_c = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_1002 + iteration * 3);
        let event_type = format!("tenancy.e03_{iteration}");
        seed_outbox(&mut admin, id_a, &event_type);

        let mut leader = relay(&pool, &format!("relay-a-{iteration}"), vec![schema.clone()]);
        let first = rt
            .block_on(leader.run_once())
            .unwrap_or_else(|err| panic!("leader drains first row: {err:?}"));
        let epoch_a = match first {
            RelayOutcome::Drained { epoch, .. } => epoch,
            other => panic!("unexpected first outcome {other:?}"),
        };

        // A second instance steals the lease while the old leader still
        // believes it holds epoch_a.
        expire_lease(&mut admin);
        let mut new_leader = relay(&pool, &format!("relay-b-{iteration}"), vec![schema.clone()]);
        seed_outbox(&mut admin, id_b, &event_type);
        let stolen = rt
            .block_on(new_leader.run_once())
            .unwrap_or_else(|err| panic!("new leader drains: {err:?}"));
        let epoch_b = match stolen {
            RelayOutcome::Drained { epoch, .. } => epoch,
            other => panic!("unexpected stolen outcome {other:?}"),
        };
        assert!(
            epoch_b > epoch_a,
            "acquire bumps the epoch ({epoch_a} -> {epoch_b})"
        );

        // The stale leader must not write; its batch is rejected by the epoch.
        seed_outbox(&mut admin, id_c, &event_type);
        let stale = rt.block_on(leader.run_once());
        assert!(
            matches!(
                stale,
                Ok(RelayOutcome::NotLeader | RelayOutcome::LeaseLost)
                    | Err(ums_messaging::MsgError::NotLeader | ums_messaging::MsgError::LeaseLost)
            ),
            "stale leader must be rejected, got {stale:?}"
        );

        // Direct epoch rejection: relay_batch with the stale epoch fails.
        let stale_events = serde_json::json!([{
            "event_id": Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_2000 + iteration).to_string(),
            "tenant_id": TENANT_A,
            "producer": "tenancy",
            "event_type": event_type,
            "event_version": 1,
            "aggregate_type": "item",
            "aggregate_id": Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0001).to_string(),
            "aggregate_seq": 1,
            "payload": {},
            "metadata": {},
            "correlation_id": "01JGZ0000000000000000000AB",
            "causation_id": null,
            "occurred_at": "2026-12-25T12:00:00Z"
        }])
        .to_string();
        let epoch_a_text = epoch_a.to_string();
        let rejected = rt.block_on(async {
            let mut tx = pool
                .begin(TxProfile::Background)
                .await
                .expect("background tx");
            let rejected = tx
                .execute_with(
                    "SELECT messaging.relay_batch($1::text::bigint, $2::text::jsonb)",
                    &[&epoch_a_text, &stale_events],
                )
                .await;
            let _ = tx.rollback().await;
            rejected
        });
        assert!(
            rejected.is_err(),
            "stale epoch must be rejected by relay_batch"
        );

        // The new leader completes the remaining row.
        let done = rt
            .block_on(new_leader.run_once())
            .unwrap_or_else(|err| panic!("new leader drains last row: {err:?}"));
        assert!(matches!(done, RelayOutcome::Drained { .. }));
    }

    // Every iteration produced exactly one event per seeded row (3 x 20).
    let total: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type LIKE 'tenancy.e03_%'",
            &[],
        )
        .expect("count e03 events")
        .get(0);
    assert_eq!(total, 60, "3 events x 20 iterations appended exactly once");
}

// Keep the `Envelope` import used in the crate docs/tests without dead-code
// warnings in the non-failpoints build.
#[allow(dead_code)]
fn _envelope_marker() -> Option<Envelope> {
    None
}
