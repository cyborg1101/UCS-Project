//! `MSG-T04`, `MSG-T05`, `MSG-E07`, `MSG-E08`, `MSG-E09`, `MSG-E11` acceptance
//! tests for `ums-messaging` part B (plan §5.11.3/§5.11.4; SAD v3.2 §17.4,
//! §17.5; legacy K-09 oracle).
//!
//! Container tests (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker. `MSG-E07` and the crash
//! injection of `MSG-T05` require the `failpoints` Cargo feature (`DEC-PF-13`).
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{SecondsFormat, Utc};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestRunner};
use serde_json::{json, Value};
use ums_config::{DbSettings, Secret};
use ums_db::{tenant_tx, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile};
use ums_messaging::{
    consumer_sql, outbox_sql, Consumer, ConsumerConfig, Handler, HandlerError, PollOutcome,
    RawEnvelope, SchemaName, SubscriptionId, MAX_ATTEMPTS,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
const ACTOR: &str = "00000000-0000-7000-8000-0000000000c1";
const CORRELATION: &str = "01JGZ0000000000000000000AB";
const EVENT_TYPE: &str = "tenancy.tenant_created";

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

fn next_uuid() -> Uuid {
    let n = NEXT_ID.fetch_add(1, Ordering::SeqCst) as u128;
    Uuid::from_u128(0x0000_0000_0000_9300_8000_0000_0000_0000 + n)
}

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

fn tenant_id(value: &str) -> Uuid {
    Uuid::parse_str(value).expect("valid tenant uuid")
}

fn ctx(tenant: &str) -> TxContext {
    TxContext {
        tenant_id: tenant_id(tenant),
        user_id: Some(Uuid::parse_str(ACTOR).expect("actor uuid")),
        correlation_id: CorrelationId::parse(CORRELATION).expect("valid correlation id"),
        profile: TxProfile::Background,
    }
}

fn settings_for(db: &TestDb, user: &str, pgbouncer: bool) -> DbSettings {
    let port = if pgbouncer {
        db.pgbouncer_port().expect("PgBouncer is running")
    } else {
        db.host_port()
    };
    DbSettings {
        host: "127.0.0.1".to_string(),
        port,
        database: db.database().to_string(),
        user: user.to_string(),
        password: Secret::new(Vec::new()),
    }
}

async fn pool_for(
    db: &TestDb,
    user: &str,
    pgbouncer: bool,
    module: ModuleName,
    profile: TxProfile,
) -> ModulePool {
    ModulePool::connect(
        &settings_for(db, user, pgbouncer),
        &PoolSpec::new(module, 1, profile),
    )
    .await
    .expect("connect pool")
}

/// Create the fresh database, apply the outbox + consumer templates to
/// `tenancy`, and create a tenant-scoped effect table with the same FORCE RLS
/// shape as a real business table (legacy K-09 `consumer_result`).
fn setup_db(with_pgbouncer: bool) -> (TestDb, postgres::Client) {
    let db = if with_pgbouncer {
        TestDb::fresh_with_pgbouncer().expect("test database")
    } else {
        TestDb::fresh().expect("test database")
    };
    let mut admin = db.client_as("postgres").expect("postgres client");
    admin
        .batch_execute(&outbox_sql("tenancy", "app_tenancy"))
        .expect("apply outbox template");
    admin
        .batch_execute(&consumer_sql("tenancy", "app_tenancy").expect("consumer template"))
        .expect("apply consumer template");
    admin
        .batch_execute(
            "CREATE TABLE tenancy.consumer_result (
               processed_no  bigserial,
               id            uuid PRIMARY KEY,
               tenant_id     uuid NOT NULL,
               consumer      text NOT NULL,
               event_id      uuid NOT NULL,
               aggregate_id  uuid,
               aggregate_seq bigint,
               CONSTRAINT consumer_result_event_unique UNIQUE (consumer, event_id)
             );
             ALTER TABLE tenancy.consumer_result ENABLE ROW LEVEL SECURITY;
             ALTER TABLE tenancy.consumer_result FORCE ROW LEVEL SECURITY;
             CREATE POLICY tenant_isolation ON tenancy.consumer_result
               USING (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid))
               WITH CHECK (tenant_id = (SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid));
             ALTER TABLE tenancy.consumer_result OWNER TO owner_tenancy;
             GRANT SELECT, INSERT ON tenancy.consumer_result TO app_tenancy;
             GRANT USAGE, SELECT ON SEQUENCE tenancy.consumer_result_processed_no_seq TO app_tenancy;",
        )
        .expect("create effect table");
    (db, admin)
}

fn event_json(tenant: &str, aggregate: Uuid, seq: i64, event_id: Uuid) -> Value {
    event_json_typed(tenant, EVENT_TYPE, aggregate, seq, event_id)
}

fn event_json_typed(
    tenant: &str,
    event_type: &str,
    aggregate: Uuid,
    seq: i64,
    event_id: Uuid,
) -> Value {
    json!({
        "event_id": event_id.to_string(),
        "tenant_id": tenant,
        "producer": "tenancy",
        "event_type": event_type,
        "event_version": 1,
        "aggregate_type": "item",
        "aggregate_id": aggregate.to_string(),
        "aggregate_seq": seq,
        "payload": {"tenant": tenant, "seq": seq},
        "metadata": {},
        "correlation_id": CORRELATION,
        "causation_id": null,
        "occurred_at": Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
    })
}

/// Publish events into `messaging.event_log` through the relay path
/// (`messaging.acquire_lease` + `messaging.relay_batch`) as `app_relay`.
fn publish(db: &TestDb, rt: &tokio::runtime::Runtime, events: Vec<Value>) {
    let events_text = Value::Array(events).to_string();
    rt.block_on(async {
        let pool = pool_for(
            db,
            "app_relay",
            false,
            ModuleName::Relay,
            TxProfile::Background,
        )
        .await;
        let mut tx = pool
            .begin(TxProfile::Background)
            .await
            .expect("relay transaction");
        let epoch = tx
            .query_scalar_i64_with(
                "SELECT coalesce(messaging.acquire_lease($1::text, 60), 0)::bigint",
                &["pf-t13-publisher"],
            )
            .await
            .expect("acquire lease");
        assert!(epoch > 0, "publisher must hold the writer lease");
        let epoch_text = epoch.to_string();
        tx.query_scalar_i64_with(
            "SELECT messaging.relay_batch($1::text::bigint, $2::text::jsonb)::bigint",
            &[epoch_text.as_str(), events_text.as_str()],
        )
        .await
        .expect("relay_batch appends the events");
        tx.commit().await.expect("commit publish");
        pool.close().await;
    });
}

fn consumer_config(name: &str, batch: usize, max_attempts: u32) -> ConsumerConfig {
    let mut config = ConsumerConfig::new(
        SubscriptionId::new(name).expect("valid consumer name"),
        SchemaName::new("tenancy").expect("schema"),
        vec![EVENT_TYPE.to_string()],
    );
    config.batch = batch;
    config.max_attempts = max_attempts;
    config
}

/// Handler that records every applied event in `tenancy.consumer_result`
/// under the tenant carried by the Envelope. Can simulate a poison aggregate
/// and a forged tenant insert (`MSG-T04`).
#[derive(Clone)]
struct RecordingHandler {
    consumer: String,
    poison_aggregate: Option<Uuid>,
    poison_enabled: Arc<AtomicBool>,
    forged_tenant: Option<Uuid>,
    contract_violation: bool,
}

impl RecordingHandler {
    fn new(consumer: &str) -> Self {
        Self {
            consumer: consumer.to_string(),
            poison_aggregate: None,
            poison_enabled: Arc::new(AtomicBool::new(false)),
            forged_tenant: None,
            contract_violation: false,
        }
    }

    fn poison(consumer: &str, aggregate: Uuid, enabled: Arc<AtomicBool>) -> Self {
        Self {
            consumer: consumer.to_string(),
            poison_aggregate: Some(aggregate),
            poison_enabled: enabled,
            forged_tenant: None,
            contract_violation: false,
        }
    }

    fn forged(consumer: &str, tenant: &str) -> Self {
        Self {
            consumer: consumer.to_string(),
            poison_aggregate: None,
            poison_enabled: Arc::new(AtomicBool::new(false)),
            forged_tenant: Some(tenant_id(tenant)),
            contract_violation: false,
        }
    }

    fn contract(consumer: &str) -> Self {
        Self {
            consumer: consumer.to_string(),
            poison_aggregate: None,
            poison_enabled: Arc::new(AtomicBool::new(false)),
            forged_tenant: None,
            contract_violation: true,
        }
    }
}

#[async_trait::async_trait]
impl Handler for RecordingHandler {
    async fn handle(&self, tx: &mut TenantTx, ev: &RawEnvelope) -> Result<(), HandlerError> {
        if self.contract_violation {
            return Err(HandlerError::Contract(
                "payload does not match v1 contract".to_string(),
            ));
        }
        if let Some(aggregate) = self.poison_aggregate {
            if ev.aggregate_id == Some(aggregate) && self.poison_enabled.load(Ordering::SeqCst) {
                return Err(HandlerError::Temporary("poison event".to_string()));
            }
        }
        let tenant = self.forged_tenant.unwrap_or(ev.tenant_id).to_string();
        let event_id = ev.event_id.to_string();
        let seq = ev.aggregate_seq.unwrap_or(0).to_string();
        let aggregate = ev.aggregate_id.map(|id| id.to_string()).unwrap_or_default();
        tx.execute_with(
            "INSERT INTO tenancy.consumer_result
               (id, tenant_id, consumer, event_id, aggregate_id, aggregate_seq)
             VALUES ($1::text::uuid, $2::text::uuid, $3, $4::text::uuid,
                     NULLIF($5::text, '')::uuid, NULLIF($6::text, '')::bigint)
             ON CONFLICT (consumer, event_id) DO NOTHING",
            &[
                &event_id,
                &tenant,
                &self.consumer,
                &event_id,
                &aggregate,
                &seq,
            ],
        )
        .await?;
        Ok(())
    }
}

fn build_consumer(
    pool: &ModulePool,
    config: ConsumerConfig,
    handler: RecordingHandler,
) -> Consumer<RecordingHandler> {
    Consumer::new(pool.clone(), config, handler).expect("consumer")
}

fn inbox_count(admin: &mut postgres::Client, consumer: &str) -> i64 {
    admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.inbox WHERE consumer = $1",
            &[&consumer],
        )
        .expect("count inbox")
        .get(0)
}

fn result_count(admin: &mut postgres::Client, consumer: &str) -> i64 {
    admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.consumer_result WHERE consumer = $1",
            &[&consumer],
        )
        .expect("count results")
        .get(0)
}

fn offset_of(admin: &mut postgres::Client, consumer: &str) -> i64 {
    admin
        .query_one("SELECT tenancy.consumer_cursor($1)::bigint", &[&consumer])
        .expect("consumer offset")
        .get(0)
}

fn dead_letters_json(
    ops_pool: &ModulePool,
    rt: &tokio::runtime::Runtime,
    consumer: &str,
) -> Vec<Value> {
    let raw: Option<String> = rt.block_on(async {
        let mut tx = ops_pool.begin(TxProfile::Background).await.expect("ops tx");
        let raw = tx
            .query_scalar_text_with(
                "SELECT coalesce(jsonb_agg(to_jsonb(d)), '[]'::jsonb)::text
                   FROM tenancy.dlq_list($1) d",
                &[consumer],
            )
            .await
            .expect("dlq_list");
        tx.commit().await.expect("commit ops read");
        raw
    });
    let value: Value =
        serde_json::from_str(&raw.unwrap_or_else(|| "[]".to_string())).expect("dlq_list json");
    value.as_array().cloned().unwrap_or_default()
}

// trace: PF-T13, MSG-E07, K09-T03, G4, DEC-PF-13, SAD-17.5
#[cfg(feature = "failpoints")]
#[test]
fn msg_e07_consumer_crash_before_commit_retries_without_double_effect() {
    let _guard = container_guard();
    let (db, mut admin) = setup_db(false);
    let rt = runtime();
    let name = "msg-e07";
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let consumer = build_consumer(
        &pool,
        consumer_config(name, 50, MAX_ATTEMPTS),
        RecordingHandler::new(name),
    );
    rt.block_on(async { consumer.subscribe().await })
        .expect("subscribe");
    let aggregate = next_uuid();
    publish(
        &db,
        &rt,
        vec![event_json(TENANT_A, aggregate, 1, next_uuid())],
    );

    // Crash after the handler ran, before the batch commit.
    ums_messaging::failpoints::arm(ums_messaging::failpoints::Failpoint::ConsumerAfterHandler);
    let crashed = rt.block_on(async { consumer.poll_once().await });
    ums_messaging::failpoints::disarm_all();
    assert!(crashed.is_err(), "the crash failpoint must abort the poll");
    assert_eq!(
        result_count(&mut admin, name),
        0,
        "the rolled-back batch leaves no effect"
    );
    assert_eq!(
        inbox_count(&mut admin, name),
        0,
        "the rolled-back batch leaves no inbox row"
    );
    assert_eq!(offset_of(&mut admin, name), 0, "the cursor did not move");

    // Retry: exactly one effect, then a replay is a no-op.
    let retry = rt
        .block_on(async { consumer.poll_once().await })
        .expect("retry poll");
    assert!(
        matches!(retry, PollOutcome::Processed { handled: 1, .. }),
        "retry must handle the event once, got {retry:?}"
    );
    assert_eq!(result_count(&mut admin, name), 1);
    assert_eq!(inbox_count(&mut admin, name), 1);
    let again = rt
        .block_on(async { consumer.poll_once().await })
        .expect("idle poll");
    assert_eq!(again, PollOutcome::Idle, "a replay has nothing left to do");
    assert_eq!(
        result_count(&mut admin, name),
        1,
        "the inbox key prevents a double effect"
    );
    rt.block_on(async { pool.close().await });
}

// trace: PF-T13, MSG-T04, K09-T12, SAD-12.3, SAD-17.4
#[test]
fn msg_t04_consumer_sets_tenant_from_envelope_and_forged_tenant_is_rejected() {
    let _guard = container_guard();
    let (db, mut admin) = setup_db(false);
    let rt = runtime();
    let name = "msg-t04";
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let consumer = build_consumer(
        &pool,
        consumer_config(name, 50, MAX_ATTEMPTS),
        RecordingHandler::new(name),
    );
    rt.block_on(async { consumer.subscribe().await })
        .expect("subscribe");
    publish(
        &db,
        &rt,
        vec![
            event_json(TENANT_A, next_uuid(), 1, next_uuid()),
            event_json(TENANT_B, next_uuid(), 1, next_uuid()),
        ],
    );
    let outcome = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll");
    assert!(
        matches!(outcome, PollOutcome::Processed { handled: 2, .. }),
        "both tenants' events handled, got {outcome:?}"
    );

    // Each effect is visible only under the tenant carried by its event.
    let visible_a = rt
        .block_on(async {
            tenant_tx(&pool, &ctx(TENANT_A), async |tx: &mut TenantTx| {
                tx.query_scalar_i64_with(
                    "SELECT count(*)::bigint FROM tenancy.consumer_result WHERE consumer = $1",
                    &[name],
                )
                .await
            })
            .await
        })
        .expect("tenant A read");
    let visible_b = rt
        .block_on(async {
            tenant_tx(&pool, &ctx(TENANT_B), async |tx: &mut TenantTx| {
                tx.query_scalar_i64_with(
                    "SELECT count(*)::bigint FROM tenancy.consumer_result WHERE consumer = $1",
                    &[name],
                )
                .await
            })
            .await
        })
        .expect("tenant B read");
    assert_eq!(visible_a, 1, "tenant A sees its own effect");
    assert_eq!(visible_b, 1, "tenant B sees its own effect");

    // A handler that tries to write under another tenant is rejected by RLS.
    let forged = "msg-t04-forged";
    let forged_consumer = build_consumer(
        &pool,
        consumer_config(forged, 50, MAX_ATTEMPTS),
        RecordingHandler::forged(forged, TENANT_B),
    );
    rt.block_on(async { forged_consumer.subscribe().await })
        .expect("subscribe forged");
    publish(
        &db,
        &rt,
        vec![event_json(TENANT_A, next_uuid(), 1, next_uuid())],
    );
    let forged_outcome = rt
        .block_on(async { forged_consumer.poll_once().await })
        .expect("poll forged");
    assert!(
        matches!(
            forged_outcome,
            PollOutcome::Processed {
                handled: 0,
                dead_lettered: 0,
                retried: 1,
                ..
            }
        ),
        "the cross-tenant write must fail and be retried, got {forged_outcome:?}"
    );
    assert_eq!(
        result_count(&mut admin, forged),
        0,
        "no effect may be written under the forged tenant"
    );
    assert_eq!(
        inbox_count(&mut admin, forged),
        0,
        "a rejected event leaves no inbox row"
    );
    rt.block_on(async { pool.close().await });
}

// trace: PF-T13, MSG-E09, K09-T05, K09-T06, K09-T07, SAD-17.4, SAD-17.5
#[test]
fn msg_e09_aggregate_seq_ahead_halts_one_aggregate_and_later_releases_both() {
    let _guard = container_guard();
    let (db, mut admin) = setup_db(false);
    let rt = runtime();
    let name = "msg-e09";
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let consumer = build_consumer(
        &pool,
        consumer_config(name, 100, MAX_ATTEMPTS),
        RecordingHandler::new(name),
    );
    rt.block_on(async { consumer.subscribe().await })
        .expect("subscribe");

    let gapped = next_uuid();
    let healthy = next_uuid();
    // Seqs 1..3 of the gapped aggregate and a separate healthy aggregate.
    publish(
        &db,
        &rt,
        vec![
            event_json(TENANT_A, gapped, 1, next_uuid()),
            event_json(TENANT_A, gapped, 2, next_uuid()),
            event_json(TENANT_A, gapped, 3, next_uuid()),
            event_json(TENANT_A, healthy, 1, next_uuid()),
        ],
    );
    let first = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll 1..3");
    assert!(
        matches!(first, PollOutcome::Processed { handled: 4, .. }),
        "the first four events apply, got {first:?}"
    );

    // Seq 5 arrives before 4; the healthy aggregate advances in its own poll.
    let e5 = next_uuid();
    publish(
        &db,
        &rt,
        vec![
            event_json(TENANT_A, gapped, 5, e5),
            event_json(TENANT_A, healthy, 2, next_uuid()),
        ],
    );
    let gap_poll = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll gap");
    assert!(
        matches!(gap_poll, PollOutcome::Processed { parked: 1, .. }),
        "seq 5 must be parked, got {gap_poll:?}"
    );
    // The parked event is skipped on the next poll; the healthy aggregate
    // continues past the halted one.
    let advance = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll healthy");
    assert!(
        matches!(advance, PollOutcome::Processed { handled: 1, .. }),
        "the healthy aggregate advances while the gapped one is halted, got {advance:?}"
    );

    let seqs = |admin: &mut postgres::Client, aggregate: Uuid| -> Vec<i64> {
        admin
            .query(
                "SELECT aggregate_seq::bigint AS seq FROM tenancy.consumer_result
                  WHERE consumer = $1 AND aggregate_id = $2::text::uuid
                  ORDER BY processed_no",
                &[&name, &aggregate.to_string()],
            )
            .expect("read results")
            .iter()
            .map(|row| row.get::<_, Option<i64>>(0).unwrap_or(-1))
            .collect()
    };
    assert_eq!(seqs(&mut admin, gapped), vec![1, 2, 3]);
    assert_eq!(seqs(&mut admin, healthy), vec![1, 2]);

    // A duplicate/older aggregate_seq is skipped, never parked (K09-T06).
    publish(&db, &rt, vec![event_json(TENANT_A, gapped, 3, next_uuid())]);
    let duplicate = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll duplicate");
    assert!(
        matches!(duplicate, PollOutcome::Processed { parked: 0, .. }),
        "an older sequence is skipped, got {duplicate:?}"
    );
    assert_eq!(seqs(&mut admin, gapped), vec![1, 2, 3]);

    // The parked aggregate is visible and becomes stale after six minutes
    // (K09-T07).
    let parked = rt
        .block_on(async { consumer.parked_aggregates().await })
        .expect("parked aggregates");
    assert_eq!(parked.len(), 1, "one parked aggregate");
    assert_eq!(parked[0].aggregate_id, gapped);
    assert_eq!(parked[0].aggregate_seq, 5);
    assert_eq!(parked[0].expected_seq, 4);
    assert!(
        rt.block_on(async { consumer.stale_aggregates().await })
            .expect("fresh stale check")
            .is_empty(),
        "a fresh park is not stale"
    );
    admin
        .execute(
            "UPDATE tenancy.parked_event
                SET parked_at = now() - interval '6 minutes'
              WHERE consumer = $1 AND aggregate_id = $2::text::uuid",
            &[&name, &gapped.to_string()],
        )
        .expect("age the parked event");
    let stale = rt
        .block_on(async { consumer.stale_aggregates().await })
        .expect("stale aggregates");
    assert_eq!(stale.len(), 1, "the parked aggregate is now stale");
    assert!(stale[0].age_seconds > 300.0);

    // Arrival of 4 releases both: 4 applies and the released 5 follows.
    publish(&db, &rt, vec![event_json(TENANT_A, gapped, 4, next_uuid())]);
    let processed = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll seq 4");
    assert!(
        matches!(processed, PollOutcome::Processed { handled: 1, .. }),
        "seq 4 applies, got {processed:?}"
    );
    let released = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll released 5");
    // The rewind re-reads the released event and the events between it and
    // the previous cursor; the inbox key makes the duplicates a no-op.
    assert!(
        matches!(
            released,
            PollOutcome::Processed {
                retried: 0,
                dead_lettered: 0,
                ..
            }
        ),
        "the released seq 5 applies without retry, got {released:?}"
    );
    assert_eq!(seqs(&mut admin, gapped), vec![1, 2, 3, 4, 5]);
    assert!(
        rt.block_on(async { consumer.parked_aggregates().await })
            .expect("parked empty")
            .is_empty(),
        "no parked aggregate remains"
    );
    rt.block_on(async { pool.close().await });
}

// trace: PF-T13, MSG-E08, K09-T04, D-01, SAD-17.4, BAS-01
#[test]
fn msg_e08_two_consumer_instances_single_effect_20_times() {
    let _guard = container_guard();
    let (db, mut admin) = setup_db(true);
    let rt = runtime();
    let pool_a = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            true,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let pool_b = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            true,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });

    // (a) Deterministic LostLock: an outer transaction holds the batch lock.
    let held = "msg-e08-held";
    let consumer_held = build_consumer(
        &pool_a,
        consumer_config(held, 50, MAX_ATTEMPTS),
        RecordingHandler::new(held),
    );
    rt.block_on(async { consumer_held.subscribe().await })
        .expect("subscribe held");
    let held_events: Vec<Value> = (0..5)
        .map(|_| event_json(TENANT_A, next_uuid(), 1, next_uuid()))
        .collect();
    let held_ids: Vec<String> = held_events
        .iter()
        .map(|e| e["event_id"].as_str().unwrap_or_default().to_string())
        .collect();
    publish(&db, &rt, held_events);

    admin.batch_execute("BEGIN").expect("begin holder tx");
    let locked: bool = admin
        .query_one(
            "SELECT pg_try_advisory_xact_lock(hashtextextended($1, 0))",
            &[&format!("tenancy.consumer.{held}")],
        )
        .expect("hold batch lock")
        .get(0);
    assert!(locked, "the holder takes the batch lock");
    let blocked = rt
        .block_on(async { consumer_held.poll_once().await })
        .expect("lost-lock poll");
    assert_eq!(blocked, PollOutcome::LostLock);
    admin
        .batch_execute("ROLLBACK")
        .expect("release holder lock");
    assert_eq!(
        inbox_count(&mut admin, held),
        0,
        "a lost-lock poll does no work"
    );
    assert_eq!(result_count(&mut admin, held), 0);
    let after_release = rt
        .block_on(async { consumer_held.poll_once().await })
        .expect("poll after release");
    assert!(
        matches!(after_release, PollOutcome::Processed { handled: 5, .. }),
        "the batch is handled once the lock is free, got {after_release:?}"
    );
    for id in &held_ids {
        let seen: i64 = admin
            .query_one(
                "SELECT count(*)::bigint FROM tenancy.inbox WHERE consumer = $1 AND event_id = $2::text::uuid",
                &[&held, id],
            )
            .expect("inbox lookup")
            .get(0);
        assert_eq!(seen, 1, "each event appears in the inbox exactly once");
    }
    assert_eq!(inbox_count(&mut admin, held), 5);

    // (b) Free race, 20 consecutive runs: one instance handles the batch,
    // the other reports LostLock or Idle; a single effect and offset = 5.
    for iteration in 0..20u32 {
        let name = format!("msg-e08-run-{iteration}");
        let a = build_consumer(
            &pool_a,
            consumer_config(&name, 100, MAX_ATTEMPTS),
            RecordingHandler::new(&name),
        );
        let b = build_consumer(
            &pool_b,
            consumer_config(&name, 100, MAX_ATTEMPTS),
            RecordingHandler::new(&name),
        );
        rt.block_on(async { a.subscribe().await })
            .expect("subscribe run");
        let events: Vec<Value> = (0..5)
            .map(|_| event_json(TENANT_A, next_uuid(), 1, next_uuid()))
            .collect();
        let ids: Vec<String> = events
            .iter()
            .map(|e| e["event_id"].as_str().unwrap_or_default().to_string())
            .collect();
        publish(&db, &rt, events);
        let (out_a, out_b) = rt.block_on(async { tokio::join!(a.poll_once(), b.poll_once()) });
        let outcomes = [out_a.expect("a poll"), out_b.expect("b poll")];
        let processed = outcomes
            .iter()
            .filter(|o| matches!(o, PollOutcome::Processed { handled: 5, .. }))
            .count();
        let idle_or_lost = outcomes
            .iter()
            .filter(|o| matches!(o, PollOutcome::Idle | PollOutcome::LostLock))
            .count();
        assert_eq!(
            processed, 1,
            "run {iteration}: exactly one instance handles the batch, got {outcomes:?}"
        );
        assert_eq!(
            idle_or_lost, 1,
            "run {iteration}: the other instance is LostLock or Idle, got {outcomes:?}"
        );
        assert_eq!(
            inbox_count(&mut admin, &name),
            5,
            "run {iteration}: five inbox rows"
        );
        for id in &ids {
            let seen: i64 = admin
                .query_one(
                    "SELECT count(*)::bigint FROM tenancy.inbox WHERE consumer = $1 AND event_id = $2::text::uuid",
                    &[&name, id],
                )
                .expect("inbox lookup")
                .get(0);
            assert_eq!(seen, 1, "run {iteration}: event {id} once");
        }
        let max_log_seq: i64 = admin
            .query_one("SELECT max(log_seq)::bigint FROM messaging.event_log", &[])
            .expect("max log_seq")
            .get(0);
        assert_eq!(
            offset_of(&mut admin, &name),
            max_log_seq,
            "run {iteration}: the cursor advanced past the batch"
        );
        assert_eq!(
            result_count(&mut admin, &name),
            5,
            "run {iteration}: one effect per event"
        );
    }
    rt.block_on(async {
        pool_a.close().await;
        pool_b.close().await;
    });
}

// trace: PF-T13, MSG-E11, K09-T09, K09-T10, K09-T11, DEC-PF-04, SAD-17.5, SAD-12.2
#[test]
fn msg_e11_poison_event_dead_letters_after_10_attempts_and_replay_releases_it() {
    let _guard = container_guard();
    let (db, mut admin) = setup_db(false);
    let rt = runtime();
    let name = "msg-e11";
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let ops_pool = rt.block_on(async {
        pool_for(
            &db,
            "ops_operator",
            false,
            ModuleName::Platform,
            TxProfile::Background,
        )
        .await
    });
    let poison_enabled = Arc::new(AtomicBool::new(true));
    let poison_aggregate = next_uuid();
    let healthy_aggregate = next_uuid();
    let consumer = build_consumer(
        &pool,
        consumer_config(name, 100, MAX_ATTEMPTS),
        RecordingHandler::poison(name, poison_aggregate, poison_enabled.clone()),
    );
    rt.block_on(async { consumer.subscribe().await })
        .expect("subscribe");

    let poison_event = next_uuid();
    publish(
        &db,
        &rt,
        vec![
            event_json(TENANT_A, poison_aggregate, 1, poison_event),
            event_json(TENANT_A, healthy_aggregate, 1, next_uuid()),
        ],
    );

    // Attempts 1..9 fail and are retried; the healthy aggregate still applies.
    for attempt in 1..10u32 {
        let outcome = rt
            .block_on(async { consumer.poll_once().await })
            .expect("poll retry");
        assert!(
            matches!(
                outcome,
                PollOutcome::Processed {
                    retried: 1,
                    dead_lettered: 0,
                    ..
                }
            ),
            "attempt {attempt} must retry, got {outcome:?}"
        );
        let dlq = dead_letters_json(&ops_pool, &rt, name);
        assert_eq!(dlq.len(), 1, "the attempt is recorded in the DLQ");
        assert_eq!(dlq[0]["attempts"], json!(attempt));
    }
    assert_eq!(
        result_count(&mut admin, name),
        1,
        "only the healthy aggregate applied while the poison event retries"
    );

    // Attempt 10 reaches the DEC-PF-04 max attempts: DLQ, aggregate halts.
    let dead = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll attempt 10");
    assert!(
        matches!(
            dead,
            PollOutcome::Processed {
                dead_lettered: 1,
                retried: 0,
                ..
            }
        ),
        "attempt 10 dead-letters the event, got {dead:?}"
    );
    let dlq = dead_letters_json(&ops_pool, &rt, name);
    assert_eq!(dlq.len(), 1);
    assert!(dlq[0]["attempts"].as_i64().unwrap_or(0) >= 10);
    assert!(!dlq[0]["log_seq"].is_null());
    assert_eq!(dlq[0]["aggregate_id"], json!(poison_aggregate.to_string()));

    // Only that aggregate is halted: a later event of the healthy aggregate
    // still applies, and the poison event is not retried again.
    let healthy_log: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type = $1",
            &[&EVENT_TYPE],
        )
        .expect("event log count")
        .get(0);
    assert_eq!(healthy_log, 2);
    publish(
        &db,
        &rt,
        vec![event_json(TENANT_A, healthy_aggregate, 2, next_uuid())],
    );
    let healthy_next = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll healthy 2");
    assert!(
        matches!(healthy_next, PollOutcome::Processed { handled: 1, .. }),
        "the healthy aggregate advances, got {healthy_next:?}"
    );
    assert_eq!(
        rt.block_on(async { consumer.poll_once().await })
            .expect("poll idle"),
        PollOutcome::Idle,
        "the dead event waits for an operator"
    );
    assert_eq!(result_count(&mut admin, name), 2);

    // K09-T11: the operator view is scoped by consumer and tenants see only
    // their own dead-letter rows.
    assert!(
        dead_letters_json(&ops_pool, &rt, "msg-e11-other").is_empty(),
        "another consumer's dead letters are hidden"
    );
    let other_tenant_rows = rt
        .block_on(async {
            tenant_tx(&pool, &ctx(TENANT_B), async |tx: &mut TenantTx| {
                tx.query_scalar_i64_with(
                    "SELECT count(*)::bigint FROM tenancy.dead_letter WHERE consumer = $1",
                    &[name],
                )
                .await
            })
            .await
        })
        .expect("tenant B read");
    assert_eq!(
        other_tenant_rows, 0,
        "another tenant sees none of this tenant's dead letters"
    );

    // Fix the handler, then replay the aggregate via {schema}.dlq_*() as
    // ops_operator.
    poison_enabled.store(false, Ordering::SeqCst);
    let replayed = rt.block_on(async {
        let mut tx = ops_pool.begin(TxProfile::Background).await.expect("ops tx");
        let aggregate = poison_aggregate.to_string();
        let replayed = tx
            .query_scalar_i64_with(
                "SELECT tenancy.dlq_replay_aggregate($1, $2::text::uuid)::bigint",
                &[name, aggregate.as_str()],
            )
            .await
            .expect("dlq_replay_aggregate");
        tx.commit().await.expect("commit replay");
        replayed
    });
    assert_eq!(replayed, 1, "the dead-lettered aggregate is replayed");
    assert!(
        dead_letters_json(&ops_pool, &rt, name).is_empty(),
        "replay clears the dead letter"
    );
    let reprocessed = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll after fix");
    assert!(
        matches!(reprocessed, PollOutcome::Processed { handled: 3, .. }),
        "the fixed event and the following duplicates are handled, got {reprocessed:?}"
    );
    let poison_rows: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.consumer_result
              WHERE consumer = $1 AND aggregate_id = $2::text::uuid AND aggregate_seq = 1",
            &[&name, &poison_aggregate.to_string()],
        )
        .expect("count poison result")
        .get(0);
    assert_eq!(
        poison_rows, 1,
        "the poison event is applied once after the fix"
    );

    // K09-T10: dlq_skip requires a textual reason and audits the skip.
    let skip_name = "msg-e11-skip";
    let skip_aggregate = next_uuid();
    let skip_consumer = build_consumer(
        &pool,
        consumer_config(skip_name, 100, 1),
        RecordingHandler::poison(skip_name, skip_aggregate, Arc::new(AtomicBool::new(true))),
    );
    rt.block_on(async { skip_consumer.subscribe().await })
        .expect("subscribe skip");
    publish(
        &db,
        &rt,
        vec![event_json(TENANT_A, skip_aggregate, 1, next_uuid())],
    );
    let skipped_poll = rt
        .block_on(async { skip_consumer.poll_once().await })
        .expect("poll skip");
    assert!(matches!(
        skipped_poll,
        PollOutcome::Processed {
            dead_lettered: 1,
            ..
        }
    ));
    let skip_dlq = dead_letters_json(&ops_pool, &rt, skip_name);
    assert_eq!(skip_dlq.len(), 1);
    let skip_id = skip_dlq[0]["id"].as_str().unwrap_or_default().to_string();

    let refused = rt.block_on(async {
        let mut tx = ops_pool.begin(TxProfile::Background).await.expect("ops tx");
        let result = tx
            .execute_with(
                "SELECT tenancy.dlq_skip($1::text::uuid, $2)",
                &[skip_id.as_str(), "   "],
            )
            .await;
        let _ = tx.rollback().await;
        result
    });
    assert!(refused.is_err(), "dlq_skip must reject an empty reason");
    let audit_before: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM audit.audit_entry WHERE action = 'MESSAGING.DLQ_SKIP'",
            &[],
        )
        .expect("audit count")
        .get(0);
    rt.block_on(async {
        let mut tx = ops_pool.begin(TxProfile::Background).await.expect("ops tx");
        tx.execute_with(
            "SELECT tenancy.dlq_skip($1::text::uuid, $2)",
            &[skip_id.as_str(), "known bad payload, patch shipped"],
        )
        .await
        .expect("dlq_skip with a reason");
        tx.commit().await.expect("commit skip");
    });
    let audit_after: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM audit.audit_entry WHERE action = 'MESSAGING.DLQ_SKIP'",
            &[],
        )
        .expect("audit count")
        .get(0);
    assert_eq!(
        audit_after,
        audit_before + 1,
        "dlq_skip appends an audit entry"
    );
    let skipped_view = dead_letters_json(&ops_pool, &rt, skip_name);
    assert_eq!(skipped_view.len(), 1);
    assert!(
        skipped_view[0]["skipped_reason"]
            .as_str()
            .unwrap_or_default()
            .contains("known bad payload"),
        "the skip reason is stored"
    );

    // K09-T08c: a contract violation is dead-lettered on the first attempt
    // instead of burning the retry budget.
    let contract_name = "msg-e11-contract";
    let contract_consumer = build_consumer(
        &pool,
        consumer_config(contract_name, 100, 5),
        RecordingHandler::contract(contract_name),
    );
    rt.block_on(async { contract_consumer.subscribe().await })
        .expect("subscribe contract");
    publish(
        &db,
        &rt,
        vec![event_json(TENANT_A, next_uuid(), 1, next_uuid())],
    );
    let contract_outcome = rt
        .block_on(async { contract_consumer.poll_once().await })
        .expect("poll contract");
    assert!(
        matches!(
            contract_outcome,
            PollOutcome::Processed {
                dead_lettered: 1,
                retried: 0,
                ..
            }
        ),
        "a contract violation dead-letters immediately, got {contract_outcome:?}"
    );
    let contract_dlq = dead_letters_json(&ops_pool, &rt, contract_name);
    assert_eq!(contract_dlq.len(), 1);
    assert_eq!(contract_dlq[0]["attempts"], json!(1));

    rt.block_on(async {
        pool.close().await;
        ops_pool.close().await;
    });
}

// trace: PF-T13, K09-T01, SAD-17.4, SAD-17.2
#[test]
fn msg_k09_t01_read_subscribed_returns_only_subscribed_types_after_the_cursor() {
    let _guard = container_guard();
    let (db, _admin) = setup_db(false);
    let rt = runtime();
    let name = "k09-t01";
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let consumer = build_consumer(
        &pool,
        consumer_config(name, 50, MAX_ATTEMPTS),
        RecordingHandler::new(name),
    );
    rt.block_on(async { consumer.subscribe().await })
        .expect("subscribe");

    // Two subscribed events and one event of another type: only the
    // subscribed type may be delivered, ordered by log_seq.
    publish(
        &db,
        &rt,
        vec![
            event_json(TENANT_A, next_uuid(), 1, next_uuid()),
            event_json_typed(TENANT_A, "tenancy.other_event", next_uuid(), 1, next_uuid()),
            event_json(TENANT_A, next_uuid(), 1, next_uuid()),
        ],
    );
    let outcome = rt
        .block_on(async { consumer.poll_once().await })
        .expect("poll");
    assert!(
        matches!(outcome, PollOutcome::Processed { handled: 2, .. }),
        "only subscribed events are handled, got {outcome:?}"
    );

    // Directly: read_subscribed filters by subscription and orders by log_seq.
    let rows = rt.block_on(async {
        let mut tx = pool.begin(TxProfile::Background).await.expect("tx");
        let raw = tx
            .query_scalar_text_with(
                "SELECT coalesce(jsonb_agg(jsonb_build_object('event_type', event_type, 'log_seq', log_seq) ORDER BY log_seq), '[]'::jsonb)::text
                   FROM messaging.read_subscribed($1::text, 0, 100)",
                &[name],
            )
            .await
            .expect("read_subscribed");
        tx.commit().await.expect("commit");
        raw.unwrap_or_else(|| "[]".to_string())
    });
    let parsed: Value = serde_json::from_str(&rows).expect("json");
    let items = parsed.as_array().cloned().unwrap_or_default();
    assert_eq!(items.len(), 2, "only the two subscribed events");
    let seqs: Vec<i64> = items
        .iter()
        .map(|r| r["log_seq"].as_i64().unwrap_or(0))
        .collect();
    let mut sorted = seqs.clone();
    sorted.sort_unstable();
    assert_eq!(seqs, sorted, "ordered by log_seq");
    for item in &items {
        assert_eq!(item["event_type"], json!(EVENT_TYPE));
    }
    rt.block_on(async { pool.close().await });
}

// trace: PF-T13, MSG-T05, G1, G2, G3, SAD-17.4, SAD-17.5
#[test]
fn msg_t05_property_any_sequence_of_events_and_crashes_preserves_g1_g2_g3() {
    let _guard = container_guard();
    let (db, admin) = setup_db(false);
    let admin = RefCell::new(admin);
    let rt = runtime();
    let pool = rt.block_on(async {
        pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            TxProfile::Interactive,
        )
        .await
    });
    let case_index = Cell::new(0usize);
    let strategy = (prop::collection::vec(1usize..=3, 1..=3), any::<u8>());
    let mut runner = TestRunner::new(ProptestConfig::with_cases(6));
    runner
        .run(&strategy, |(lengths, crash_mask)| {
            let idx = case_index.get();
            case_index.set(idx + 1);
            let name = format!("msg-t05-{idx}");
            let consumer = build_consumer(
                &pool,
                consumer_config(&name, 100, MAX_ATTEMPTS),
                RecordingHandler::new(&name),
            );
            rt.block_on(async { consumer.subscribe().await })
                .expect("subscribe");
            let mut events = Vec::new();
            let mut expected: Vec<(Uuid, usize)> = Vec::new();
            for (a_idx, &len) in lengths.iter().enumerate() {
                let aggregate = Uuid::from_u128(
                    0x0000_0000_0000_9500_8000_0000_0000_0000 + (idx as u128) * 100 + a_idx as u128,
                );
                expected.push((aggregate, len));
                let tenant = if a_idx % 2 == 0 { TENANT_A } else { TENANT_B };
                for seq in 1..=len {
                    events.push(event_json(tenant, aggregate, seq as i64, next_uuid()));
                }
            }
            publish(&db, &rt, events.clone());

            let mut polls = 0usize;
            loop {
                #[cfg(feature = "failpoints")]
                if polls < 8 && (crash_mask >> polls) & 1 == 1 {
                    ums_messaging::failpoints::arm(
                        ums_messaging::failpoints::Failpoint::ConsumerAfterHandler,
                    );
                }
                let outcome = rt.block_on(async { consumer.poll_once().await });
                #[cfg(feature = "failpoints")]
                ums_messaging::failpoints::disarm_all();
                #[cfg(not(feature = "failpoints"))]
                let _ = crash_mask;
                polls += 1;
                if let Ok(PollOutcome::Idle) = outcome {
                    break;
                }
                prop_assert!(
                    polls < 40,
                    "case {}: consumer did not drain within 40 polls",
                    idx
                );
            }

            // G1 (no loss) + G2 (no duplication in effect): every event
            // applied exactly once.
            let mut admin = admin.borrow_mut();
            let total: i64 = admin
                .query_one(
                    "SELECT count(*)::bigint FROM tenancy.consumer_result WHERE consumer = $1",
                    &[&name],
                )
                .expect("count results")
                .get(0);
            prop_assert_eq!(total, events.len() as i64);

            // G3 (ordering per aggregate): each aggregate's applied sequence
            // is 1..=len in processing order.
            for (aggregate, len) in expected {
                let aggregate_text = aggregate.to_string();
                let rows = admin
                    .query(
                        "SELECT aggregate_seq::bigint AS seq FROM tenancy.consumer_result
                          WHERE consumer = $1 AND aggregate_id = $2::text::uuid
                          ORDER BY processed_no",
                        &[&name, &aggregate_text],
                    )
                    .expect("read results");
                let seqs: Vec<i64> = rows
                    .iter()
                    .map(|row| row.get::<_, Option<i64>>(0).unwrap_or(-1))
                    .collect();
                let want: Vec<i64> = (1..=len as i64).collect();
                prop_assert_eq!(seqs, want);
            }
            Ok(())
        })
        .expect("any event sequence and crash schedule preserves G1, G2, G3");
    rt.block_on(async { pool.close().await });
}
