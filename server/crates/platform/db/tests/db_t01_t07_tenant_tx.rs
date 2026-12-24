//! `DB-T01`..`DB-T07`: the `tenant_tx()` boundary — transaction-local settings,
//! context isolation, FORCE RLS behaviour, rollback on error/panic/cancellation.
//!
//! Container tests (PostgreSQL 17 + PgBouncer via `ums-test-kit`); verified on
//! Linux CI (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

mod common;

use common::{
    container_guard, ctx, install_rls_fixture, pgbouncer_settings, CORRELATION_A, TENANT_AA,
    TENANT_BB, USER_A,
};
use ums_config::DbSettings;
use ums_db::{
    assert_outside_tx, tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxContext,
    TxProfile,
};
use ums_test_kit::db::{PgBouncerOptions, TestDb};
use uuid::Uuid;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

async fn connect_pool(settings: &DbSettings, spec: &PoolSpec) -> ModulePool {
    let result = ModulePool::connect(settings, spec).await;
    assert!(result.is_ok(), "connect failed: {result:?}");
    result.expect("checked Ok")
}

// trace: PF-T08, DB-T02, K04-T02.1, SAD-12.3, SAD-13.2
#[test]
fn db_t02_tenant_context_does_not_leak_between_transactions_on_one_backend() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer_options(PgBouncerOptions {
        default_pool_size: 1,
        app_kernel_pool_size: 1,
        ..PgBouncerOptions::default()
    })
    .expect("test database with single-backend PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let pid_a = tenant_tx(
            &pool,
            &ctx(TENANT_AA, TxProfile::Interactive),
            async |tx: &mut TenantTx| tx.query_scalar_i64("SELECT pg_backend_pid()::bigint").await,
        )
        .await
        .expect("transaction A");
        let (pid_b, tenant_b) = tenant_tx(
            &pool,
            &ctx(TENANT_BB, TxProfile::Interactive),
            async |tx: &mut TenantTx| {
                let pid = tx
                    .query_scalar_i64("SELECT pg_backend_pid()::bigint")
                    .await?;
                let tenant = tx
                    .query_scalar_text("SELECT current_setting('app.tenant_id', true)")
                    .await?;
                Ok((pid, tenant))
            },
        )
        .await
        .expect("transaction B");
        assert_eq!(
            pid_a, pid_b,
            "both transactions must share the single PgBouncer backend"
        );
        assert_eq!(tenant_b.as_deref(), Some(TENANT_BB));
        // After COMMIT the LOCAL setting is gone from the pooled session.
        let residual = pool
            .query_scalar_i64(
                "SELECT CASE WHEN NULLIF(current_setting('app.tenant_id', true), '') IS NULL \
                 THEN 1 ELSE 0 END::bigint",
            )
            .await
            .expect("residual setting probe");
        assert_eq!(residual, 1, "app.tenant_id leaked into the pooled session");
    });
}

// trace: PF-T08, DB-T01, K04-T01.1, K04-T01.2, SAD-12.3
#[test]
fn db_t01_tenant_tx_sets_tenant_user_and_correlation_inside_transaction() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let with_user = TxContext {
            tenant_id: Uuid::parse_str(TENANT_AA).expect("uuid"),
            user_id: Some(Uuid::parse_str(USER_A).expect("uuid")),
            correlation_id: common::correlation(),
            profile: TxProfile::Interactive,
        };
        tenant_tx(&pool, &with_user, async |tx: &mut TenantTx| {
            let tenant = tx
                .query_scalar_text("SELECT current_setting('app.tenant_id', true)")
                .await?;
            let user = tx
                .query_scalar_text("SELECT current_setting('app.user_id', true)")
                .await?;
            let correlation = tx
                .query_scalar_text("SELECT current_setting('app.correlation_id', true)")
                .await?;
            assert_eq!(tenant.as_deref(), Some(TENANT_AA));
            assert_eq!(user.as_deref(), Some(USER_A));
            assert_eq!(correlation.as_deref(), Some(CORRELATION_A));
            Ok(())
        })
        .await
        .expect("DB-T01 settings transaction");

        // K04-T01.2: no acting user exposes the empty string, not NULL.
        tenant_tx(
            &pool,
            &ctx(TENANT_AA, TxProfile::Interactive),
            async |tx: &mut TenantTx| {
                let user = tx
                    .query_scalar_text("SELECT current_setting('app.user_id', true)")
                    .await?;
                assert_eq!(user.as_deref(), Some(""));
                Ok(())
            },
        )
        .await
        .expect("DB-T01 empty user transaction");
    });
}

// trace: PF-T08, DB-T03, SAD-12.3
#[test]
fn db_t03_without_tenant_setting_force_rls_returns_zero_rows_and_rejects_inserts() {
    let _guard = container_guard();
    let db = TestDb::fresh().expect("test database");
    install_rls_fixture(&db);
    let mut app = db.client_as("app_kernel").expect("app_kernel connection");

    let rows: i64 = app
        .query_one("SELECT count(*)::bigint FROM kernel.test_rls_item", &[])
        .expect("count without tenant")
        .get(0);
    assert_eq!(rows, 0, "no tenant setting must hide every row");

    let err = app
        .execute(
            "INSERT INTO kernel.test_rls_item (id, tenant_id) \
             VALUES (gen_random_uuid(), $1::text::uuid)",
            &[&TENANT_AA],
        )
        .expect_err("insert without a tenant must be rejected");
    assert_eq!(err.code().map(|c| c.code()), Some("42501"));

    // The empty string is the same as no tenant through NULLIF(..., '').
    app.batch_execute("BEGIN").expect("begin");
    app.execute("SELECT set_config('app.tenant_id', '', true)", &[])
        .expect("set empty tenant locally");
    let rows: i64 = app
        .query_one("SELECT count(*)::bigint FROM kernel.test_rls_item", &[])
        .expect("count with empty tenant")
        .get(0);
    assert_eq!(rows, 0, "empty app.tenant_id must hide every row");
    let err = app
        .execute(
            "INSERT INTO kernel.test_rls_item (id, tenant_id) \
             VALUES (gen_random_uuid(), $1::text::uuid)",
            &[&TENANT_AA],
        )
        .expect_err("insert with an empty tenant must be rejected");
    assert_eq!(err.code().map(|c| c.code()), Some("42501"));
    app.batch_execute("ROLLBACK").expect("rollback");
}

// trace: PF-T08, DB-T04, K04-T03.1, SAD-12.3
#[test]
fn db_t04_tenant_aa_neither_sees_nor_writes_tenant_bb_rows() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    install_rls_fixture(&db);
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        let ctx_bb = ctx(TENANT_BB, TxProfile::Interactive);

        // AA writes an AA row.
        tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.execute(
                "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                 VALUES ('aaaaaaaa-0000-4000-8000-000000000001', \
                         '11111111-1111-4111-8111-111111111111')",
            )
            .await?;
            Ok(())
        })
        .await
        .expect("AA insert");

        // AA must not write a BB row (WITH CHECK).
        let cross = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.execute(
                "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                 VALUES ('bbbbbbbb-0000-4000-8000-000000000001', \
                         '22222222-2222-4222-8222-222222222222')",
            )
            .await?;
            Ok(())
        })
        .await;
        assert!(
            matches!(cross, Err(DbError::QueryFailed)),
            "AA must not write a BB row: {cross:?}"
        );

        // BB sees nothing of AA.
        let seen_by_bb = tenant_tx(&pool, &ctx_bb, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("BB count");
        assert_eq!(seen_by_bb, 0);

        // BB writes its own row and sees only that.
        tenant_tx(&pool, &ctx_bb, async |tx: &mut TenantTx| {
            tx.execute(
                "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                 VALUES ('bbbbbbbb-0000-4000-8000-000000000002', \
                         '22222222-2222-4222-8222-222222222222')",
            )
            .await?;
            Ok(())
        })
        .await
        .expect("BB insert");
        let bb_rows = tenant_tx(&pool, &ctx_bb, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("BB count after insert");
        assert_eq!(bb_rows, 1);

        let aa_rows = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("AA count");
        assert_eq!(aa_rows, 1);
    });
}

// trace: PF-T08, DB-T05, K04-T03.1, SAD-7.5
#[test]
fn db_t05_error_inside_closure_rolls_back() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    install_rls_fixture(&db);
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        let err = tenant_tx(
            &pool,
            &ctx_aa,
            async |tx: &mut TenantTx| -> Result<(), DbError> {
                tx.execute(
                    "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                 VALUES ('aaaaaaaa-0000-4000-8000-000000000005', \
                         '11111111-1111-4111-8111-111111111111')",
                )
                .await?;
                Err(DbError::LockTimeout)
            },
        )
        .await
        .expect_err("closure error must surface");
        assert_eq!(err, DbError::LockTimeout);

        let count = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("count after rollback");
        assert_eq!(count, 0, "the failed transaction must roll back");
    });
}

// trace: PF-T08, DB-T06, SAD-7.5
#[test]
fn db_t06_cancelling_the_future_mid_transaction_rolls_back_and_returns_connection() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    install_rls_fixture(&db);
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
        let cancelled = {
            let work = tenant_tx(&pool, &ctx_aa, async move |tx: &mut TenantTx| {
                tx.execute(
                    "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                     VALUES ('aaaaaaaa-0000-4000-8000-000000000006', \
                             '11111111-1111-4111-8111-111111111111')",
                )
                .await?;
                let _ = entered_tx.send(());
                std::future::pending::<Result<(), DbError>>().await
            });
            tokio::pin!(work);
            let mut entered_rx = entered_rx;
            tokio::select! {
                res = &mut work => Some(res),
                _ = &mut entered_rx => None,
            }
        };
        assert!(
            cancelled.is_none(),
            "the transaction future must be cancelled, not completed"
        );

        // Pool max_connections = 1: the same connection must come back healthy
        // with the insert rolled back.
        let count = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("connection healthy after cancellation");
        assert_eq!(count, 0, "the cancelled transaction must roll back");
    });
}

// trace: PF-T08, DB-T07, SAD-11.3, SAD-13.2
#[test]
fn db_t07_panic_inside_closure_rolls_back_and_lowers_the_task_local_flag() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    install_rls_fixture(&db);
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let rt = runtime();
    let pool = rt.block_on(connect_pool(&settings, &spec));
    let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);

    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let outcome: Result<(), DbError> =
            rt.block_on(tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
                tx.execute(
                    "INSERT INTO kernel.test_rls_item (id, tenant_id) \
                     VALUES ('aaaaaaaa-0000-4000-8000-000000000007', \
                             '11111111-1111-4111-8111-111111111111')",
                )
                .await?;
                panic!("DB-T07 intentional panic inside tenant_tx");
            }));
        let _ = outcome;
    }));
    std::panic::set_hook(previous);
    assert!(caught.is_err(), "the closure panic must propagate");

    rt.block_on(async {
        // The task-local P-05 flag is lowered after the panic unwind.
        assert_outside_tx("db-t07:after-panic");
        let count = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT count(*)::bigint FROM kernel.test_rls_item")
                .await
        })
        .await
        .expect("transaction after panic must work");
        assert_eq!(count, 0, "the panicked transaction must roll back");
    });
}
