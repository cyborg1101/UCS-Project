//! `DB-T11`, `DB-T12`, `DB-T17`: pool timeouts, pool exhaustion mapping and
//! prepared statements through PgBouncer transaction mode.
//!
//! These tests need Docker (PostgreSQL 17 + PgBouncer containers via `ums-test-kit`);
//! they are verified on Linux CI (`DEC-17`) and report BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::time::{Duration, Instant};

use common::{container_guard, pgbouncer_settings};
use ums_db::{DbError, ModuleName, ModulePool, PoolSpec, TxProfile};
use ums_test_kit::db::TestDb;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
}

async fn connect_pool(settings: &ums_config::DbSettings, spec: &PoolSpec) -> ModulePool {
    let result = ModulePool::connect(settings, spec).await;
    assert!(result.is_ok(), "assertion connect failed: {result:?}");
    result.expect("checked Ok")
}

// trace: PF-T06, DB-T11, SAD-13.3
#[test]
fn db_t11_interactive_statement_timeout_is_five_seconds() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let mut tx = pool
            .begin(TxProfile::Interactive)
            .await
            .expect("begin interactive transaction");
        let started = Instant::now();
        let err = tx
            .execute_simple("SELECT pg_sleep(6)")
            .await
            .expect_err("interactive statement_timeout must cancel pg_sleep(6)");
        let elapsed = started.elapsed();
        assert!(
            matches!(err, DbError::StatementTimeout),
            "expected StatementTimeout, got {err:?}"
        );
        assert!(
            elapsed >= Duration::from_secs(4),
            "statement_timeout fired too early: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(12),
            "statement_timeout did not fire near 5s: {elapsed:?}"
        );
    });
}

// trace: PF-T06, DB-T12, SAD-7.1, SAD-13.3
#[test]
fn db_t12_pool_exhaustion_fails_after_borrow_timeout_with_503_retry_after() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let _held = pool
            .begin(TxProfile::Interactive)
            .await
            .expect("hold the only connection");
        let started = Instant::now();
        let err = pool
            .begin(TxProfile::Interactive)
            .await
            .expect_err("second borrow must time out");
        let elapsed = started.elapsed();
        assert!(
            matches!(err, DbError::PoolTimeout),
            "expected PoolTimeout, got {err:?}"
        );
        assert_eq!(err.status(), 503);
        let retry_after = err.retry_after_seconds().expect("Retry-After seconds");
        assert!(retry_after > 0, "Retry-After must be positive");
        assert!(
            elapsed >= Duration::from_millis(900),
            "borrow timeout fired too early: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(5),
            "borrow timeout fired too late: {elapsed:?}"
        );
    });
}

// trace: PF-T06, DB-T17, SAD-13.2
#[test]
fn db_t17_five_hundred_prepared_statements_through_pgbouncer() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 1, TxProfile::Interactive);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        for n in 1..=500_i64 {
            let sql = format!("SELECT {n}::bigint");
            let result = pool.query_scalar_i64(&sql).await;
            assert!(
                result.is_ok(),
                "assertion statement {n} failed through PgBouncer: {result:?}"
            );
            assert_eq!(result.expect("checked Ok"), n);
        }
    });
}
