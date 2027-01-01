//! `MSG-T01`, `MSG-T03`, `MSG-T07`, `MSG-T08`, `MSG-T09` acceptance tests for
//! `ums-messaging` part A (plan §5.11; SAD v3.2 §17.2, §12.2, §12.5; legacy K-08).
//!
//! Container tests (PostgreSQL 17 via `ums-test-kit`); verified on Linux CI
//! (`DEC-17`) and BLOCKED on a host without Docker. `MSG-T02`/`MSG-T06` are unit
//! tests in `src/envelope.rs`; `MSG-E01..E04` are in `tests/msg_e01_e04.rs`
//! (`MSG-E04` uses the `relay-harness` binary in `ums-system-tests`).
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};
use ums_config::{DbSettings, Secret};
use ums_db::{
    tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile,
};
use ums_messaging::{
    consumer_sql, ensure_event_log_partitions, outbox_lag, outbox_sql, outbox_write,
    partition_failure_metrics, purge_retention, Envelope, MsgError, SchemaName,
    PARTITION_FAILURES_METRIC,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const ACTOR: &str = "00000000-0000-7000-8000-0000000000c1";
const CORRELATION: &str = "01JGZ0000000000000000000AB";
const EVENT_ID: &str = "0193e4f0-0000-7000-8000-000000000001";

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
    size: u32,
    profile: TxProfile,
) -> ModulePool {
    let settings = settings_for(db, user, pgbouncer);
    ModulePool::connect(&settings, &PoolSpec::new(module, size, profile))
        .await
        .expect("connect module pool")
}

fn ctx(tenant: &str) -> TxContext {
    TxContext {
        tenant_id: tenant_id(tenant),
        user_id: Some(Uuid::parse_str(ACTOR).expect("actor uuid")),
        correlation_id: CorrelationId::parse(CORRELATION).expect("valid correlation id"),
        profile: TxProfile::Background,
    }
}

/// Apply the module outbox template to `schema` as the test admin.
fn apply_outbox_template(admin: &mut postgres::Client, schema: &str, app_role: &str) {
    let sql = outbox_sql(schema, app_role);
    admin.batch_execute(&sql).expect("apply outbox template");
}

fn sample_envelope(tenant: &str) -> Envelope {
    Envelope {
        event_id: Uuid::parse_str(EVENT_ID).expect("event id"),
        event_type: "tenancy.tenant_created".to_string(),
        schema_version: 1,
        tenant_id: tenant_id(tenant),
        occurred_at: Utc::now(),
        correlation_id: CORRELATION.to_string(),
        producer: "tenancy".to_string(),
        payload: serde_json::json!({"tenantId": tenant}),
        aggregate_id: None,
        aggregate_seq: None,
    }
}

// trace: PF-T12, MSG-T01, K08-T01, SAD-17.2
#[test]
fn msg_t01_outbox_write_in_a_rolled_back_transaction_leaves_no_row() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    apply_outbox_template(&mut admin, "tenancy", "app_tenancy");
    let rt = runtime();
    let schema = SchemaName::new("tenancy").expect("schema");
    let env = sample_envelope(TENANT_A);

    rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            2,
            TxProfile::Interactive,
        )
        .await;
        let tx_ctx = ctx(TENANT_A);

        let rolled_back: Result<(), DbError> =
            tenant_tx(&pool, &tx_ctx, async |tx: &mut TenantTx| {
                outbox_write(tx, &schema, &env)
                    .await
                    .map_err(|_| DbError::QueryFailed)?;
                Err(DbError::QueryFailed)
            })
            .await;
        assert!(rolled_back.is_err(), "the closure error must roll back");

        tenant_tx(&pool, &tx_ctx, async |tx: &mut TenantTx| {
            outbox_write(tx, &schema, &env)
                .await
                .map_err(|_| DbError::QueryFailed)
        })
        .await
        .expect("committed outbox write");
    });

    let rolled_back_rows: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = $1",
            &[&"tenancy.tenant_created"],
        )
        .expect("count outbox")
        .get(0);
    // Exactly one row: the committed write; the rolled-back one left nothing.
    assert_eq!(
        rolled_back_rows, 1,
        "only the committed outbox row persists"
    );
}

// trace: PF-T12, MSG-T03, K08-T07, SAD-12.2
#[test]
fn msg_t03_app_relay_holds_no_table_privilege_only_execute() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    apply_outbox_template(&mut admin, "tenancy", "app_tenancy");

    for table in [
        "tenancy.outbox",
        "messaging.event_log",
        "messaging.event_dedup",
        "messaging.writer_lease",
        "messaging.log_counter",
    ] {
        for privilege in ["SELECT", "INSERT", "UPDATE", "DELETE", "TRUNCATE"] {
            let allowed: bool = admin
                .query_one(
                    "SELECT has_table_privilege('app_relay', $1::text, $2::text)",
                    &[&table, &privilege],
                )
                .expect("has_table_privilege")
                .get(0);
            assert!(!allowed, "app_relay must not hold {privilege} on {table}");
        }
    }

    for function in [
        "tenancy.outbox_fetch(integer)",
        "tenancy.outbox_ack(uuid[])",
        "tenancy.purge_outbox(timestamp with time zone, integer)",
        "messaging.relay_batch(bigint, jsonb)",
        "messaging.acquire_lease(text, integer)",
        "messaging.renew_lease(bigint, integer)",
        "messaging.release_lease(bigint)",
        "messaging.outbox_unpublished_age(text)",
        "messaging.purge_outbox(text, timestamp with time zone, integer)",
    ] {
        let allowed: bool = admin
            .query_one(
                "SELECT has_function_privilege('app_relay', $1::text, 'EXECUTE')",
                &[&function],
            )
            .expect("has_function_privilege")
            .get(0);
        assert!(allowed, "app_relay must hold EXECUTE on {function}");
    }
}

// trace: PF-T12, MSG-T03, MSG-T01, SAD-12.2, SAD-17.2
#[test]
fn msg_t03b_outbox_rls_isolates_tenants_and_withholds_function_execute() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    apply_outbox_template(&mut admin, "tenancy", "app_tenancy");

    const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
    admin
        .batch_execute(
            "INSERT INTO tenancy.outbox
               (id, tenant_id, aggregate_type, event_type, payload, occurred_at)
             VALUES
               ('0193e4f0-0000-7000-8000-0000000000e1', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.isolation', '{}'::jsonb, now()),
               ('0193e4f0-0000-7000-8000-0000000000e2', '22222222-2222-4222-8222-222222222222',
                'item', 'tenancy.isolation', '{}'::jsonb, now());",
        )
        .expect("seed outbox for two tenants");

    // Module app roles may append and read their own tenant's rows only; they
    // must never mark rows published or delete them (least privilege).
    for (privilege, expected) in [
        ("SELECT", true),
        ("INSERT", true),
        ("UPDATE", false),
        ("DELETE", false),
    ] {
        let allowed: bool = admin
            .query_one(
                "SELECT has_table_privilege('app_tenancy', 'tenancy.outbox', $1::text)",
                &[&privilege],
            )
            .expect("has_table_privilege app_tenancy")
            .get(0);
        assert_eq!(
            allowed, expected,
            "app_tenancy {privilege} on tenancy.outbox must be {expected}"
        );
    }

    // Relay/retention functions are EXECUTE-only for app_relay, never PUBLIC
    // and never the module role.
    for function in [
        "tenancy.outbox_fetch(integer)",
        "tenancy.outbox_ack(uuid[])",
        "tenancy.purge_outbox(timestamp with time zone, integer)",
        "messaging.relay_batch(bigint, jsonb)",
        "messaging.purge_event_dedup(timestamp with time zone, integer)",
        "messaging.purge_event_log(timestamp with time zone, integer)",
        "messaging.purge_outbox(text, timestamp with time zone, integer)",
    ] {
        for role in ["app_tenancy", "public"] {
            let allowed: bool = admin
                .query_one(
                    "SELECT has_function_privilege($1::text, $2::text, 'EXECUTE')",
                    &[&role, &function],
                )
                .expect("has_function_privilege")
                .get(0);
            assert!(!allowed, "{role} must not hold EXECUTE on {function}");
        }
    }

    let rt = runtime();
    rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_tenancy",
            false,
            ModuleName::Tenancy,
            2,
            TxProfile::Interactive,
        )
        .await;

        let seen_a = tenant_tx(&pool, &ctx(TENANT_A), async |tx: &mut TenantTx| {
            tx.query_scalar_i64_with(
                "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = 'tenancy.isolation'",
                &[],
            )
            .await
        })
        .await
        .expect("tenant A read");
        assert_eq!(seen_a, 1, "tenant A sees only its own outbox row");

        let seen_b = tenant_tx(&pool, &ctx(TENANT_B), async |tx: &mut TenantTx| {
            tx.query_scalar_i64_with(
                "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = 'tenancy.isolation'",
                &[],
            )
            .await
        })
        .await
        .expect("tenant B read");
        assert_eq!(seen_b, 1, "tenant B sees only its own outbox row");

        // Tenant A cannot append a row stamped with tenant B's id (WITH CHECK).
        let rejected = tenant_tx(&pool, &ctx(TENANT_A), async |tx: &mut TenantTx| {
            tx.execute_with(
                "INSERT INTO tenancy.outbox
                   (id, tenant_id, aggregate_type, event_type, payload, occurred_at)
                 VALUES ($1::text::uuid, $2::text::uuid, 'item', 'tenancy.isolation',
                         '{}'::jsonb, now())",
                &["0193e4f0-0000-7000-8000-0000000000e3", TENANT_B],
            )
            .await?;
            Ok(())
        })
        .await;
        assert!(
            rejected.is_err(),
            "a cross-tenant outbox insert must be rejected by RLS WITH CHECK"
        );

        // The module role cannot call the relay read path directly.
        let denied = tenant_tx(&pool, &ctx(TENANT_A), async |tx: &mut TenantTx| {
            tx.query_scalar_i64_with("SELECT count(*)::bigint FROM tenancy.outbox_fetch(10)", &[])
                .await
        })
        .await;
        assert!(
            denied.is_err(),
            "app_tenancy must not execute tenancy.outbox_fetch"
        );
    });
}

// trace: PF-T12, MSG-T07, K08-T14, SAD-17.2
#[test]
fn msg_t07_outbox_lag_reflects_the_oldest_unsent_row() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    apply_outbox_template(&mut admin, "tenancy", "app_tenancy");

    // Oldest unsent row: 10 minutes old. A published row is newer and ignored.
    admin
        .batch_execute(
            "INSERT INTO tenancy.outbox
               (id, tenant_id, aggregate_type, event_type, payload, occurred_at)
             VALUES
               ('0193e4f0-0000-7000-8000-0000000000a1', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.tenant_created', '{}'::jsonb, now() - interval '10 minutes'),
               ('0193e4f0-0000-7000-8000-0000000000a2', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.tenant_created', '{}'::jsonb, now() - interval '2 minutes');
             UPDATE tenancy.outbox SET published_at = now()
              WHERE id = '0193e4f0-0000-7000-8000-0000000000a2';",
        )
        .expect("seed outbox");

    let rt = runtime();
    let schema = SchemaName::new("tenancy").expect("schema");
    let lag: Duration = rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_relay",
            false,
            ModuleName::Relay,
            2,
            TxProfile::Background,
        )
        .await;
        outbox_lag(&pool, &schema).await.expect("outbox_lag")
    });
    assert!(
        lag >= Duration::from_secs(9 * 60) && lag < Duration::from_secs(11 * 60),
        "lag should be about 10 minutes, got {lag:?}"
    );
}

// trace: PF-T12, MSG-T08, SAD-12.5
#[test]
fn msg_t08_purge_retention_applies_windows_with_injected_clock() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    apply_outbox_template(&mut admin, "tenancy", "app_tenancy");
    admin
        .batch_execute(&consumer_sql("tenancy", "app_tenancy").expect("consumer template"))
        .expect("apply consumer template");

    // Ensure the partitions for the seeded event_log rows exist. The migration
    // chain only pre-creates the partition of the month it was applied in, so
    // the 100-day-old and the 10-day-old row can fall in months with no
    // partition once the calendar month has moved on.
    admin
        .batch_execute(
            "SELECT messaging.ensure_month_partition(now());
             SELECT messaging.ensure_month_partition(now() - interval '10 days');
             SELECT messaging.ensure_month_partition(now() - interval '100 days');
             INSERT INTO tenancy.outbox
               (id, tenant_id, aggregate_type, event_type, payload, occurred_at, published_at)
             VALUES
               -- sent 8 days ago: must be deleted
               ('0193e4f0-0000-7000-8000-0000000000b1', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.old_sent', '{}'::jsonb, now() - interval '9 days', now() - interval '8 days'),
               -- sent 6 days ago: must stay
               ('0193e4f0-0000-7000-8000-0000000000b2', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.recent_sent', '{}'::jsonb, now() - interval '7 days', now() - interval '6 days'),
               -- unsent 100 days old: must never be deleted
               ('0193e4f0-0000-7000-8000-0000000000b3', '11111111-1111-4111-8111-111111111111',
                'item', 'tenancy.unsent', '{}'::jsonb, now() - interval '100 days', NULL);
             INSERT INTO messaging.event_dedup (event_id, log_seq, inserted_at)
             VALUES
               ('0193e4f0-0000-7000-8000-0000000000c1', 1, now() - interval '31 days'),
               ('0193e4f0-0000-7000-8000-0000000000c2', 2, now() - interval '29 days');
             INSERT INTO messaging.event_log
               (log_seq, event_id, tenant_id, producer, event_type, event_version, payload, occurred_at, recorded_at)
             VALUES
               (1, '0193e4f0-0000-7000-8000-0000000000d1', '11111111-1111-4111-8111-111111111111',
                'tenancy', 'tenancy.old_log', 1, '{}'::jsonb, now() - interval '100 days', now() - interval '100 days'),
               (2, '0193e4f0-0000-7000-8000-0000000000d2', '11111111-1111-4111-8111-111111111111',
                'tenancy', 'tenancy.recent_log', 1, '{}'::jsonb, now() - interval '10 days', now() - interval '10 days');
             INSERT INTO tenancy.dead_letter
               (id, consumer, event_id, tenant_id, aggregate_id, aggregate_seq, payload,
                error, attempts, log_seq, skipped_reason, resolved_at, created_at)
             VALUES
               -- unresolved 100 days old: must never be deleted
               ('0193e4f0-0000-7000-8000-0000000000f1', 'msg-t08', '0193e4f0-0000-7000-8000-0000000000f2',
                '11111111-1111-4111-8111-111111111111', '0193e4f0-0000-7000-8000-000000000001',
                1, '{}'::jsonb, 'poison', 10, 1, NULL, NULL, now() - interval '100 days'),
               -- resolved 100 days ago: must be deleted
               ('0193e4f0-0000-7000-8000-0000000000f3', 'msg-t08', '0193e4f0-0000-7000-8000-0000000000f4',
                '11111111-1111-4111-8111-111111111111', '0193e4f0-0000-7000-8000-000000000002',
                1, '{}'::jsonb, 'poison', 10, 1, 'known bad payload', now() - interval '100 days', now() - interval '101 days'),
               -- resolved 10 days ago: must stay
               ('0193e4f0-0000-7000-8000-0000000000f5', 'msg-t08', '0193e4f0-0000-7000-8000-0000000000f6',
                '11111111-1111-4111-8111-111111111111', '0193e4f0-0000-7000-8000-000000000003',
                1, '{}'::jsonb, 'poison', 10, 1, 'known bad payload', now() - interval '10 days', now() - interval '11 days');",
        )
        .expect("seed retention rows");

    let rt = runtime();
    let now = Utc::now();
    let report = rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_relay",
            false,
            ModuleName::Relay,
            2,
            TxProfile::Background,
        )
        .await;
        purge_retention(&pool, now).await.expect("purge_retention")
    });
    assert!(report.outbox_rows >= 1, "one old sent outbox row deleted");
    assert!(report.event_dedup_rows >= 1, "one old dedup row deleted");
    assert!(report.event_log_rows >= 1, "one old log row deleted");
    assert!(
        report.dead_letter_rows >= 1,
        "one old resolved dead letter deleted"
    );

    let old_sent: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = 'tenancy.old_sent'",
            &[],
        )
        .expect("count old sent")
        .get(0);
    let recent_sent: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = 'tenancy.recent_sent'",
            &[],
        )
        .expect("count recent sent")
        .get(0);
    let unsent: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.outbox WHERE event_type = 'tenancy.unsent'",
            &[],
        )
        .expect("count unsent")
        .get(0);
    assert_eq!(old_sent, 0, "sent row older than 7 days is deleted");
    assert_eq!(recent_sent, 1, "sent row within 7 days is kept");
    assert_eq!(unsent, 1, "unsent outbox row is never deleted");

    let old_dedup: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_dedup WHERE inserted_at < now() - interval '30 days'",
            &[],
        )
        .expect("count old dedup")
        .get(0);
    assert_eq!(old_dedup, 0, "event_dedup older than 30 days is deleted");
    let recent_dedup: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_dedup WHERE inserted_at >= now() - interval '30 days'",
            &[],
        )
        .expect("count recent dedup")
        .get(0);
    assert_eq!(recent_dedup, 1, "event_dedup within 30 days is kept");
    let old_log: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type = 'tenancy.old_log'",
            &[],
        )
        .expect("count old log")
        .get(0);
    assert_eq!(old_log, 0, "event_log older than 90 days is deleted");
    let recent_log: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM messaging.event_log WHERE event_type = 'tenancy.recent_log'",
            &[],
        )
        .expect("count recent log")
        .get(0);
    assert_eq!(recent_log, 1, "event_log within 90 days is kept");

    let unresolved_dlq: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.dead_letter
              WHERE event_id = '0193e4f0-0000-7000-8000-0000000000f2'",
            &[],
        )
        .expect("count unresolved dead letter")
        .get(0);
    let old_resolved_dlq: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.dead_letter
              WHERE event_id = '0193e4f0-0000-7000-8000-0000000000f4'",
            &[],
        )
        .expect("count old resolved dead letter")
        .get(0);
    let recent_resolved_dlq: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM tenancy.dead_letter
              WHERE event_id = '0193e4f0-0000-7000-8000-0000000000f6'",
            &[],
        )
        .expect("count recent resolved dead letter")
        .get(0);
    assert_eq!(
        unresolved_dlq, 1,
        "unresolved dead_letter row is never deleted"
    );
    assert_eq!(
        old_resolved_dlq, 0,
        "resolved dead_letter row older than 90 days is deleted"
    );
    assert_eq!(
        recent_resolved_dlq, 1,
        "resolved dead_letter row within 90 days is kept"
    );
}

// trace: PF-T12, MSG-T09, SAD-12.5
#[test]
fn msg_t09_event_log_partition_is_precreated_and_failure_raises_metric() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();
    let future = Utc::now() + ChronoDuration::days(70);

    let report = rt.block_on(async {
        let pool = pool_for(
            &db,
            "migrator",
            false,
            ModuleName::Platform,
            2,
            TxProfile::Background,
        )
        .await;
        let first = ensure_event_log_partitions(&pool, future)
            .await
            .expect("partition pre-created");
        let second = ensure_event_log_partitions(&pool, future)
            .await
            .expect("partition idempotent");
        (first, second)
    });
    assert!(
        !report.0.already_existed,
        "first call creates the partition"
    );
    assert!(
        report.1.already_existed,
        "second call reports already existing"
    );
    let month = report.0.month.clone();
    let exists: i64 = admin
        .query_one(
            "SELECT count(*)::bigint FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'messaging' AND c.relname = $1",
            &[&month],
        )
        .expect("partition exists")
        .get(0);
    assert_eq!(exists, 1, "partition {month} must exist");

    let before = partition_failure_metrics().messaging_partition_failures_total();
    let failed = rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_relay",
            false,
            ModuleName::Relay,
            2,
            TxProfile::Background,
        )
        .await;
        ensure_event_log_partitions(&pool, Utc::now() + ChronoDuration::days(140)).await
    });
    assert!(
        matches!(failed, Err(MsgError::Db(_))),
        "a role without EXECUTE fails: {failed:?}"
    );
    let after = partition_failure_metrics().messaging_partition_failures_total();
    assert_eq!(after, before + 1, "failure increments the alert metric");
    let rendered = partition_failure_metrics().render_prometheus();
    assert!(rendered.contains(PARTITION_FAILURES_METRIC));
}
