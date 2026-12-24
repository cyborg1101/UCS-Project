//! Remaining K-04 parity rows for `PF-T08`: nested-transaction rejection and
//! recovery (`K04-T07`), SAD §13.3 timeout profiles (`K04-T08`), and the
//! PgBouncer session-safety check (`K04-T09`).
//!
//! Container tests (PostgreSQL 17 + PgBouncer via `ums-test-kit`); verified on
//! Linux CI (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{container_guard, ctx, pgbouncer_settings, TENANT_AA};
use ums_config::DbSettings;
use ums_db::{tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxProfile};
use ums_test_kit::db::{PgBouncerOptions, TestDb};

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

// trace: PF-T08, K04-T07.1, K04-T07.2, K04-T10.16, SAD-13.2
#[test]
fn k04_t07_nested_tenant_tx_is_rejected_and_the_outer_transaction_recovers() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        let outer = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            let nested = tenant_tx(&pool, &ctx_aa, async |inner: &mut TenantTx| {
                inner.query_scalar_i64("SELECT 1::bigint").await
            })
            .await;
            assert_eq!(
                nested.expect_err("nested tenant_tx must be rejected"),
                DbError::NestedTransaction,
                "K04-T07.1: nesting wins over any tenant argument"
            );
            // K04-T07.2: the outer transaction keeps working after the nested failure.
            tx.query_scalar_i64("SELECT 1::bigint").await
        })
        .await
        .expect("outer transaction recovers after the nested failure");
        assert_eq!(outer, 1);
    });
}

// trace: PF-T08, K04-T08.1, SAD-13.3
#[test]
fn k04_t08_1_interactive_profile_applies_sad_13_3_timeouts() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        let matches = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_bool(
                "SELECT (current_setting('statement_timeout')::interval = '5000 ms'::interval \
                     AND current_setting('lock_timeout')::interval = '2000 ms'::interval \
                     AND current_setting('idle_in_transaction_session_timeout')::interval = '10000 ms'::interval)::boolean",
            )
            .await
        })
        .await
        .expect("interactive profile query");
        assert!(
            matches,
            "interactive profile must be statement 5s / lock 2s / idle 10s"
        );
    });
}

// trace: PF-T08, K04-T08.2, SAD-13.3
#[test]
fn k04_t08_2_background_profile_applies_sad_13_3_timeouts() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Background);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Background);
        let matches = tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_bool(
                "SELECT (current_setting('statement_timeout')::interval = '300000 ms'::interval \
                     AND current_setting('lock_timeout')::interval = '10000 ms'::interval \
                     AND current_setting('idle_in_transaction_session_timeout')::interval = '60000 ms'::interval)::boolean",
            )
            .await
        })
        .await
        .expect("background profile query");
        assert!(
            matches,
            "background profile must be statement 300s / lock 10s / idle 60s"
        );
    });
}

// trace: PF-T08, K04-T09.1, SAD-13.3
#[test]
fn k04_t09_1_session_timeouts_are_untouched_after_a_transaction() {
    let _guard = container_guard();
    // One PgBouncer server connection: the check after the transaction runs on
    // the same backend session that served the transaction.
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
        let ctx_aa = ctx(TENANT_AA, TxProfile::Interactive);
        const ALL_DEFAULTS: &str = "SELECT (current_setting('statement_timeout')::interval = '0'::interval \
             AND current_setting('lock_timeout')::interval = '0'::interval \
             AND current_setting('idle_in_transaction_session_timeout')::interval = '0'::interval)::int::bigint";

        let before = pool
            .query_scalar_i64(ALL_DEFAULTS)
            .await
            .expect("read session timeouts before");
        assert_eq!(
            before, 1,
            "session timeouts must start at the PostgreSQL default (0)"
        );

        tenant_tx(&pool, &ctx_aa, async |tx: &mut TenantTx| {
            tx.query_scalar_i64("SELECT 1::bigint").await
        })
        .await
        .expect("transaction");

        let after = pool
            .query_scalar_i64(ALL_DEFAULTS)
            .await
            .expect("read session timeouts after");
        assert_eq!(
            after, 1,
            "session-level timeouts must be unchanged: all tuning uses set_config(..., true)"
        );
    });
}
