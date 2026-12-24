//! `DB-T13` and `DB-T14`: transaction-level advisory locks and epoch-fenced
//! leader leases (PF-T08, SAD v3.2 §13.2; `DEC-PF-12`).
//!
//! Container tests (PostgreSQL 17 + PgBouncer via `ums-test-kit`); verified on
//! Linux CI (`DEC-17`) and BLOCKED on a host without Docker.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{container_guard, ctx, pgbouncer_settings, TENANT_AA};
use ums_config::DbSettings;
use ums_db::lease::{acquire, release, renew, HolderId, LeaseName};
use ums_db::{tenant_tx, DbError, ModuleName, ModulePool, PoolSpec, TenantTx, TxProfile};
use ums_test_kit::db::TestDb;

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

// trace: PF-T08, DB-T13, SAD-13.2
#[test]
fn db_t13_advisory_xact_lock_is_released_on_commit_and_on_rollback() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Background);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;
        let ctx_aa = ctx(TENANT_AA, TxProfile::Background);
        let local = tokio::task::LocalSet::new();
        local
            .run_until(async {
                // 20/20 concurrency iterations, alternating commit and rollback.
                for iteration in 0..20_i64 {
                    let key = 9_000 + iteration;
                    let commit = iteration % 2 == 0;
                    let pool_holder = pool.clone();
                    let ctx_holder = ctx_aa.clone();
                    let (locked_tx, locked_rx) = tokio::sync::oneshot::channel::<()>();
                    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
                    let holder = tokio::task::spawn_local(async move {
                        tenant_tx(&pool_holder, &ctx_holder, async move |tx: &mut TenantTx| {
                            tx.advisory_xact_lock(key).await?;
                            let _ = locked_tx.send(());
                            let _ = release_rx.await;
                            if commit {
                                Ok(())
                            } else {
                                Err(DbError::LockTimeout)
                            }
                        })
                        .await
                    });
                    locked_rx.await.expect("holder acquired the lock");
                    let held = tenant_tx(&pool, &ctx_aa, async move |tx: &mut TenantTx| {
                        tx.try_advisory_xact_lock(key).await
                    })
                    .await
                    .expect("try lock while held");
                    assert!(!held, "iteration {iteration}: lock must be held");
                    release_tx.send(()).expect("release holder");
                    let outcome = holder.await.expect("holder task must not panic");
                    if commit {
                        assert!(outcome.is_ok(), "commit holder: {outcome:?}");
                    } else {
                        assert_eq!(outcome.expect_err("rollback holder"), DbError::LockTimeout);
                    }
                    let free = tenant_tx(&pool, &ctx_aa, async move |tx: &mut TenantTx| {
                        tx.try_advisory_xact_lock(key).await
                    })
                    .await
                    .expect("try lock after release");
                    assert!(
                        free,
                        "iteration {iteration}: lock must be released after {}",
                        if commit { "commit" } else { "rollback" }
                    );
                }
            })
            .await;
    });
}

// trace: PF-T08, DB-T14, SAD-13.2, DEC-PF-12
#[test]
fn db_t14_lease_competition_expiry_and_stale_epoch_rejection() {
    let _guard = container_guard();
    let db = TestDb::fresh_with_pgbouncer().expect("test database with PgBouncer");
    let settings = pgbouncer_settings(&db, "app_kernel");
    let spec = PoolSpec::new(ModuleName::Kernel, 2, TxProfile::Background);
    let rt = runtime();
    rt.block_on(async {
        let pool = connect_pool(&settings, &spec).await;

        // Two instances compete: exactly one wins, 20/20 iterations.
        for round in 0..20_u8 {
            let name = LeaseName::new(&format!("db-t14.race.{round}")).expect("lease name");
            let a = HolderId::new("instance-a").expect("holder a");
            let b = HolderId::new("instance-b").expect("holder b");
            let ttl = Duration::from_secs(5);
            let (left, right) = tokio::join!(
                acquire(&pool, &name, &a, ttl),
                acquire(&pool, &name, &b, ttl)
            );
            let left = left.expect("competitor A acquire call");
            let right = right.expect("competitor B acquire call");
            assert!(
                left.is_some() ^ right.is_some(),
                "round {round}: exactly one competitor must win (A={}, B={})",
                left.is_some(),
                right.is_some()
            );
            if let Some(lease) = left.or(right) {
                release(lease).await.expect("release winner");
            }
        }

        // Expiry: the loser obtains a higher epoch after expiry.
        let name = LeaseName::new("kernel.leader_lease.db_t14").expect("lease name");
        let a = HolderId::new("instance-a").expect("holder a");
        let b = HolderId::new("instance-b").expect("holder b");
        let mut first = acquire(&pool, &name, &a, Duration::from_secs(1))
            .await
            .expect("first acquire")
            .expect("first winner");
        let first_epoch = first.epoch();
        let blocked = acquire(&pool, &name, &b, Duration::from_secs(1))
            .await
            .expect("competitor acquire while live");
        assert!(blocked.is_none(), "a live lease must not be re-acquired");

        tokio::time::sleep(Duration::from_millis(1_200)).await;

        let mut second = acquire(&pool, &name, &b, Duration::from_secs(5))
            .await
            .expect("acquire after expiry")
            .expect("second winner after expiry");
        assert!(
            second.epoch() > first_epoch,
            "epoch must increase: first={first_epoch}, second={}",
            second.epoch()
        );

        // A write with a stale epoch is rejected.
        assert_eq!(
            renew(&mut first).await.expect_err("stale renew"),
            DbError::LeaseLost
        );
        assert_eq!(
            release(first).await.expect_err("stale release"),
            DbError::LeaseLost
        );

        // The current holder can renew and release.
        renew(&mut second).await.expect("renew current holder");
        release(second).await.expect("release current holder");
    });
}
