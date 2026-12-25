//! `AUD-01..AUD-05`, `AUD-08`, `AUD-09` acceptance tests for `ums-audit`
//! (plan §5.10; SAD v3.2 §15.5, §12.2, §12.5, §13.2; `DEC-PF-12`; legacy
//! K-07).
//!
//! Container tests (PostgreSQL 17 + PgBouncer via `ums-test-kit`); verified on
//! Linux CI (`DEC-17`) and BLOCKED on a host without Docker. `AUD-06` is a
//! unit test in `src/entry.rs`; `AUD-07` is in `tests/aud_07_anchor.rs`.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use chrono::{Duration as ChronoDuration, Utc};
use ums_audit::{
    append, chain_pending, ensure_partition, partition_failure_metrics, verify_chain, AuditEntry,
    AuditError, ChainStatus, Chainer, ChainerOutcome, PARTITION_FAILURES_METRIC,
};
use ums_config::{DbSettings, Secret};
use ums_db::lease::HolderId;
use ums_db::{
    tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext, TxProfile,
};
use ums_problem::CorrelationId;
use ums_test_kit::db::TestDb;
use uuid::Uuid;

const TENANT_A: &str = "11111111-1111-4111-8111-111111111111";
const TENANT_B: &str = "22222222-2222-4222-8222-222222222222";
const ACTOR: &str = "00000000-0000-7000-8000-0000000000c1";
const CORRELATION: &str = "01JGZ0000000000000000000AB";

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

fn ctx(tenant: &str, user_id: Option<Uuid>) -> TxContext {
    TxContext {
        tenant_id: tenant_id(tenant),
        user_id,
        correlation_id: CorrelationId::parse(CORRELATION).expect("valid correlation id"),
        profile: TxProfile::Background,
    }
}

async fn append_one(pool: &ModulePool, tx_ctx: &TxContext, entry: AuditEntry) -> i64 {
    tenant_tx(pool, tx_ctx, async |tx: &mut TenantTx| {
        append(tx, &entry).await.map_err(|_| DbError::QueryFailed)
    })
    .await
    .expect("audit append commits")
}

fn count_rows(admin: &mut postgres::Client, tenant: &str, action: &str) -> i64 {
    let tenant_text = tenant.to_string();
    admin
        .query_one(
            "SELECT count(*)::bigint FROM audit.audit_entry
              WHERE tenant_id = $1::text::uuid AND action = $2",
            &[&tenant_text, &action],
        )
        .expect("count audit rows")
        .get(0)
}

fn assert_rejected(err: postgres::Error, needles: &[&str]) {
    let message = err.to_string().to_lowercase();
    assert!(
        needles.iter().any(|needle| message.contains(needle)),
        "unexpected error (expected one of {needles:?}): {message}"
    );
}

async fn chain_task(pool: ModulePool, tenant: Uuid) -> Result<u64, AuditError> {
    chain_pending(&pool, Some(tenant), 1000).await
}

// trace: PF-T11, AUD-01, K07-T01, K07-T02, SAD-15.5
#[test]
fn aud_01_append_is_transactional_captures_context_and_rejects_blank_action() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();

    rt.block_on(async {
        let pool = pool_for(
            &db,
            "app_kernel",
            true,
            ModuleName::Kernel,
            2,
            TxProfile::Interactive,
        )
        .await;
        let ctx_a = ctx(TENANT_A, Some(Uuid::parse_str(ACTOR).expect("actor uuid")));

        // Rolled-back transaction leaves no entry behind.
        let rolled_back: Result<(), DbError> =
            tenant_tx(&pool, &ctx_a, async |tx: &mut TenantTx| {
                let entry = AuditEntry::new("TEST.ROLLBACK");
                let _seq = append(tx, &entry).await.map_err(|_| DbError::QueryFailed)?;
                Err(DbError::QueryFailed)
            })
            .await;
        assert!(rolled_back.is_err(), "the transaction rolls back");
        assert_eq!(
            count_rows(&mut admin, TENANT_A, "TEST.ROLLBACK"),
            0,
            "a rolled-back append must leave no audit entry"
        );

        // Blank action is rejected before the database is touched.
        let invalid = tenant_tx(&pool, &ctx_a, async |tx: &mut TenantTx| {
            Ok::<bool, DbError>(matches!(
                append(tx, &AuditEntry::new("   ")).await,
                Err(AuditError::InvalidEntry(_))
            ))
        })
        .await
        .expect("validation transaction");
        assert!(invalid, "a blank action must be rejected as InvalidEntry");

        // Committed transaction writes the entry and captures context fields.
        let resource_id =
            Uuid::parse_str("00000000-0000-7000-8000-0000000000e1").expect("resource");
        let entry = AuditEntry {
            action: "TEST.COMMIT".to_string(),
            resource_type: Some("sample.item".to_string()),
            resource_id: Some(resource_id),
            purpose: Some("test".to_string()),
            details: Some(serde_json::json!({"ok": true})),
            actor_role: Some("admin".to_string()),
        };
        let seq = append_one(&pool, &ctx_a, entry).await;
        assert!(seq > 0, "append returns the assigned seq");
        assert_eq!(
            count_rows(&mut admin, TENANT_A, "TEST.COMMIT"),
            1,
            "the committed append must persist one entry"
        );

        let row = admin
            .query_one(
                "SELECT tenant_id::text AS tenant_id, actor_id::text AS actor_id, actor_role,
                        action, resource_type, resource_id::text AS resource_id, purpose,
                        correlation_id, details::text AS details
                   FROM audit.audit_entry
                  WHERE seq = $1",
                &[&seq],
            )
            .expect("select audit row");
        let row_tenant: Option<String> = row.get("tenant_id");
        let row_actor: Option<String> = row.get("actor_id");
        let row_actor_role: Option<String> = row.get("actor_role");
        let row_action: String = row.get("action");
        let row_resource_type: Option<String> = row.get("resource_type");
        let row_resource_id: Option<String> = row.get("resource_id");
        let row_purpose: Option<String> = row.get("purpose");
        let row_correlation: Option<String> = row.get("correlation_id");
        let row_details: Option<String> = row.get("details");

        assert_eq!(row_tenant.as_deref(), Some(TENANT_A));
        assert_eq!(row_actor.as_deref(), Some(ACTOR));
        assert_eq!(row_actor_role.as_deref(), Some("admin"));
        assert_eq!(row_action, "TEST.COMMIT");
        assert_eq!(row_resource_type.as_deref(), Some("sample.item"));
        let resource_text = resource_id.to_string();
        assert_eq!(row_resource_id.as_deref(), Some(resource_text.as_str()));
        assert_eq!(row_purpose.as_deref(), Some("test"));
        assert_eq!(row_correlation.as_deref(), Some(CORRELATION));
        let details: serde_json::Value =
            serde_json::from_str(&row_details.expect("details present")).expect("details json");
        assert_eq!(details, serde_json::json!({"ok": true}));
    });
}

// trace: PF-T11, AUD-02, K07-T03, K07-T04, K07-T05, SAD-15.5, SAD-12.2
#[test]
fn aud_02_update_delete_truncate_rejected_for_app_roles_owner_and_superuser() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let tenant_text = TENANT_A.to_string();
    admin
        .execute(
            "INSERT INTO audit.audit_entry (tenant_id, action)
             VALUES ($1::text::uuid, 'TEST.SEED')",
            &[&tenant_text],
        )
        .expect("seed audit row as superuser");

    // Application role: no table privilege at all (append-only via function).
    let mut app = db.client_as("app_identity").expect("app_identity client");
    assert_rejected(
        app.execute("UPDATE audit.audit_entry SET action = 'HACKED'", &[])
            .expect_err("app role UPDATE must fail"),
        &["permission denied", "append-only"],
    );
    assert_rejected(
        app.execute("DELETE FROM audit.audit_entry", &[])
            .expect_err("app role DELETE must fail"),
        &["permission denied", "append-only"],
    );
    assert_rejected(
        app.execute("TRUNCATE audit.audit_entry", &[])
            .expect_err("app role TRUNCATE must fail"),
        &["permission denied", "append-only"],
    );
    assert_rejected(
        app.query("SELECT * FROM audit.audit_entry", &[])
            .expect_err("app role SELECT must fail"),
        &["permission denied"],
    );

    // Table owner (migrator): UPDATE hits the append-only trigger.
    let mut owner = db.client_as("migrator").expect("migrator client");
    assert_rejected(
        owner
            .execute("UPDATE audit.audit_entry SET action = 'HACKED'", &[])
            .expect_err("owner UPDATE must fail"),
        &["append-only"],
    );
    assert_rejected(
        owner
            .execute("TRUNCATE audit.audit_entry", &[])
            .expect_err("owner TRUNCATE must fail"),
        &["append-only", "permission denied"],
    );

    // Superuser: the triggers still refuse mutation.
    assert_rejected(
        admin
            .execute("UPDATE audit.audit_entry SET action = 'HACKED'", &[])
            .expect_err("superuser UPDATE must fail"),
        &["append-only"],
    );
    assert_rejected(
        admin
            .execute("TRUNCATE audit.audit_entry", &[])
            .expect_err("superuser TRUNCATE must fail"),
        &["append-only"],
    );

    // Nothing changed underneath the rejected statements.
    assert_eq!(count_rows(&mut admin, TENANT_A, "TEST.SEED"), 1);
    assert_eq!(count_rows(&mut admin, TENANT_A, "HACKED"), 0);
}

// trace: PF-T11, AUD-03, K07-T06, K07-T07, K07-T08, K07-T09, K07-T11, SAD-15.5
#[test]
fn aud_03_chain_pending_links_entries_and_verify_chain_succeeds() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();

    rt.block_on(async {
        let write_pool = pool_for(
            &db,
            "app_kernel",
            true,
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let chainer_pool = pool_for(
            &db,
            "app_audit_chainer",
            false,
            ModuleName::Audit,
            1,
            TxProfile::Background,
        )
        .await;
        let ctx_a = ctx(TENANT_A, None);
        let ctx_b = ctx(TENANT_B, None);
        let tenant_a = tenant_id(TENANT_A);
        let tenant_b = tenant_id(TENANT_B);

        for action in ["TEST.A.1", "TEST.A.2", "TEST.A.3"] {
            append_one(&write_pool, &ctx_a, AuditEntry::new(action)).await;
        }
        for action in ["TEST.B.1", "TEST.B.2"] {
            append_one(&write_pool, &ctx_b, AuditEntry::new(action)).await;
        }

        let sealed_a = chain_pending(&chainer_pool, Some(tenant_a), 1000)
            .await
            .expect("chain tenant A");
        assert_eq!(sealed_a, 3, "all three pending tenant A entries are linked");
        let again = chain_pending(&chainer_pool, Some(tenant_a), 1000)
            .await
            .expect("re-run chain tenant A");
        assert_eq!(again, 0, "re-running chain_pending is a no-op");
        let sealed_b = chain_pending(&chainer_pool, Some(tenant_b), 1000)
            .await
            .expect("chain tenant B");
        assert_eq!(sealed_b, 2, "tenant B has its own chain");

        let report_a = verify_chain(&chainer_pool, Some(tenant_a), None, None)
            .await
            .expect("verify tenant A");
        assert!(
            report_a.is_ok(),
            "healthy tenant A chain verifies: {report_a:?}"
        );
        assert_eq!(report_a.from, 1);
        let report_b = verify_chain(&chainer_pool, Some(tenant_b), None, None)
            .await
            .expect("verify tenant B");
        assert!(
            report_b.is_ok(),
            "healthy tenant B chain verifies: {report_b:?}"
        );

        let segment = verify_chain(&chainer_pool, Some(tenant_a), Some(2), Some(3))
            .await
            .expect("verify segment");
        assert!(
            segment.is_ok(),
            "segment 2..=3 anchors on position 1: {segment:?}"
        );

        // Dense per-tenant positions and a stored hash per chained row.
        let tenant_text = TENANT_A.to_string();
        let positions: Vec<i64> = admin
            .query(
                "SELECT chain_pos FROM audit.audit_entry
                  WHERE tenant_id = $1::text::uuid AND chain_pos IS NOT NULL
                  ORDER BY chain_pos",
                &[&tenant_text],
            )
            .expect("positions")
            .into_iter()
            .map(|row| row.get(0))
            .collect();
        assert_eq!(positions, vec![1, 2, 3], "chain_pos is dense 1..N");

        let hashed: i64 = admin
            .query_one(
                "SELECT count(*)::bigint FROM audit.audit_entry
                  WHERE tenant_id = $1::text::uuid AND chain_pos IS NOT NULL
                    AND entry_hash IS NOT NULL",
                &[&tenant_text],
            )
            .expect("hashed count")
            .get(0);
        assert_eq!(hashed, 3, "every chained entry carries entry_hash");

        // canonical() is key-order independent (K07-T11).
        let mut tx = chainer_pool
            .begin(TxProfile::Background)
            .await
            .expect("begin canonical probe");
        let same = tx
            .query_scalar_i64(
                r#"SELECT (audit.canonical('{"a":1,"b":2}'::jsonb)
                          = audit.canonical('{"b":2,"a":1}'::jsonb))::int"#,
            )
            .await
            .expect("canonical compare");
        tx.rollback().await.expect("rollback canonical probe");
        assert_eq!(same, 1, "canonical() must be key-order independent");
    });
}

// trace: PF-T11, AUD-04, K07-T10, SAD-15.5
#[test]
fn aud_04_tampering_with_a_chained_entry_is_detected_and_position_reported() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();

    rt.block_on(async {
        let write_pool = pool_for(
            &db,
            "app_kernel",
            true,
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let chainer_pool = pool_for(
            &db,
            "app_audit_chainer",
            false,
            ModuleName::Audit,
            1,
            TxProfile::Background,
        )
        .await;
        let ctx_a = ctx(TENANT_A, None);
        let tenant_a = tenant_id(TENANT_A);

        for action in ["TEST.T1", "TEST.T2", "TEST.T3"] {
            append_one(&write_pool, &ctx_a, AuditEntry::new(action)).await;
        }
        let sealed = chain_pending(&chainer_pool, Some(tenant_a), 1000)
            .await
            .expect("chain");
        assert_eq!(sealed, 3);
        let healthy = verify_chain(&chainer_pool, Some(tenant_a), None, None)
            .await
            .expect("verify healthy");
        assert!(healthy.is_ok(), "chain is healthy before tampering");

        // Simulate a superuser breach: transaction-local replica mode bypasses
        // the origin-only mutation triggers, then alter one chained row.
        let tenant_text = TENANT_A.to_string();
        let mut tamper = admin.transaction().expect("tamper transaction");
        tamper
            .batch_execute("SET LOCAL session_replication_role = replica")
            .expect("enter replica role for this transaction");
        let updated = tamper
            .execute(
                "UPDATE audit.audit_entry SET action = 'TAMPERED'
                  WHERE tenant_id = $1::text::uuid AND chain_pos = 2",
                &[&tenant_text],
            )
            .expect("superuser tamper");
        tamper.commit().expect("commit tamper");
        assert_eq!(updated, 1, "tamper touches exactly one chained row");

        let tampered = verify_chain(&chainer_pool, Some(tenant_a), None, None)
            .await
            .expect("verify tampered");
        assert!(!tampered.is_ok(), "tampering must be detected");
        assert_eq!(
            tampered.broken_at(),
            Some(2),
            "the first break position is reported"
        );
        assert_eq!(tampered.status, ChainStatus::Broken { position: 2 });

        let prefix = verify_chain(&chainer_pool, Some(tenant_a), Some(1), Some(1))
            .await
            .expect("verify prefix");
        assert!(
            prefix.is_ok(),
            "a segment before the tampered row still verifies"
        );
    });
}

// trace: PF-T11, AUD-05, DEC-PF-12, ADR-49, K07-T08, SAD-13.2
#[test]
fn aud_05_two_chainer_instances_one_active_one_idle_and_concurrent_chain_pending_is_valid() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();

    rt.block_on(async {
        let lease_pool = pool_for(
            &db,
            "app_kernel",
            true,
            ModuleName::Kernel,
            2,
            TxProfile::Background,
        )
        .await;
        let chainer_pool = pool_for(
            &db,
            "app_audit_chainer",
            false,
            ModuleName::Audit,
            1,
            TxProfile::Background,
        )
        .await;
        let concurrency_pool = pool_for(
            &db,
            "migrator",
            false,
            ModuleName::Audit,
            2,
            TxProfile::Background,
        )
        .await;
        let ctx_a = ctx(TENANT_A, None);
        let tenant_a = tenant_id(TENANT_A);

        for action in ["TEST.C.1", "TEST.C.2", "TEST.C.3"] {
            append_one(&lease_pool, &ctx_a, AuditEntry::new(action)).await;
        }

        let mut chainer_a = Chainer::new(
            lease_pool.clone(),
            chainer_pool.clone(),
            HolderId::new("chainer-a").expect("holder a"),
            Duration::from_secs(15),
            1000,
        )
        .expect("chainer a");
        let mut chainer_b = Chainer::new(
            lease_pool.clone(),
            chainer_pool.clone(),
            HolderId::new("chainer-b").expect("holder b"),
            Duration::from_secs(15),
            1000,
        )
        .expect("chainer b");

        let first = chainer_a
            .run_once(Some(tenant_a))
            .await
            .expect("chainer a first tick");
        let epoch = match first {
            ChainerOutcome::Linked {
                sealed,
                failed,
                epoch,
            } => {
                assert_eq!(sealed, 3, "the active chainer seals every pending entry");
                assert_eq!(failed, 0, "no tenant fails");
                epoch
            }
            other => panic!("expected Linked outcome, got {other:?}"),
        };
        assert!(epoch > 0, "the lease carries a fencing epoch");
        assert!(chainer_a.is_leader());
        assert_eq!(chainer_a.epoch(), Some(epoch));

        let idle = chainer_b
            .run_once(Some(tenant_a))
            .await
            .expect("chainer b tick");
        assert_eq!(
            idle,
            ChainerOutcome::NotLeader,
            "the second instance is idle while the lease is held"
        );
        assert!(!chainer_b.is_leader());

        let renewed = chainer_a
            .run_once(Some(tenant_a))
            .await
            .expect("chainer a renew tick");
        assert_eq!(
            renewed,
            ChainerOutcome::Linked {
                sealed: 0,
                failed: 0,
                epoch,
            },
            "renewal keeps the same fencing epoch and links nothing new"
        );

        chainer_a.release_lease().await.expect("release lease");
        assert!(!chainer_a.is_leader());

        let takeover = chainer_b
            .run_once(Some(tenant_a))
            .await
            .expect("chainer b takeover tick");
        let second_epoch = match takeover {
            ChainerOutcome::Linked {
                sealed,
                failed,
                epoch,
            } => {
                assert_eq!(sealed, 0);
                assert_eq!(failed, 0);
                epoch
            }
            other => panic!("expected second instance to take over, got {other:?}"),
        };
        assert!(
            second_epoch > epoch,
            "a new acquire bumps the fencing epoch ({second_epoch} <= {epoch})"
        );

        // Concurrent chain_pending invocations over the same tenant chain.
        for action in ["TEST.C.4", "TEST.C.5", "TEST.C.6", "TEST.C.7", "TEST.C.8"] {
            append_one(&lease_pool, &ctx_a, AuditEntry::new(action)).await;
        }
        let task_pool_1 = concurrency_pool.clone();
        let task_pool_2 = concurrency_pool.clone();
        let handle_1 = tokio::spawn(chain_task(task_pool_1, tenant_a));
        let handle_2 = tokio::spawn(chain_task(task_pool_2, tenant_a));
        let sealed_1 = handle_1
            .await
            .expect("join first chain task")
            .expect("first chain task");
        let sealed_2 = handle_2
            .await
            .expect("join second chain task")
            .expect("second chain task");
        assert_eq!(
            sealed_1 + sealed_2,
            5,
            "both concurrent invocations together seal exactly the pending rows"
        );

        let verified = verify_chain(&chainer_pool, Some(tenant_a), None, None)
            .await
            .expect("verify after concurrent sealing");
        assert!(verified.is_ok(), "the chain stays valid: {verified:?}");

        let tenant_text = TENANT_A.to_string();
        let pending: i64 = admin
            .query_one(
                "SELECT count(*)::bigint FROM audit.audit_entry
                  WHERE tenant_id = $1::text::uuid AND chain_pos IS NULL",
                &[&tenant_text],
            )
            .expect("pending count")
            .get(0);
        assert_eq!(pending, 0, "no pending entries remain");
        let max_position: Option<i64> = admin
            .query_one(
                "SELECT max(chain_pos)::bigint FROM audit.audit_entry
                  WHERE tenant_id = $1::text::uuid",
                &[&tenant_text],
            )
            .expect("max chain position")
            .get(0);
        assert_eq!(max_position, Some(8), "the chain is dense 1..=8");
    });
}

// trace: PF-T11, AUD-08, ISSUE-005, SAD-15.5, SAD-12.2
#[test]
fn aud_08_non_superuser_owner_cannot_disable_the_audit_guard_triggers() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let mut owner = db.client_as("migrator").expect("migrator client");

    let owner_is_superuser: bool = admin
        .query_one(
            "SELECT r.rolsuper FROM pg_class c JOIN pg_roles r ON r.oid = c.relowner
              WHERE c.oid = 'audit.audit_entry'::regclass",
            &[],
        )
        .expect("table owner")
        .get(0);
    assert!(
        !owner_is_superuser,
        "the audit table owner must be a non-superuser role"
    );

    assert_rejected(
        owner
            .batch_execute("ALTER TABLE audit.audit_entry DISABLE TRIGGER audit_entry_immutable")
            .expect_err("disabling the immutable trigger must be refused"),
        &["disabled", "refused", "permission denied", "insufficient"],
    );
    assert_rejected(
        owner
            .batch_execute("ALTER TABLE audit.audit_entry DISABLE TRIGGER audit_entry_no_truncate")
            .expect_err("disabling the truncate trigger must be refused"),
        &["disabled", "refused", "permission denied", "insufficient"],
    );
    assert_rejected(
        owner
            .batch_execute("DROP TRIGGER audit_entry_immutable ON audit.audit_entry")
            .expect_err("dropping an audit guard trigger must be refused"),
        &["protected", "refused", "permission denied", "audit schema"],
    );

    let enabled_guards: i64 = admin
        .query_one(
            "SELECT count(*)::bigint
               FROM pg_trigger t
               JOIN pg_class c ON c.oid = t.tgrelid
               JOIN pg_namespace n ON n.oid = c.relnamespace
              WHERE n.nspname = 'audit' AND c.relname = 'audit_entry'
                AND t.tgname IN ('audit_entry_immutable', 'audit_entry_no_truncate')
                AND NOT t.tgisinternal AND t.tgenabled = 'O'",
            &[],
        )
        .expect("guard state")
        .get(0);
    assert_eq!(
        enabled_guards, 2,
        "both audit guard triggers remain installed and enabled"
    );
}

// trace: PF-T11, AUD-09, SAD-12.5, SAD-15.5, DEC-PF-10
#[test]
fn aud_09_future_month_partition_is_precreated_and_failure_raises_alert_metric() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let mut admin = db.client_as("postgres").expect("postgres client");
    let rt = runtime();

    rt.block_on(async {
        let migrator_pool = pool_for(
            &db,
            "migrator",
            false,
            ModuleName::Audit,
            1,
            TxProfile::Background,
        )
        .await;
        let failing_pool = pool_for(
            &db,
            "app_audit_chainer",
            false,
            ModuleName::Audit,
            1,
            TxProfile::Background,
        )
        .await;

        let now = Utc::now();
        let future = now + ChronoDuration::days(75);
        let month = format!("audit_entry_{}", future.format("%Y%m"));

        let first = ensure_partition(&migrator_pool, future)
            .await
            .expect("pre-create future partition");
        assert_eq!(first.month, month);
        assert!(
            !first.already_existed,
            "the future month partition does not exist before the call"
        );
        let second = ensure_partition(&migrator_pool, future)
            .await
            .expect("idempotent pre-create");
        assert_eq!(second.month, month);
        assert!(
            second.already_existed,
            "re-running reports the partition exists"
        );

        let partition_count: i64 = admin
            .query_one(
                "SELECT count(*)::bigint
                   FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'audit' AND c.relname = $1",
                &[&month],
            )
            .expect("partition exists")
            .get(0);
        assert_eq!(partition_count, 1, "the future month partition exists");

        let guard_count: i64 = admin
            .query_one(
                "SELECT count(*)::bigint
                   FROM pg_trigger t
                   JOIN pg_class c ON c.oid = t.tgrelid
                   JOIN pg_namespace n ON n.oid = c.relnamespace
                  WHERE n.nspname = 'audit' AND c.relname = $1
                    AND t.tgname = 'audit_entry_no_truncate' AND NOT t.tgisinternal",
                &[&month],
            )
            .expect("partition guard")
            .get(0);
        assert_eq!(guard_count, 1, "a new partition is TRUNCATE-guarded");

        // A role without EXECUTE fails; the failure must raise the alert metric.
        let before = partition_failure_metrics().render_prometheus();
        let failing_month = now + ChronoDuration::days(135);
        let failed = ensure_partition(&failing_pool, failing_month).await;
        assert!(
            matches!(failed, Err(AuditError::Db(_))),
            "a role without EXECUTE must fail with a classified Db error: {failed:?}"
        );
        let after = partition_failure_metrics().render_prometheus();
        assert!(
            after.contains(PARTITION_FAILURES_METRIC),
            "the alert metric must be exposed: {after}"
        );
        assert_ne!(
            before, after,
            "a failed partition pre-creation must increment the alert metric"
        );
    });
}
